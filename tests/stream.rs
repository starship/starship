//! `starship prompt --stream` as the process a shell runs, and when that
//! ends. What it draws is tested beside the code that draws it.
#![cfg(unix)]

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::ops::{Deref, DerefMut};
use std::os::fd::AsFd;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use tempfile::TempDir;

/// Generous, as a busy machine is slow without being wrong.
const TIMEOUT: Duration = Duration::from_secs(20);

/// What `check` returns, once it returns something.
fn wait_for<T>(what: &str, mut check: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        if let Some(found) = check() {
            return found;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

/// A stream of a prompt configured by `configuration`, in `directory`.
#[expect(clippy::disallowed_methods, reason = "the path is this build's own")]
fn stream(directory: &Path, configuration: &str) -> Command {
    let path = directory.join("starship.toml");
    fs::write(&path, configuration).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_starship"));
    command
        .args(["prompt", "--stream"])
        .current_dir(directory)
        .env("STARSHIP_CONFIG", path)
        .env("STARSHIP_CACHE", directory.join("cache"))
        .env("TERM", "xterm-256color")
        .env_remove("STARSHIP_LOG")
        .env_remove("STARSHIP_SHELL")
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    command
}

/// A running stream, ended should the test fail before it ends on its own.
struct Stream(Child);

impl Deref for Stream {
    type Target = Child;

    fn deref(&self) -> &Child {
        &self.0
    }
}

impl DerefMut for Stream {
    fn deref_mut(&mut self) -> &mut Child {
        &mut self.0
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[expect(clippy::disallowed_methods, reason = "Starship's helper is its own")]
fn spawn(command: &mut Command) -> Stream {
    Stream(command.spawn().unwrap())
}

fn exit(child: &mut Child) -> ExitStatus {
    wait_for("the stream to end", || child.try_wait().unwrap())
}

/// The next pair of prompts the stream draws. Each read waits for no longer
/// than the timeout, as one that has nothing to read would wait forever.
fn prompts(stream: &mut BufReader<impl Read + AsFd>) -> [String; 2] {
    [(); 2].map(|()| {
        let mut prompt = Vec::new();
        while prompt.last() != Some(&0) {
            if stream.buffer().is_empty() {
                let mut output = [PollFd::new(stream.get_ref().as_fd(), PollFlags::POLLIN)];
                let ready = poll(&mut output, PollTimeout::try_from(TIMEOUT).unwrap()).unwrap();
                assert_ne!(0, ready, "timed out waiting for a prompt");
            }
            let read = stream.fill_buf().unwrap();
            assert!(!read.is_empty(), "a prompt ends with a NUL");
            let end = read.iter().position(|&byte| byte == 0);
            let taken = end.map_or(read.len(), |end| end + 1);
            prompt.extend_from_slice(&read[..taken]);
            stream.consume(taken);
        }
        prompt.pop();
        String::from_utf8(prompt).unwrap()
    })
}

/// A prompt whose module creates `running`, then never finishes.
fn never_finishing(asynchronous: bool) -> String {
    format!(
        r#"
add_newline = false
format = "first${{custom.slow}}"
[async]
enabled = {asynchronous}
[custom.slow]
command = 'touch running; exec sleep 60'
shell = ["/bin/sh"]
when = true
ignore_timeout = true
"#
    )
}

#[test]
fn a_stream_ends_once_nothing_reads_it() {
    for asynchronous in [true, false] {
        let directory = TempDir::new().unwrap();
        let mut child = spawn(&mut stream(
            directory.path(),
            &never_finishing(asynchronous),
        ));
        let mut output = BufReader::new(child.stdout.take().unwrap());
        if asynchronous {
            assert_eq!(["first", ""], prompts(&mut output).each_ref());
        }
        wait_for("the module to run", || {
            directory.path().join("running").exists().then_some(())
        });
        assert_eq!(None, child.try_wait().unwrap(), "it streams while read");

        drop(output);
        assert!(exit(&mut child).success());
    }
}
