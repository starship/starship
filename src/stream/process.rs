//! What a stream does as a process a shell reads from: it ends with its
//! reader, takes the commands of its modules with it, and stays out of the
//! line being typed.

use std::io;
use std::process;

/// Prepares this process to stream to a shell that may stop reading, or be
/// typed into, at any moment.
pub fn start() {
    #[cfg(unix)]
    {
        use nix::sys::signal::{SigHandler, Signal, signal};
        use nix::unistd::{Pid, setpgid};
        // Lead a group that the commands of modules join, to end them with it.
        // This fails for a process that already leads one, as it wants to.
        let _ = setpgid(Pid::from_raw(0), Pid::from_raw(0));
        // Outside the foreground group, `stty tostop` would stop this process
        // for writing a warning to the terminal.
        // SAFETY: ignoring a signal installs no handler.
        let _ = unsafe { signal(Signal::SIGTTOU, SigHandler::SigIgn) };
        watch_reader();
    }
}

/// Ends the process now that its stream has, whatever still renders.
pub fn end(streamed: io::Result<()>) -> ! {
    match streamed {
        // Every module has rendered, so no command is left to end.
        Ok(()) => process::exit(0),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => abandon(0),
        Err(error) => {
            log::error!("Unable to stream the prompt: {error}");
            abandon(1)
        }
    }
}

/// Exits while modules may still render, ending their commands.
///
/// Only for a stream that lost its reader: a shell can put what reads a
/// stream in the group the stream leads, as in `starship ... | reader`.
/// Windows has no such groups, so commands there run on until they time out.
fn abandon(code: i32) -> ! {
    #[cfg(unix)]
    {
        use nix::sys::signal::{SigHandler, Signal, killpg, signal};
        use nix::unistd::{getpgrp, getpid};
        // A group led by another process is not this one's to end.
        if getpgrp() == getpid() {
            // SAFETY: ignoring a signal installs no handler.
            let _ = unsafe { signal(Signal::SIGTERM, SigHandler::SigIgn) };
            let _ = killpg(getpgrp(), Signal::SIGTERM);
        }
    }
    process::exit(code)
}

/// Ends the process the moment nothing reads its standard output, rather than
/// at its next write, which a slow module can put off for long. Windows still
/// waits for that write.
#[cfg(unix)]
fn watch_reader() {
    use nix::sys::stat::{SFlag, fstat};
    use std::os::fd::AsFd;

    let stdout = io::stdout();
    let is_pipe = fstat(stdout.as_fd()).is_ok_and(|status| {
        SFlag::from_bits_truncate(status.st_mode) & SFlag::S_IFMT == SFlag::S_IFIFO
    });
    if !is_pipe {
        return;
    }
    let watch = move || {
        wait_until_unread(stdout.as_fd());
        abandon(0)
    };
    if let Err(error) = std::thread::Builder::new().spawn(watch) {
        log::debug!("Unable to watch for the shell to stop reading: {error}");
    }
}

/// Waits until nothing reads the pipe `writer` writes to.
#[cfg(unix)]
fn wait_until_unread(writer: std::os::fd::BorrowedFd) {
    use nix::errno::Errno;
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};

    // Once unread, the writing end of a pipe polls in error on Linux, and
    // readable or hung up elsewhere.
    let mut pipe = [PollFd::new(writer, PollFlags::POLLIN)];
    while poll(&mut pipe, PollTimeout::NONE) == Err(Errno::EINTR) {}
}

/// Closes the error output, which the log outlives, so that nothing reported
/// from now on lands in the line being typed, and a shell reading it, such as
/// PowerShell, sees it end.
pub fn close_error_output() {
    #[cfg(unix)]
    if let Ok(null) = std::fs::File::options().write(true).open("/dev/null") {
        let _ = nix::unistd::dup2_stderr(null);
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::{AsRawHandle, IntoRawHandle};
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, SetStdHandle};
        let Ok(null) = std::fs::File::options().write(true).open("NUL") else {
            return;
        };
        // Another standard handle can be the same one.
        let shared = [io::stdout().as_raw_handle(), io::stdin().as_raw_handle()];
        // SAFETY: the null device stays open for as long as the process runs,
        // and the inherited handle is closed only once nothing refers to it.
        unsafe {
            let inherited = GetStdHandle(STD_ERROR_HANDLE);
            if SetStdHandle(STD_ERROR_HANDLE, HANDLE(null.into_raw_handle())).is_ok()
                && let Ok(inherited) = inherited
                && !shared.contains(&inherited.0)
            {
                let _ = CloseHandle(inherited);
            }
        }
    }
}
