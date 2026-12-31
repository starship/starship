#[cfg(windows)]
use std::os::windows::io::{AsRawHandle, RawHandle};

#[cfg(windows)]
use windows::Win32::Foundation::{
    HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAGS, INVALID_HANDLE_VALUE, SetHandleInformation,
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

#[cfg(all(test, windows))]
mod tests {
    use std::io::Read as _;
    use std::process::Stdio;

    use windows::Win32::{Foundation::GetHandleInformation, System::Threading::GetCurrentThread};

    use super::*;
    use crate::utils::{create_command, spawn};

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

        unsafe { SetHandleInformation(tx_handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }
            .unwrap();

        let mut flags = 0u32;
        unsafe { GetHandleInformation(tx_handle, &mut flags) }.unwrap();
        assert_ne!(flags & HANDLE_FLAG_INHERIT.0, 0);

        clear_handle_inherit_flag(tx.as_raw_handle());

        unsafe { GetHandleInformation(tx_handle, &mut flags) }.unwrap();
        assert_eq!(flags & HANDLE_FLAG_INHERIT.0, 0);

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
}
