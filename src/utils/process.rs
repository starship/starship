use std::ffi::OsStr;
use std::io;
#[cfg(windows)]
use std::mem::size_of;
#[cfg(windows)]
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

use process_control::{ChildExt, Control};

/// Prepare the standard stdio configuration for a resolved executable.
pub(super) fn command(program: impl AsRef<OsStr>) -> Command {
    #[allow(clippy::disallowed_methods)]
    let mut command = Command::new(program);
    command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    command
}

/// Serialize Starship's command launches while the native Windows sandbox has
/// temporarily inheritable pipe handles.
#[cfg(windows)]
pub(super) static SPAWN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn spawn(command: &mut Command) -> std::io::Result<Child> {
    #[cfg(windows)]
    let _lock = SPAWN_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    command.spawn()
}

pub(super) fn output_timeout(
    command: &mut Command,
    timeout: Duration,
) -> io::Result<Option<Output>> {
    let child = spawn(command)?;
    let mut guard = ChildProcessGuard::new(&child);
    let result = child
        .controlled_with_output()
        .time_limit(timeout)
        .terminate_for_timeout()
        .wait();
    if matches!(result, Ok(Some(_))) {
        guard.disarm();
    }
    result.map(|output| output.map(process_control::Output::into_std_lossy))
}

#[cfg(windows)]
use windows::{
    Win32::{
        Foundation::{
            CloseHandle, HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAGS, INVALID_HANDLE_VALUE,
            SetHandleInformation,
        },
        System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_BREAKAWAY_OK,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
        },
    },
    core::PCWSTR,
};

/// Prevent child processes on Windows from inheriting Starship's standard handles.
///
/// When invoked from a shell (such as PowerShell) that captures stdout/stderr via
/// anonymous pipes, clearing `HANDLE_FLAG_INHERIT` stops descendant processes from
/// inheriting write ends of the parent shell's pipes and hanging the prompt.
pub fn disable_stdio_handle_inheritance() {
    #[cfg(windows)]
    {
        clear_handle_inherit_flag(std::io::stdin().as_raw_handle());
        clear_handle_inherit_flag(std::io::stdout().as_raw_handle());
        clear_handle_inherit_flag(std::io::stderr().as_raw_handle());
    }
}

#[cfg(windows)]
fn clear_handle_inherit_flag(raw: RawHandle) {
    if raw.is_null() {
        return;
    }
    let handle = HANDLE(raw);
    if handle == INVALID_HANDLE_VALUE {
        return;
    }
    if let Err(err) =
        unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0)) }
    {
        log::debug!("Failed to clear HANDLE_FLAG_INHERIT on handle {raw:?}: {err:?}");
    }
}

/// Ensures that on Windows a timed-out or abnormally dropped child process and non-breakaway
/// descendants (including suspended or nested-job grandchildren) are terminated via a
/// Windows Job Object.
///
/// `JOB_OBJECT_LIMIT_BREAKAWAY_OK` is set so children that explicitly pass
/// `CREATE_BREAKAWAY_FROM_JOB` never fail with `ERROR_ACCESS_DENIED`, while
/// `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK` is omitted so nested launchers (e.g. `pip`'s
/// distlib) cannot let grandchildren escape silently. On normal completion, [`Self::disarm`]
/// clears `KILL_ON_JOB_CLOSE` and closes the job handle so detached processes keep running.
#[cfg(windows)]
pub struct ChildProcessGuard(Option<HANDLE>);

#[cfg(not(windows))]
pub struct ChildProcessGuard;

impl ChildProcessGuard {
    /// Assign `child` to a fresh Windows Job Object with
    /// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_BREAKAWAY_OK`.
    #[cfg(windows)]
    pub fn new(child: &Child) -> Self {
        // Standard Command launches have a race between spawn and job assignment.
        // The native sandbox backend uses PROC_THREAD_ATTRIBUTE_JOB_LIST instead.
        let result = Self::new_job().and_then(|guard| {
            unsafe { AssignProcessToJobObject(guard.handle(), HANDLE(child.as_raw_handle())) }
                .map_err(std::io::Error::other)?;
            Ok(guard)
        });
        result.unwrap_or_else(|err| {
            log::debug!("Unable to attach child to job: {err:?}");
            Self(None)
        })
    }

    /// Create a job before launch so a native process can join it atomically.
    #[cfg(windows)]
    pub(super) fn new_job() -> std::io::Result<Self> {
        create_job().map(|job| Self(Some(job)))
    }

    #[cfg(windows)]
    pub(super) fn handle(&self) -> HANDLE {
        self.0.expect("job must be armed during process creation")
    }

    #[cfg(not(windows))]
    pub fn new(_child: &Child) -> Self {
        Self
    }

    /// Clear `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and close the job handle without
    /// terminating any processes still inside it.
    #[cfg(windows)]
    pub fn disarm(&mut self) {
        if let Some(job) = self.0.take() {
            let info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            if let Err(err) = unsafe {
                SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    (&raw const info).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            } {
                log::debug!("Failed to clear JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: {err:?}");
            }
            let _ = unsafe { CloseHandle(job) };
        }
    }

    #[cfg(not(windows))]
    pub fn disarm(&mut self) {}
}

#[cfg(windows)]
fn create_job() -> std::io::Result<HANDLE> {
    let job = unsafe { CreateJobObjectW(None, PCWSTR::null()) }.map_err(std::io::Error::other)?;

    let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    // Allow explicit CREATE_BREAKAWAY_FROM_JOB so children that intentionally detach
    // helpers never fail with ERROR_ACCESS_DENIED, while omitting SILENT_BREAKAWAY_OK
    // so nested launchers (e.g. pip's distlib) cannot let grandchildren escape silently.
    info.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_BREAKAWAY_OK;

    if let Err(err) = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const info).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } {
        let _ = unsafe { CloseHandle(job) };
        return Err(std::io::Error::other(err));
    }

    Ok(job)
}

#[cfg(windows)]
impl Drop for ChildProcessGuard {
    fn drop(&mut self) {
        if let Some(job) = self.0.take() {
            let _ = unsafe { TerminateJobObject(job, 1) };
            let _ = unsafe { CloseHandle(job) };
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::io::Read as _;
    use std::process::Stdio;
    use std::time::Duration;

    use windows::Win32::{
        Foundation::{GetHandleInformation, WAIT_OBJECT_0},
        System::{
            JobObjects::{JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK, QueryInformationJobObject},
            Threading::{
                GetCurrentThread, OpenProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
                TerminateProcess, WaitForSingleObject,
            },
        },
    };

    use super::*;
    use crate::utils::{create_command, exec_timeout, read_file};

    #[test]
    fn disable_stdio_handle_inheritance_clears_std_handles() {
        crate::disable_stdio_handle_inheritance();

        let mut checked = 0;
        for raw in [
            std::io::stdin().as_raw_handle(),
            std::io::stdout().as_raw_handle(),
            std::io::stderr().as_raw_handle(),
        ] {
            if raw.is_null() || HANDLE(raw) == INVALID_HANDLE_VALUE {
                continue;
            }
            let mut flags = 0u32;
            unsafe { GetHandleInformation(HANDLE(raw), &mut flags) }.unwrap();
            assert_eq!(flags & HANDLE_FLAG_INHERIT.0, 0);
            checked += 1;
        }
        assert!(checked > 0, "expected at least one checkable std handle");
    }

    #[test]
    fn clear_handle_inherit_flag_prevents_child_pipe_inheritance() {
        let (mut rx, tx) = std::io::pipe().unwrap();
        let tx_handle = HANDLE(tx.as_raw_handle());

        let lock = SPAWN_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        unsafe { SetHandleInformation(tx_handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }
            .unwrap();

        let mut flags = 0u32;
        unsafe { GetHandleInformation(tx_handle, &mut flags) }.unwrap();
        assert_ne!(flags & HANDLE_FLAG_INHERIT.0, 0);

        clear_handle_inherit_flag(tx.as_raw_handle());

        unsafe { GetHandleInformation(tx_handle, &mut flags) }.unwrap();
        assert_eq!(flags & HANDLE_FLAG_INHERIT.0, 0);
        drop(lock);

        // A child spawned with Stdio::null() must not inherit tx once its inherit bit is cleared.
        let mut cmd = create_command("ping.exe").unwrap();
        cmd.args(["-n", "30", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = spawn(&mut cmd).unwrap();
        drop(tx);

        let mut buf = [0u8; 1];
        let read_res = rx.read(&mut buf);
        let still_running = child.try_wait().unwrap().is_none();
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(read_res.unwrap(), 0, "child inherited pipe write handle");
        assert!(
            still_running,
            "EOF only arrived after child exited: child inherited pipe write handle"
        );

        // Null, invalid, and pseudo-handles should be ignored or logged without panicking.
        clear_handle_inherit_flag(std::ptr::null_mut());
        clear_handle_inherit_flag(INVALID_HANDLE_VALUE.0);
        clear_handle_inherit_flag(unsafe { GetCurrentThread() }.0);
    }

    #[test]
    fn exec_timeout_terminates_grandchild_on_timeout() {
        let dir = tempfile::tempdir().unwrap();
        let pid_file = dir.path().join("grandchild.pid");
        let pid_path = pid_file.to_string_lossy().replace('\'', "''");

        let script = format!(
            "$p = Start-Process ping.exe -NoNewWindow -PassThru -ArgumentList '-n','30','127.0.0.1'; \
             [IO.File]::WriteAllText('{pid_path}', $p.Id.ToString()); \
             Start-Sleep -Seconds 30"
        );

        let mut cmd = create_command("powershell.exe").unwrap();
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script]);

        let output = exec_timeout(&mut cmd, Duration::from_secs(10));
        assert!(
            output.is_none(),
            "expected timed-out command to return None"
        );

        let pid: u32 = read_file(&pid_file)
            .expect("grandchild pid file should have been written before timeout")
            .trim()
            .parse()
            .expect("valid grandchild pid");

        if let Ok(proc_handle) =
            unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid) }
        {
            let wait_res = unsafe { WaitForSingleObject(proc_handle, 2000) };
            if wait_res != WAIT_OBJECT_0 {
                let _ = unsafe { TerminateProcess(proc_handle, 1) };
                let _ = unsafe { CloseHandle(proc_handle) };
                panic!("grandchild process {pid} survived timeout: {wait_res:?}");
            }
            let _ = unsafe { CloseHandle(proc_handle) };
        }
    }

    #[test]
    fn job_disarm_preserves_child_on_normal_exit() {
        let mut cmd = create_command("ping.exe").unwrap();
        cmd.args(["-n", "30", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = spawn(&mut cmd).unwrap();

        let mut guard = ChildProcessGuard::new(&child);
        if let Some(job) = guard.0 {
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            unsafe {
                QueryInformationJobObject(
                    Some(job),
                    JobObjectExtendedLimitInformation,
                    (&raw mut info).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                    None,
                )
            }
            .unwrap();
            let flags = info.BasicLimitInformation.LimitFlags;
            assert_eq!(
                flags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            );
            assert_eq!(
                flags & JOB_OBJECT_LIMIT_BREAKAWAY_OK,
                JOB_OBJECT_LIMIT_BREAKAWAY_OK
            );
            assert_eq!((flags & JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK).0, 0);
        }

        guard.disarm();
        drop(guard);

        let still_running = child.try_wait().unwrap().is_none();
        let _ = child.kill();
        let _ = child.wait();
        assert!(
            still_running,
            "disarmed guard should not kill child on drop"
        );
    }
}
