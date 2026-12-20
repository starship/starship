//! Experimental Windows write restriction. The token policy follows Codex's
//! windows-sandbox-rs token backend: a dedicated restricting SID, the logon SID, Everyone,
//! reduced privileges, and a logon-scoped default DACL.
//! A restricted token does not provide a network sandbox or universal read-only
//! access (objects granting write access to one of the restricting SIDs remain writable).

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io::{self, PipeReader, Read};
use std::marker::PhantomData;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    E_INVALIDARG, ERROR_BROKEN_PIPE, GENERIC_ALL, HANDLE, HANDLE_FLAG_INHERIT, HLOCAL, LocalFree,
    SetHandleInformation, WAIT_FAILED, WAIT_OBJECT_0,
};
use windows::Win32::Globalization::{
    CSTR_EQUAL, CSTR_GREATER_THAN, CSTR_LESS_THAN, CompareStringOrdinal,
};
use windows::Win32::Security::{
    ACL, ACL_REVISION, AddAccessAllowedAce, Authorization::ConvertStringSidToSidW,
    CreateRestrictedToken, CreateWellKnownSid, DISABLE_MAX_PRIVILEGE, GetTokenInformation,
    InitializeAcl, LUA_TOKEN, PSID, SID_AND_ATTRIBUTES, SetTokenInformation, TOKEN_ADJUST_DEFAULT,
    TOKEN_ASSIGN_PRIMARY, TOKEN_DEFAULT_DACL, TOKEN_DUPLICATE, TOKEN_GROUPS, TOKEN_QUERY,
    TokenDefaultDacl, TokenGroups, WELL_KNOWN_SID_TYPE, WRITE_RESTRICTED, WinCreatorOwnerRightsSid,
    WinWorldSid,
};
use windows::Win32::Storage::FileSystem::READ_CONTROL;
use windows::Win32::System::Pipes::PeekNamedPipe;
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, CreateProcessAsUserW,
    DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetCurrentProcess,
    GetExitCodeProcess, InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    OpenProcessToken, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_JOB_LIST,
    PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute,
    WaitForSingleObject,
};
use windows::core::{PCWSTR, PWSTR};

use crate::utils::process::{ChildProcessGuard, SPAWN_LOCK};

static TOKEN: OnceLock<Result<OwnedHandle, String>> = OnceLock::new();

fn token() -> io::Result<HANDLE> {
    TOKEN
        .get_or_init(|| create_token().map_err(|error| error.to_string()))
        .as_ref()
        .map(|token| HANDLE(token.as_raw_handle()))
        .map_err(|error| io::Error::other(error.clone()))
}

struct LocalSid(PSID);

impl Drop for LocalSid {
    fn drop(&mut self) {
        unsafe { LocalFree(Some(HLOCAL(self.0.0))) };
    }
}

fn known_sid(kind: WELL_KNOWN_SID_TYPE, buffer: &mut [u32; 17]) -> windows::core::Result<PSID> {
    let sid = PSID(buffer.as_mut_ptr().cast());
    let mut size = size_of_val(buffer) as u32;
    unsafe { CreateWellKnownSid(kind, None, Some(sid), &mut size)? };
    Ok(sid)
}

fn create_token() -> windows::core::Result<OwnedHandle> {
    let mut base = HANDLE::default();
    unsafe {
        OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY | TOKEN_ADJUST_DEFAULT,
            &mut base,
        )?;
    }
    let _base_owner = unsafe { OwnedHandle::from_raw_handle(base.0) };

    // The aligned buffer owns the logon SID for the duration of token creation.
    let mut len = 0;
    let _ = unsafe { GetTokenInformation(base, TokenGroups, None, 0, &mut len) };
    if (len as usize) < size_of::<TOKEN_GROUPS>() {
        return Err(windows::core::Error::from_hresult(E_INVALIDARG));
    }
    let mut groups = vec![0usize; (len as usize).div_ceil(size_of::<usize>())];
    unsafe {
        GetTokenInformation(
            base,
            TokenGroups,
            Some(groups.as_mut_ptr().cast()),
            len,
            &mut len,
        )?;
    }
    let token_groups = unsafe { &*groups.as_ptr().cast::<TOKEN_GROUPS>() };
    let offset = std::mem::offset_of!(TOKEN_GROUPS, Groups);
    let count = token_groups.GroupCount as usize;
    if count > (len as usize).saturating_sub(offset) / size_of::<SID_AND_ATTRIBUTES>() {
        return Err(windows::core::Error::from_hresult(E_INVALIDARG));
    }
    let entries = unsafe {
        std::slice::from_raw_parts(
            groups
                .as_ptr()
                .cast::<u8>()
                .add(offset)
                .cast::<SID_AND_ATTRIBUTES>(),
            count,
        )
    };
    const SE_GROUP_LOGON_ID: u32 = 0xc0000000;
    let logon_sid = entries
        .iter()
        .find(|group| group.Attributes & SE_GROUP_LOGON_ID == SE_GROUP_LOGON_ID)
        .map(|group| group.Sid)
        .ok_or_else(|| {
            windows::core::Error::new(E_INVALIDARG, "No logon SID on current process token")
        })?;

    let mut everyone_buffer = [0; 17];
    let everyone = known_sid(WinWorldSid, &mut everyone_buffer)?;

    // A fresh restricting SID has no pre-existing filesystem grants. No ACLs on the
    // host filesystem are modified to install this experiment.
    let [a, b, c, d]: [u32; 4] = rand::random();
    let restriction = format!("S-1-5-21-{a}-{b}-{c}-{d}");
    let restriction: Vec<u16> = restriction.encode_utf16().chain([0]).collect();
    let mut restricting_sid = LocalSid(PSID::default());
    unsafe { ConvertStringSidToSidW(PCWSTR(restriction.as_ptr()), &mut restricting_sid.0)? };

    let restrictions = [restricting_sid.0, logon_sid, everyone].map(|sid| SID_AND_ATTRIBUTES {
        Sid: sid,
        Attributes: 0,
    });
    let mut restricted = HANDLE::default();
    unsafe {
        CreateRestrictedToken(
            base,
            DISABLE_MAX_PRIVILEGE | LUA_TOKEN | WRITE_RESTRICTED,
            None,
            None,
            Some(&restrictions),
            &mut restricted,
        )?;
    }
    let owned = unsafe { OwnedHandle::from_raw_handle(restricted.0) };

    // Keep newly created processes and IPC objects usable within the same
    // logon session. OWNER RIGHTS suppresses the implicit owner WRITE_DAC grant.
    let mut owner_buffer = [0; 17];
    let owner = known_sid(WinCreatorOwnerRightsSid, &mut owner_buffer)?;
    let mut acl_buffer = [0u32; 64];
    let acl = acl_buffer.as_mut_ptr().cast::<ACL>();
    let default_dacl = TOKEN_DEFAULT_DACL { DefaultDacl: acl };
    unsafe {
        InitializeAcl(acl, size_of_val(&acl_buffer) as u32, ACL_REVISION)?;
        AddAccessAllowedAce(acl, ACL_REVISION, GENERIC_ALL.0, logon_sid)?;
        AddAccessAllowedAce(acl, ACL_REVISION, READ_CONTROL.0, owner)?;
        SetTokenInformation(
            restricted,
            TokenDefaultDacl,
            (&raw const default_dacl).cast(),
            size_of::<TOKEN_DEFAULT_DACL>() as u32,
        )?;
    }
    Ok(owned)
}

fn wide(value: &OsStr) -> io::Result<Vec<u16>> {
    let mut units: Vec<_> = value.encode_wide().collect();
    if units.contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "embedded NUL"));
    }
    units.push(0);
    Ok(units)
}

/// Quote an argument for the standard Windows C runtime argument parser.
fn quote_arg(command: &mut Vec<u16>, arg: &OsStr) -> io::Result<()> {
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    command.push(QUOTE);
    let mut slashes = 0;
    for ch in arg.encode_wide() {
        match ch {
            0 => return Err(io::Error::new(io::ErrorKind::InvalidInput, "embedded NUL")),
            SLASH => slashes += 1,
            _ => {
                command.extend(std::iter::repeat_n(SLASH, slashes));
                if ch == QUOTE {
                    command.extend(std::iter::repeat_n(SLASH, slashes + 1));
                }
                command.push(ch);
                slashes = 0;
            }
        }
    }
    command.extend(std::iter::repeat_n(SLASH, slashes * 2));
    command.push(QUOTE);
    Ok(())
}

fn system_cmd() -> io::Result<PathBuf> {
    let mut buffer = vec![0u16; 260];
    loop {
        let len = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
        if len == 0 {
            return Err(io::Error::last_os_error());
        }
        if len < buffer.len() {
            return Ok(PathBuf::from(OsString::from_wide(&buffer[..len])).join("cmd.exe"));
        }
        buffer.resize(len + 1, 0);
    }
}

/// Batch files use cmd.exe's parser, which is different from the CRT parser.
/// Support ordinary tool arguments and paths, with a conservative set of
/// restrictions on shell metacharacters and variable expansion.
fn batch_command_line(command: &Command, program: &Path) -> io::Result<Vec<u16>> {
    const INVALID: &str = "unsupported character in sandboxed batch command";
    let program = dunce::simplified(program);
    let program_bytes = program.as_os_str().as_encoded_bytes();
    let script = wide(program.as_os_str())?;
    if program_bytes.iter().any(|byte| b"\r\n\"%".contains(byte))
        || program_bytes.starts_with(b"\\\\?\\")
    {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, INVALID));
    }

    // Disable AutoRun and delayed expansion. /s strips the outer quote pair
    // while preserving the separately quoted script path and arguments.
    let mut line: Vec<u16> = "cmd.exe /d /e:on /v:off /s /c \"\""
        .encode_utf16()
        .collect();
    line.extend_from_slice(&script[..script.len() - 1]);
    line.push(b'"' as u16);
    for arg in command.get_args() {
        let units: Vec<_> = arg.encode_wide().collect();
        if arg
            .as_encoded_bytes()
            .iter()
            .any(|byte| byte.is_ascii_control() || b"!\"%&<>^|".contains(byte))
        {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, INVALID));
        }
        line.push(b' ' as u16);
        // Leave simple arguments such as --version unquoted, as Rust's
        // Command does for batch files. Quote spaces and other punctuation.
        let unquoted = !units.is_empty()
            && units.last() != Some(&(b'\\' as u16))
            && units.iter().all(|&ch| {
                u8::try_from(ch).is_ok_and(|byte| {
                    byte.is_ascii_alphanumeric() || b"#$*+-./:?@\\_".contains(&byte)
                })
            });
        if unquoted {
            line.extend(units);
        } else {
            quote_arg(&mut line, arg)?;
        }
    }
    line.extend([b'"' as u16, 0]);
    Ok(line)
}

fn launch_arguments(command: &Command) -> io::Result<(Vec<u16>, Vec<u16>)> {
    let program = Path::new(command.get_program());
    if program
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("bat") || ext.eq_ignore_ascii_case("cmd"))
    {
        return Ok((
            wide(system_cmd()?.as_os_str())?,
            batch_command_line(command, program)?,
        ));
    }
    let mut line = Vec::new();
    quote_arg(&mut line, command.get_program())?;
    for arg in command.get_args() {
        line.push(b' ' as u16);
        quote_arg(&mut line, arg)?;
    }
    line.push(0);
    Ok((wide(program.as_os_str())?, line))
}

/// Windows environment names use case-insensitive ordinal UTF-16 comparison.
#[derive(Eq)]
struct EnvironmentKey(Vec<u16>);

impl Ord for EnvironmentKey {
    fn cmp(&self, other: &Self) -> Ordering {
        match unsafe { CompareStringOrdinal(&self.0, &other.0, true) } {
            CSTR_LESS_THAN => Ordering::Less,
            CSTR_EQUAL => Ordering::Equal,
            CSTR_GREATER_THAN => Ordering::Greater,
            // Valid environment names are nonempty and fit in a Windows string.
            _ => self.0.cmp(&other.0),
        }
    }
}

impl PartialOrd for EnvironmentKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for EnvironmentKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

fn environment(command: &Command) -> io::Result<Vec<u16>> {
    let key = |name: &OsStr| EnvironmentKey(name.encode_wide().collect());
    let mut variables: BTreeMap<EnvironmentKey, (OsString, OsString)> = std::env::vars_os()
        .map(|(name, value)| (key(&name), (name, value)))
        .collect();
    for (name, value) in command.get_envs() {
        if let Some(value) = value {
            variables.insert(key(name), (name.to_owned(), value.to_owned()));
        } else {
            variables.remove(&key(name));
        }
    }
    let mut block = Vec::new();
    for (name, value) in variables.into_values() {
        let mut name = wide(&name)?;
        name.pop();
        block.extend(name);
        block.push(b'=' as u16);
        block.extend(wide(&value)?);
    }
    if block.is_empty() {
        block.push(0);
    }
    block.push(0);
    Ok(block)
}

struct Attributes<'a> {
    // The attribute list references its backing storage.
    storage: Vec<usize>,
    initialized: bool,
    _handles: PhantomData<&'a [HANDLE]>,
}

impl<'a> Attributes<'a> {
    fn new(handles: &'a [HANDLE], jobs: &'a [HANDLE]) -> windows::core::Result<Self> {
        let mut len = 0;
        let _ = unsafe { InitializeProcThreadAttributeList(None, 2, None, &mut len) };
        let mut attrs = Self {
            storage: vec![0usize; len.div_ceil(size_of::<usize>())],
            initialized: false,
            _handles: PhantomData,
        };
        let list = attrs.list();
        unsafe { InitializeProcThreadAttributeList(Some(list), 2, None, &mut len)? };
        attrs.initialized = true;
        unsafe {
            UpdateProcThreadAttribute(
                list,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                Some(handles.as_ptr().cast()),
                size_of_val(handles),
                None,
                None,
            )?;
            UpdateProcThreadAttribute(
                list,
                0,
                PROC_THREAD_ATTRIBUTE_JOB_LIST as usize,
                Some(jobs.as_ptr().cast()),
                size_of_val(jobs),
                None,
                None,
            )?;
        }
        Ok(attrs)
    }

    fn list(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        LPPROC_THREAD_ATTRIBUTE_LIST(self.storage.as_mut_ptr().cast())
    }
}

impl Drop for Attributes<'_> {
    fn drop(&mut self) {
        if self.initialized {
            unsafe { DeleteProcThreadAttributeList(self.list()) };
        }
    }
}

pub(super) fn output(command: &Command, timeout: Duration) -> io::Result<Option<Output>> {
    let token = token()?;
    let (application, mut line) = launch_arguments(command)?;
    let directory = command
        .get_current_dir()
        .map(|dir| wide(dir.as_os_str()))
        .transpose()?;
    let environment = environment(command)?;

    let mut guard = ChildProcessGuard::new_job()?;
    let jobs = [guard.handle()];
    let (mut stdout, stdout_write) = io::pipe()?;
    let (mut stderr, stderr_write) = io::pipe()?;
    let stdin = std::fs::File::open("NUL")?;
    let handles = [
        HANDLE(stdin.as_raw_handle()),
        HANDLE(stdout_write.as_raw_handle()),
        HANDLE(stderr_write.as_raw_handle()),
    ];
    let mut info = PROCESS_INFORMATION::default();
    {
        let _lock = SPAWN_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let launched = (|| -> windows::core::Result<()> {
            for handle in handles {
                unsafe {
                    SetHandleInformation(handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT)?
                };
            }
            let mut attrs = Attributes::new(&handles, &jobs)?;
            let mut startup = STARTUPINFOEXW::default();
            startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            startup.StartupInfo.hStdInput = handles[0];
            startup.StartupInfo.hStdOutput = handles[1];
            startup.StartupInfo.hStdError = handles[2];
            startup.lpAttributeList = attrs.list();
            unsafe {
                CreateProcessAsUserW(
                    Some(token),
                    PCWSTR(application.as_ptr()),
                    Some(PWSTR(line.as_mut_ptr())),
                    None,
                    None,
                    true,
                    CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT,
                    Some(environment.as_ptr().cast()),
                    PCWSTR(
                        directory
                            .as_ref()
                            .map_or(std::ptr::null(), |dir| dir.as_ptr()),
                    ),
                    &startup.StartupInfo,
                    &mut info,
                )
            }
        })();
        // Close all inheritable handles before releasing the launch lock.
        drop((stdin, stdout_write, stderr_write));
        launched.map_err(io::Error::other)?;
    }
    let _process = unsafe { OwnedHandle::from_raw_handle(info.hProcess.0) };
    let _thread = unsafe { OwnedHandle::from_raw_handle(info.hThread.0) };
    let start = Instant::now();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut stdout_closed = false;
    let mut stderr_closed = false;
    loop {
        let previous_bytes = (out.len(), err.len());
        if !stdout_closed {
            stdout_closed = drain(&mut stdout, &mut out)?;
        }
        if !stderr_closed {
            stderr_closed = drain(&mut stderr, &mut err)?;
        }
        let wait = unsafe { WaitForSingleObject(info.hProcess, 0) };
        if wait == WAIT_FAILED {
            return Err(io::Error::last_os_error());
        }
        if wait == WAIT_OBJECT_0 && stdout_closed && stderr_closed {
            let mut code = 0;
            unsafe { GetExitCodeProcess(info.hProcess, &mut code) }.map_err(io::Error::other)?;
            guard.disarm();
            return Ok(Some(Output {
                status: std::process::ExitStatus::from_raw(code),
                stdout: out,
                stderr: err,
            }));
        }
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Ok(None);
        }
        if previous_bytes == (out.len(), err.len()) {
            // With both pipes closed, wait for the process itself. Otherwise
            // poll again only when neither stream made progress.
            if wait != WAIT_OBJECT_0 {
                let millis = if stdout_closed && stderr_closed {
                    remaining.as_millis().min(u32::MAX as u128 - 1) as u32
                } else {
                    1
                };
                let wait = unsafe { WaitForSingleObject(info.hProcess, millis.max(1)) };
                if wait == WAIT_FAILED {
                    return Err(io::Error::last_os_error());
                }
            } else {
                // A descendant can retain a pipe after the main process exits.
                std::thread::sleep(remaining.min(Duration::from_millis(1)));
            }
        }
    }
}

// Poll both pipes without blocking on either one or on a descendant retaining
// a write handle. Closing the job on timeout terminates its contained children.
fn drain(pipe: &mut PipeReader, output: &mut Vec<u8>) -> io::Result<bool> {
    let mut available = 0;
    let peek = unsafe {
        PeekNamedPipe(
            HANDLE(pipe.as_raw_handle()),
            None,
            0,
            None,
            Some(&mut available),
            None,
        )
    };
    match peek {
        Err(error) if error.code() == ERROR_BROKEN_PIPE.to_hresult() => return Ok(true),
        Err(error) => return Err(io::Error::other(error)),
        Ok(()) => {}
    }
    if available > 0 {
        let mut buffer = [0; 16 * 1024];
        let len = (available as usize).min(buffer.len());
        let read = pipe.read(&mut buffer[..len])?;
        output.extend_from_slice(&buffer[..read]);
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{create_sandboxed_command, read_file, sandbox::PromptCommand};
    use std::io::Write;

    fn probe(directory: &Path) -> PromptCommand {
        let mut command = create_sandboxed_command(std::env::current_exe().unwrap()).unwrap();
        command.args([
            "--exact",
            "utils::sandbox::windows::tests::sandbox_child",
            "--ignored",
            "--nocapture",
        ]);
        command
            .current_dir(directory)
            .env("STARSHIP_SANDBOX_TEST", "space \"quote\" \\");
        command
    }

    #[test]
    fn write_restricted_child_reads_but_cannot_write() {
        let directory = tempfile::tempdir().unwrap();
        let fixture = directory.path().join("input.txt");
        std::fs::write(&fixture, "readable").unwrap();

        assert_eq!(token().unwrap(), token().unwrap());
        let result = probe(directory.path())
            .output_timeout(Duration::from_secs(10))
            .expect("launch restricted child")
            .expect("child must finish");
        assert!(result.status.success(), "{result:?}");
        assert!(String::from_utf8_lossy(&result.stdout).contains("readable"));
        assert!(String::from_utf8_lossy(&result.stderr).contains("probe stderr"));
        assert_eq!(read_file(&fixture).unwrap(), "readable");
        assert!(!directory.path().join("output.txt").exists());
    }

    #[test]
    fn sandbox_timeout_terminates_child() {
        let directory = tempfile::tempdir().unwrap();
        let mut command = probe(directory.path());
        command.env("STARSHIP_SANDBOX_TEST_SLEEP", "1");
        assert!(
            command
                .output_timeout(Duration::from_millis(100))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn sandbox_runs_standard_windows_program() {
        let result = create_sandboxed_command("whoami.exe")
            .unwrap()
            .output_timeout(Duration::from_secs(10))
            .unwrap()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        assert!(!result.stdout.is_empty());
    }

    #[test]
    fn sandbox_runs_batch_shims() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("input.txt"), "readable").unwrap();
        for extension in ["cmd", "bat"] {
            let script = directory.path().join(format!("version probe.{extension}"));
            std::fs::write(
                &script,
                "@echo off\r\nif not \"%1\"==\"--version\" exit /b 3\r\necho %~2\r\ntype input.txt\r\n>output.txt echo denied\r\nexit /b 0\r\n",
            )
            .unwrap();
            let result = create_sandboxed_command(&script)
                .unwrap()
                .args(["--version", "two words"])
                .current_dir(directory.path())
                .output_timeout(Duration::from_secs(10))
                .unwrap()
                .unwrap();
            assert!(result.status.success(), "{result:?}");
            let output = String::from_utf8_lossy(&result.stdout);
            assert!(output.contains("two words"), "{output:?}");
            assert!(output.contains("readable"), "{output:?}");
            assert!(!directory.path().join("output.txt").exists());
        }
    }

    #[test]
    fn batch_arguments_reject_variable_expansion() {
        let directory = tempfile::tempdir().unwrap();
        let script = directory.path().join("version.cmd");
        std::fs::write(&script, "@echo off\r\n").unwrap();
        let mut command = crate::utils::create_command(&script).unwrap();
        command.arg("100% done");
        assert_eq!(
            launch_arguments(&command).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn environment_names_use_windows_ordinal_comparison() {
        let upper = EnvironmentKey("PATH".encode_utf16().collect());
        let lower = EnvironmentKey("Path".encode_utf16().collect());
        assert!(upper == lower);
        assert!(EnvironmentKey(vec![0xd800]) != EnvironmentKey(vec![0xd801]));
    }

    #[test]
    fn sandbox_drains_large_output_from_both_pipes() {
        let directory = tempfile::tempdir().unwrap();
        let result = probe(directory.path())
            .env("STARSHIP_SANDBOX_TEST_OUTPUT", "1")
            .output_timeout(Duration::from_secs(3))
            .unwrap()
            .expect("drain both streams before timeout");
        assert!(result.status.success());
        assert!(result.stdout.iter().filter(|&&byte| byte == b'o').count() >= 2 * 1024 * 1024);
        assert!(result.stderr.iter().filter(|&&byte| byte == b'e').count() >= 2 * 1024 * 1024);
    }

    #[test]
    #[ignore = "launched by the restricted-token test"]
    fn sandbox_child() {
        if std::env::var_os("STARSHIP_SANDBOX_TEST").is_none() {
            return;
        }
        assert_eq!(
            std::env::var("STARSHIP_SANDBOX_TEST").unwrap(),
            "space \"quote\" \\"
        );
        if std::env::var_os("STARSHIP_SANDBOX_TEST_SLEEP").is_some() {
            std::thread::sleep(Duration::from_secs(30));
            return;
        }
        if std::env::var_os("STARSHIP_SANDBOX_TEST_OUTPUT").is_some() {
            let mut stdout = io::stdout().lock();
            let mut stderr = io::stderr().lock();
            for _ in 0..128 {
                stdout.write_all(&[b'o'; 16 * 1024]).unwrap();
                stderr.write_all(&[b'e'; 16 * 1024]).unwrap();
            }
            return;
        }
        assert_eq!(read_file("input.txt").unwrap(), "readable");
        assert!(std::fs::write("input.txt", "modified").is_err());
        assert!(std::fs::write("output.txt", "modified").is_err());
        println!("readable");
        eprintln!("probe stderr");
    }
}
