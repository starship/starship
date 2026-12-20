use std::io;
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Output};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use landlock::{
    ABI, Access, AccessFs, AccessNet, PathBeneath, PathFd, Ruleset, RulesetAttr,
    RulesetCreatedAttr, make_bitflags,
};
use nix::libc;

use crate::utils::process;

const DEV_NULL_PATH: &str = "/dev/null";

const STATE_UNVERIFIED: u8 = 0;
const STATE_VERIFIED: u8 = 1;
const STATE_DISABLED: u8 = 2;

#[derive(Debug)]
enum Backend {
    /// Apply a pre-built Landlock ruleset fd in `pre_exec` via `prctl` +
    /// `landlock_restrict_self`.
    Landlock(OwnedFd),
    /// Landlock is unavailable on this kernel; commands run unsandboxed.
    Disabled,
}

static BACKEND: OnceLock<Backend> = OnceLock::new();
static LANDLOCK_STATE: AtomicU8 = AtomicU8::new(STATE_UNVERIFIED);

pub fn output(command: &mut Command, timeout: Duration) -> io::Result<Option<Output>> {
    let backend = BACKEND.get_or_init(init_backend);
    output_with_backend(backend, &LANDLOCK_STATE, command, timeout)
}

fn output_with_backend(
    backend: &Backend,
    state: &AtomicU8,
    command: &mut Command,
    timeout: Duration,
) -> io::Result<Option<Output>> {
    let Backend::Landlock(fd) = backend else {
        return process::output_timeout(command, timeout);
    };

    match state.load(Ordering::Relaxed) {
        STATE_VERIFIED => {
            attach_landlock(command, fd.as_raw_fd());
            process::output_timeout(command, timeout)
        }
        STATE_DISABLED => process::output_timeout(command, timeout),
        _ => {
            // Verify `prctl` + `landlock_restrict_self` on the first real launch
            // using a clone so the original command can be retried unsandboxed if
            // the kernel rejects enforcement (e.g. `E2BIG` nesting limit or `EPERM`
            // from seccomp).
            let mut sandboxed = clone_command(command);
            attach_landlock(&mut sandboxed, fd.as_raw_fd());
            match process::output_timeout(&mut sandboxed, timeout) {
                Ok(result) => {
                    state.store(STATE_VERIFIED, Ordering::Relaxed);
                    Ok(result)
                }
                Err(err) if is_sandbox_enforcement_error(&err) => {
                    log::debug!(
                        "Linux Landlock enforcement failed ({err}); disabling command sandboxing"
                    );
                    state.store(STATE_DISABLED, Ordering::Relaxed);
                    process::output_timeout(command, timeout)
                }
                Err(err) => Err(err),
            }
        }
    }
}

fn is_sandbox_enforcement_error(err: &io::Error) -> bool {
    matches!(
        err.raw_os_error(),
        Some(libc::E2BIG | libc::EPERM | libc::ENOSYS | libc::EINVAL)
    )
}

fn clone_command(command: &Command) -> Command {
    let mut cloned = process::command(command.get_program());
    cloned.args(command.get_args());
    if let Some(dir) = command.get_current_dir() {
        cloned.current_dir(dir);
    }
    for (key, value) in command.get_envs() {
        match value {
            Some(value) => {
                cloned.env(key, value);
            }
            None => {
                cloned.env_remove(key);
            }
        }
    }
    cloned
}

fn init_backend() -> Backend {
    match create_ruleset_fd() {
        Ok(Some(fd)) => {
            log::debug!("Initialized Linux Landlock sandbox backend");
            Backend::Landlock(fd)
        }
        Ok(None) => {
            log::debug!("Landlock is unavailable on this kernel; disabling command sandboxing");
            Backend::Disabled
        }
        Err(err) => {
            log::debug!("Failed to initialize Linux Landlock sandbox ({err}); disabling");
            Backend::Disabled
        }
    }
}

fn create_ruleset_fd() -> Result<Option<OwnedFd>, String> {
    // Handle filesystem write/mutation rights only; reads and executes remain allowed.
    // Omit `IoctlDev` and `ResolveUnix` so normal terminal/device ioctls and UNIX
    // domain sockets continue to work.
    let fs_write = make_bitflags!(AccessFs::{
        WriteFile
        | RemoveDir
        | RemoveFile
        | MakeChar
        | MakeDir
        | MakeReg
        | MakeSock
        | MakeFifo
        | MakeBlock
        | MakeSym
        | Refer
        | Truncate
    });

    // Use the default best-effort compatibility mode so kernels with older
    // Landlock ABIs enforce the subset of rights they support.
    let mut ruleset = Ruleset::default()
        .handle_access(fs_write)
        .and_then(|r| r.handle_access(AccessNet::from_all(ABI::V10)))
        .and_then(Ruleset::create)
        .map_err(|e| format!("create ruleset: {e}"))?;

    // Allow tools such as `git` to open and truncate `/dev/null` for writing.
    let dev_null_fd =
        PathFd::new(DEV_NULL_PATH).map_err(|e| format!("open {DEV_NULL_PATH}: {e}"))?;
    let dev_null_access = AccessFs::WriteFile | AccessFs::Truncate;
    ruleset = ruleset
        .add_rule(PathBeneath::new(dev_null_fd, dev_null_access))
        .map_err(|e| format!("add {DEV_NULL_PATH} rule: {e}"))?;

    Ok(ruleset.into())
}

/// Attach a strictly async-signal-safe `pre_exec` hook that enforces the cached
/// Landlock ruleset fd on the child process before `execve`.
///
/// The caller must ensure `ruleset_fd` stays open until `pre_exec` finishes
/// (guaranteed when owned by the static `OnceLock<Backend>`).
fn attach_landlock(cmd: &mut Command, ruleset_fd: RawFd) {
    // SAFETY: `pre_exec` only invokes `prctl(PR_SET_NO_NEW_PRIVS, 1, ...)` and
    // `syscall(SYS_landlock_restrict_self, ruleset_fd, 0)` with no allocations or locks.
    unsafe {
        cmd.pre_exec(move || {
            if libc::prctl(
                libc::PR_SET_NO_NEW_PRIVS,
                1 as libc::c_ulong,
                0 as libc::c_ulong,
                0 as libc::c_ulong,
                0 as libc::c_ulong,
            ) != 0
            {
                return Err(io::Error::last_os_error());
            }
            let rc = libc::syscall(
                libc::SYS_landlock_restrict_self,
                ruleset_fd as libc::c_long,
                0 as libc::c_long,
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
    use landlock::Compatible;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;

    fn build_command_with_backend(backend: &Backend, full_path: PathBuf) -> Command {
        let mut cmd = process::command(full_path);
        if let Backend::Landlock(fd) = backend {
            attach_landlock(&mut cmd, fd.as_raw_fd());
        }
        cmd
    }

    #[test]
    fn lazy_verification_transitions_to_verified() {
        let backend = init_backend();
        let Backend::Landlock(_) = backend else {
            return;
        };

        let state = AtomicU8::new(STATE_UNVERIFIED);
        let mut cmd = process::command("/bin/sh");
        cmd.args(["-c", "echo ok"]);
        let output = output_with_backend(&backend, &state, &mut cmd, Duration::from_secs(5))
            .expect("spawn sh")
            .expect("output before timeout");
        assert!(output.status.success());
        assert_eq!(state.load(Ordering::Relaxed), STATE_VERIFIED);

        // Missing binary must not disable Landlock.
        let state2 = AtomicU8::new(STATE_UNVERIFIED);
        let mut missing = process::command("/nonexistent_starship_sandbox_test_bin");
        let err = output_with_backend(&backend, &state2, &mut missing, Duration::from_secs(5))
            .expect_err("missing binary should fail");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert_eq!(state2.load(Ordering::Relaxed), STATE_UNVERIFIED);
    }

    #[test]
    fn landlock_allows_dev_null_and_blocks_file_writes() {
        let backend = init_backend();
        let Backend::Landlock(_) = backend else {
            return;
        };

        let dir = tempdir().unwrap();
        let target = dir.path().join("should_not_exist");

        // Writing and truncating `/dev/null` must succeed.
        let dev_null = build_command_with_backend(&backend, PathBuf::from("/bin/sh"))
            .args(["-c", "echo ok > /dev/null"])
            .output()
            .expect("spawn sh for /dev/null");
        assert!(
            dev_null.status.success(),
            "writing to /dev/null failed: {dev_null:?}"
        );

        // Creating/writing a file in a normal directory must be denied.
        let denied = build_command_with_backend(&backend, PathBuf::from("/bin/sh"))
            .args(["-c", "echo nope > \"$1\"", "sh"])
            .arg(&target)
            .output()
            .expect("spawn sh for blocked write");
        assert!(
            !denied.status.success(),
            "file write unexpectedly succeeded: {denied:?}"
        );
        assert!(!target.exists(), "file was created despite sandbox");

        // Removing an existing file must be denied.
        let existing = dir.path().join("keep_me");
        fs::write(&existing, "data").unwrap();
        let remove_denied = build_command_with_backend(&backend, PathBuf::from("/bin/sh"))
            .args(["-c", "rm \"$1\"", "sh"])
            .arg(&existing)
            .output()
            .expect("spawn sh for rm");
        assert!(
            !remove_denied.status.success(),
            "rm unexpectedly succeeded: {remove_denied:?}"
        );
        assert!(existing.exists(), "file was removed despite sandbox");

        // Truncating/overwriting an existing file must be denied.
        let overwrite_denied = build_command_with_backend(&backend, PathBuf::from("/bin/sh"))
            .args(["-c", "echo overwritten > \"$1\"", "sh"])
            .arg(&existing)
            .output()
            .expect("spawn sh for overwrite");
        assert!(
            !overwrite_denied.status.success(),
            "overwrite unexpectedly succeeded: {overwrite_denied:?}"
        );
        assert_eq!(crate::utils::read_file(&existing).unwrap(), "data");
    }

    #[test]
    fn landlock_blocks_tcp_bind_when_supported() {
        let backend = init_backend();
        let Backend::Landlock(_) = backend else {
            return;
        };

        // Only assert network denial when the running kernel supports Landlock ABI v4+.
        let Ok(probe) = Ruleset::default()
            .set_compatibility(landlock::CompatLevel::HardRequirement)
            .handle_access(AccessNet::BindTcp)
            .and_then(Ruleset::create)
        else {
            return;
        };
        drop(probe);

        let Ok(python) = which::which("python3") else {
            return;
        };

        let output = build_command_with_backend(&backend, python)
            .args([
                "-c",
                "import socket; s = socket.socket(); s.bind(('127.0.0.1', 0)); s.close()",
            ])
            .output()
            .expect("spawn python3");
        assert!(
            !output.status.success(),
            "TCP bind unexpectedly succeeded: {output:?}"
        );
    }
}
