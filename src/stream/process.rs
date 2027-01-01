//! What a stream does as a process a shell reads from: it ends with its reader.

use std::io;
use std::process;

/// Prepares this process to stream to a shell that may stop reading at any
/// moment.
pub fn start() {
    #[cfg(unix)]
    watch_reader();
}

/// Ends the process now that its stream has, whatever still renders.
pub fn end(streamed: io::Result<()>) -> ! {
    match streamed {
        Ok(()) => process::exit(0),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => process::exit(0),
        Err(error) => {
            log::error!("Unable to stream the prompt: {error}");
            process::exit(1)
        }
    }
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
        process::exit(0)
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
