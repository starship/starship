use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use nix::libc;
use sha2::{Digest, Sha256};

use crate::logger::get_log_dir;
use crate::utils::encode_to_hex;

/// Read-only + no-network Seatbelt policy for external prompt commands.
/// Allows writes to `/dev/null` since tools such as `git` open `/dev/null` read-write.
const SEATBELT_POLICY: &str = "\
(version 1)
(allow default)
(deny file-write*)
(allow file-write* (literal \"/dev/null\"))
(deny network*)
";

const SANDBOX_EXEC_PATH: &str = "/usr/bin/sandbox-exec";
const PROBE_BINARY_PATH: &str = "/usr/bin/true";
const LIBSANDBOX_PATH: &[u8] = b"/usr/lib/libsandbox.1.dylib\0";
const SANDBOX_POLICY_NAME: &[u8] = b"Sandbox\0";

/// Sanity bounds for compiled Seatbelt bytecode returned by `sandbox_compile_string`.
const MIN_PROFILE_BYTES: usize = 16;
const MAX_PROFILE_BYTES: usize = 64 * 1024;

/// Cache format version; bump whenever the on-disk bytecode format or ABI check changes.
const CACHE_SCHEMA_VERSION: &str = "v1";

#[repr(C)]
struct SandboxProfile {
    builtin: *const c_char,
    data: *const u8,
    size: usize,
}

#[repr(C)]
struct MacSyscallSandboxArg {
    data: *const u8,
    size: usize,
    container: *const c_char,
    container_len: usize,
}

type SandboxCompileStringFn = unsafe extern "C" fn(
    data: *const c_char,
    params: *const c_void,
    errorbuf: *mut *mut c_char,
) -> *mut SandboxProfile;
type SandboxFreeProfileFn = unsafe extern "C" fn(profile: *mut SandboxProfile);
type SandboxCheckFn =
    unsafe extern "C" fn(pid: libc::pid_t, operation: *const c_char, check_type: c_int) -> c_int;

unsafe extern "C" {
    fn __mac_syscall(policy: *const c_char, call: c_int, arg: *mut c_void) -> c_int;
}

#[derive(Debug)]
enum Backend {
    /// Apply pre-compiled Seatbelt bytecode directly in `pre_exec` via `__mac_syscall`.
    DirectSyscall(Box<[u8]>),
    /// Compatibility fallback wrapping the target binary with `/usr/bin/sandbox-exec`.
    SandboxExec,
    /// Sandboxing unavailable or already inside a nested Seatbelt sandbox.
    Disabled,
}

static BACKEND: OnceLock<Backend> = OnceLock::new();

pub fn create_command(full_path: PathBuf) -> Command {
    let backend = BACKEND.get_or_init(|| init_backend(&get_log_dir()));
    build_command_with_backend(backend, full_path)
}

fn build_command_with_backend(backend: &Backend, full_path: PathBuf) -> Command {
    match backend {
        Backend::DirectSyscall(bytecode) => {
            #[allow(clippy::disallowed_methods)]
            let mut cmd = Command::new(full_path);
            cmd.stderr(Stdio::piped())
                .stdout(Stdio::piped())
                .stdin(Stdio::null());
            attach_direct_syscall(&mut cmd, bytecode);
            cmd
        }
        Backend::SandboxExec => {
            #[allow(clippy::disallowed_methods)]
            let mut cmd = Command::new(SANDBOX_EXEC_PATH);
            cmd.arg("-p")
                .arg(SEATBELT_POLICY)
                .arg("--")
                .arg(full_path)
                .stderr(Stdio::piped())
                .stdout(Stdio::piped())
                .stdin(Stdio::null());
            cmd
        }
        Backend::Disabled => {
            #[allow(clippy::disallowed_methods)]
            let mut cmd = Command::new(full_path);
            cmd.stderr(Stdio::piped())
                .stdout(Stdio::piped())
                .stdin(Stdio::null());
            cmd
        }
    }
}

fn init_backend(cache_dir: &Path) -> Backend {
    // Seatbelt forbids nested sandbox initialization (`EPERM`). If Starship is already
    // running inside a Seatbelt sandbox, skip re-sandboxing so child commands do not fail.
    if is_already_sandboxed() {
        log::debug!("Process is already inside a macOS Seatbelt sandbox; skipping re-sandboxing");
        return Backend::Disabled;
    }

    let cache_path = cache_file_path(cache_dir, SEATBELT_POLICY);

    // Fast path: load previously ABI-validated bytecode from the persistent cache.
    if let Some(ref path) = cache_path
        && let Some(bytes) = read_cached_bytecode(path)
    {
        log::trace!(
            "Loaded cached Seatbelt profile ({} bytes) from {path:?}",
            bytes.len()
        );
        return Backend::DirectSyscall(bytes);
    }

    // Slow path: compile bytecode via private SPI, validate the ABI with a probe child,
    // and persist to cache. Fall back to `/usr/bin/sandbox-exec` on any failure.
    match compile_and_validate_direct_syscall(SEATBELT_POLICY) {
        Ok(bytes) => {
            if let Some(ref path) = cache_path {
                write_cached_bytecode(path, &bytes);
            }
            log::debug!(
                "Initialized macOS direct __mac_syscall Seatbelt backend ({} bytes)",
                bytes.len()
            );
            Backend::DirectSyscall(bytes)
        }
        Err(err) => {
            log::debug!("Direct Seatbelt syscall ABI unavailable ({err}); falling back");
            sandbox_exec_or_disabled()
        }
    }
}

fn sandbox_exec_or_disabled() -> Backend {
    if Path::new(SANDBOX_EXEC_PATH).is_file() {
        log::debug!("Using {SANDBOX_EXEC_PATH} compatibility fallback");
        Backend::SandboxExec
    } else {
        log::debug!("{SANDBOX_EXEC_PATH} not found; disabling macOS command sandboxing");
        Backend::Disabled
    }
}

fn is_already_sandboxed() -> bool {
    let sym = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"sandbox_check".as_ptr()) };
    if sym.is_null() {
        return false;
    }
    let sandbox_check: SandboxCheckFn = unsafe { std::mem::transmute(sym) };
    // `sandbox_check(pid, NULL, 0)` returns > 0 when the process is sandboxed.
    unsafe { sandbox_check(libc::getpid(), std::ptr::null(), 0) > 0 }
}

fn macos_build_version() -> Option<String> {
    let mut buf = [0u8; 64];
    let mut len = buf.len();
    let rc = unsafe {
        libc::sysctlbyname(
            c"kern.osversion".as_ptr(),
            buf.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 || len == 0 {
        return None;
    }
    let slice = &buf[..len.min(buf.len())];
    let trimmed = slice.split(|&b| b == 0).next()?;
    let version = std::str::from_utf8(trimmed).ok()?.trim();
    if version.is_empty() {
        None
    } else {
        Some(version.to_string())
    }
}

fn cache_file_path(cache_dir: &Path, policy: &str) -> Option<PathBuf> {
    let os_version = macos_build_version()?;
    let mut hasher = Sha256::new();
    hasher.update(CACHE_SCHEMA_VERSION.as_bytes());
    hasher.update(b"\0");
    hasher.update(os_version.as_bytes());
    hasher.update(b"\0");
    hasher.update(policy.as_bytes());
    let digest = encode_to_hex(&hasher.finalize());
    Some(cache_dir.join(format!("seatbelt_{CACHE_SCHEMA_VERSION}_{digest}.bin")))
}

fn read_cached_bytecode(path: &Path) -> Option<Box<[u8]>> {
    let mut options = OpenOptions::new();
    options
        .read(true)
        .custom_flags(nix::fcntl::OFlag::O_NONBLOCK.bits());
    let file = options.open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() {
        return None;
    }
    let size = usize::try_from(meta.len()).ok()?;
    if !(MIN_PROFILE_BYTES..=MAX_PROFILE_BYTES).contains(&size) {
        return None;
    }

    let mut bytes = Vec::with_capacity(size);
    #[allow(clippy::disallowed_methods)]
    let read = file
        .take((MAX_PROFILE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    if !(MIN_PROFILE_BYTES..=MAX_PROFILE_BYTES).contains(&read) {
        return None;
    }
    Some(bytes.into_boxed_slice())
}

fn write_cached_bytecode(path: &Path, bytes: &[u8]) {
    let Some(parent) = path.parent() else {
        return;
    };
    if let Err(err) = fs::create_dir_all(parent) {
        log::debug!("Unable to create Seatbelt cache directory {parent:?}: {err}");
        return;
    }
    let Ok(mut temp) = tempfile::Builder::new()
        .prefix(".seatbelt_tmp_")
        .tempfile_in(parent)
    else {
        return;
    };
    if temp.write_all(bytes).is_err() {
        return;
    }
    if let Err(err) = temp.persist(path) {
        log::debug!("Unable to persist Seatbelt cache file {path:?}: {err}");
    }
}

fn compile_and_validate_direct_syscall(policy: &str) -> Result<Box<[u8]>, String> {
    let bytes = compile_policy_bytecode(policy)?;
    validate_direct_syscall_abi(&bytes)?;
    Ok(bytes)
}

fn compile_policy_bytecode(policy: &str) -> Result<Box<[u8]>, String> {
    let c_policy = CString::new(policy).map_err(|e| format!("invalid policy string: {e}"))?;

    let handle = unsafe {
        libc::dlopen(
            LIBSANDBOX_PATH.as_ptr().cast(),
            libc::RTLD_LAZY | libc::RTLD_LOCAL,
        )
    };
    if handle.is_null() {
        return Err("dlopen(libsandbox.1.dylib) returned null".to_string());
    }

    let result = (|| {
        let compile_sym = unsafe { libc::dlsym(handle, c"sandbox_compile_string".as_ptr()) };
        let free_sym = unsafe { libc::dlsym(handle, c"sandbox_free_profile".as_ptr()) };
        if compile_sym.is_null() || free_sym.is_null() {
            return Err(
                "missing sandbox_compile_string or sandbox_free_profile symbol".to_string(),
            );
        }

        let compile_fn: SandboxCompileStringFn = unsafe { std::mem::transmute(compile_sym) };
        let free_fn: SandboxFreeProfileFn = unsafe { std::mem::transmute(free_sym) };

        let mut err_buf: *mut c_char = std::ptr::null_mut();
        let raw = unsafe { compile_fn(c_policy.as_ptr(), std::ptr::null(), &mut err_buf) };
        if raw.is_null() {
            let msg = if !err_buf.is_null() {
                let s = unsafe { CStr::from_ptr(err_buf) }
                    .to_string_lossy()
                    .into_owned();
                unsafe { libc::free(err_buf.cast()) };
                s
            } else {
                "sandbox_compile_string returned null".to_string()
            };
            return Err(msg);
        }

        // Structural ABI validation of `SandboxProfile` before copying bytecode.
        let copy_res = {
            let prof = unsafe { &*raw };
            if !prof.builtin.is_null() {
                Err("unexpected non-null builtin pointer in SandboxProfile".to_string())
            } else if prof.data.is_null() {
                Err("null bytecode pointer in SandboxProfile".to_string())
            } else if !(MIN_PROFILE_BYTES..=MAX_PROFILE_BYTES).contains(&prof.size) {
                Err(format!(
                    "unexpected SandboxProfile bytecode size: {}",
                    prof.size
                ))
            } else {
                let slice = unsafe { std::slice::from_raw_parts(prof.data, prof.size) };
                Ok(slice.to_vec().into_boxed_slice())
            }
        };

        unsafe { free_fn(raw) };
        copy_res
    })();

    unsafe { libc::dlclose(handle) };
    result
}

/// Spawn a minimal probe child (`/usr/bin/true`) to validate that `__mac_syscall("Sandbox", 0, ...)`
/// accepts the compiled bytecode on the running macOS kernel.
fn validate_direct_syscall_abi(bytecode: &[u8]) -> Result<(), String> {
    #[allow(clippy::disallowed_methods)]
    let mut probe = Command::new(PROBE_BINARY_PATH);
    probe
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    attach_direct_syscall(&mut probe, bytecode);

    let status = probe
        .status()
        .map_err(|e| format!("ABI probe spawn failed: {e}"))?;
    if !status.success() {
        return Err(format!("ABI probe exited with status {status}"));
    }
    Ok(())
}

/// Attach a strictly async-signal-safe `pre_exec` hook that applies Seatbelt bytecode via raw
/// `__mac_syscall("Sandbox", 0, &arg)` without allocating or calling `dlsym`.
///
/// The caller must ensure `bytecode` remains alive until the child finishes `pre_exec`
/// (either `'static` via `OnceLock`, or outliving a synchronous `Command::status()` call).
fn attach_direct_syscall(cmd: &mut Command, bytecode: &[u8]) {
    let data = bytecode.as_ptr() as usize;
    let size = bytecode.len();

    // SAFETY: `pre_exec` invokes only `__mac_syscall("Sandbox", 0, &arg)` on stack memory
    // with a pointer to immutable bytecode. Zero heap allocations, zero locks.
    unsafe {
        cmd.pre_exec(move || {
            let mut arg = MacSyscallSandboxArg {
                data: data as *const u8,
                size,
                container: std::ptr::null(),
                container_len: 0,
            };
            let rc = __mac_syscall(
                SANDBOX_POLICY_NAME.as_ptr().cast(),
                0,
                (&mut arg as *mut MacSyscallSandboxArg).cast(),
            );
            if rc != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn cache_roundtrip_and_bounds() {
        let dir = tempdir().unwrap();
        let path = cache_file_path(dir.path(), SEATBELT_POLICY).expect("macOS build version");
        assert!(read_cached_bytecode(&path).is_none());

        let sample = vec![0xABu8; 256];
        write_cached_bytecode(&path, &sample);
        assert_eq!(
            read_cached_bytecode(&path).as_deref(),
            Some(sample.as_slice())
        );

        // Oversized or undersized cache files are rejected.
        let tiny_path = dir.path().join("tiny.bin");
        fs::write(&tiny_path, [1u8; 4]).unwrap();
        assert!(read_cached_bytecode(&tiny_path).is_none());
    }

    #[test]
    fn direct_syscall_and_fallback_enforce_policy() {
        if is_already_sandboxed() {
            return;
        }
        let dir = tempdir().unwrap();
        let backend = init_backend(dir.path());
        assert!(
            matches!(backend, Backend::DirectSyscall(_)),
            "expected DirectSyscall backend on macOS, got {backend:?}"
        );

        // Cache file should now exist on disk and reload cleanly.
        let cache_path = cache_file_path(dir.path(), SEATBELT_POLICY).unwrap();
        assert!(
            cache_path.is_file(),
            "expected persistent cache file at {cache_path:?}"
        );
        let reloaded = init_backend(dir.path());
        assert!(matches!(reloaded, Backend::DirectSyscall(_)));

        // Verify both DirectSyscall and SandboxExec allow `/usr/bin/true` and block file writes.
        let target = dir.path().join("should_not_exist");
        for b in [backend, Backend::SandboxExec] {
            let ok = build_command_with_backend(&b, PathBuf::from(PROBE_BINARY_PATH))
                .output()
                .expect("spawn true");
            assert!(ok.status.success(), "{b:?}: /usr/bin/true failed");

            let denied = build_command_with_backend(&b, PathBuf::from("/usr/bin/touch"))
                .arg(&target)
                .output()
                .expect("spawn touch");
            assert!(
                !denied.status.success(),
                "{b:?}: touch unexpectedly succeeded"
            );
            assert!(!target.exists(), "{b:?}: file was created despite sandbox");
        }
    }

    #[test]
    fn invalid_bytecode_fails_abi_validation() {
        if is_already_sandboxed() {
            return;
        }
        let bogus = [0u8; 64];
        assert!(validate_direct_syscall_abi(&bogus).is_err());
    }
}
