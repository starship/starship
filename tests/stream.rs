//! `starship prompt --stream` as the process a shell runs: when it ends, what
//! it takes with it, and what it reports. What it draws is tested beside the
//! code that draws it.
#![cfg(unix)]

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::ops::{Deref, DerefMut};
use std::os::fd::AsFd;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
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
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// A running stream, ended with the commands of its modules should the test
/// fail before it ends on its own.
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
        // Once waited for, its ID can be another's.
        if let Ok(None) = self.0.try_wait() {
            // It leads the group its commands join, once it has started.
            let _ = signal::killpg(Pid::from_raw(self.0.id().cast_signed()), Signal::SIGKILL);
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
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

/// A prompt whose module writes the ID of its process to `running`, then
/// never finishes.
fn never_finishing(asynchronous: bool) -> String {
    format!(
        r#"
add_newline = false
format = "first${{custom.slow}}"
[async]
enabled = {asynchronous}
[custom.slow]
command = 'echo $$ > running.new; mv running.new running; exec sleep 60'
shell = ["/bin/sh"]
when = true
ignore_timeout = true
"#
    )
}

/// The process [`never_finishing`] runs in `directory`, once it does.
fn running(directory: &Path) -> Pid {
    let path = directory.join("running");
    let line = wait_for("the module to run", || {
        BufReader::new(fs::File::open(&path).ok()?).lines().next()
    });
    Pid::from_raw(line.unwrap().trim().parse().unwrap())
}

#[test]
fn a_stream_and_its_commands_end_once_nothing_reads_it() {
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
        let command = running(directory.path());
        assert_eq!(None, child.try_wait().unwrap(), "it streams while read");

        drop(output);
        assert!(exit(&mut child).success());
        wait_for("the module's command to end", || {
            signal::kill(command, None).is_err().then_some(())
        });
    }
}

/// An interactive shell makes the first process of a pipeline lead the group
/// of all of them, so a stream ending must not end the rest of its group.
#[test]
#[expect(clippy::disallowed_methods, reason = "a neighbor, not a module's")]
fn a_finished_stream_leaves_the_rest_of_its_pipeline_alone() {
    let directory = TempDir::new().unwrap();
    // Renders until the neighbor has joined the group, which must still exist.
    let configuration = r#"
add_newline = false
format = "${custom.waiting}"
[async]
enabled = false
[custom.waiting]
command = "until [ -e joined ]; do sleep 0.01; done; printf done"
shell = ["/bin/sh"]
when = true
ignore_timeout = true
format = "$output"
"#;
    let mut child = spawn(stream(directory.path(), configuration).process_group(0));
    let mut neighbor = Command::new("/bin/sh")
        .args(["-c", "cat; exit 7"])
        .process_group(child.id().cast_signed())
        .stdin(child.stdout.take().unwrap())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    fs::write(directory.path().join("joined"), "").unwrap();
    assert!(exit(&mut child).success());
    let mut read = neighbor.stdout.take().unwrap();
    assert_eq!(
        ["done", ""],
        prompts(&mut BufReader::new(&mut read)).each_ref()
    );
    assert_eq!(Some(7), exit(&mut neighbor).code(), "ended by a signal");
}

/// Warnings show above the prompt, and nothing can follow them once there is
/// one: the error output closes with the first paint, not with the stream.
#[test]
fn a_stream_reports_nothing_once_it_has_drawn() {
    let directory = TempDir::new().unwrap();
    let configuration = format!("right_format = '['{}", never_finishing(true));
    let mut child = spawn(&mut stream(directory.path(), &configuration));
    let mut output = BufReader::new(child.stdout.take().unwrap());
    prompts(&mut output);

    let mut reported = String::new();
    let (sender, receiver) = std::sync::mpsc::channel();
    let mut errors = child.stderr.take().unwrap().take(1 << 16);
    thread::spawn(move || {
        #[expect(clippy::disallowed_methods, reason = "bounded above")]
        let read = errors.read_to_string(&mut reported);
        sender.send(read.map(|_| reported)).unwrap();
    });
    let reported = receiver.recv_timeout(TIMEOUT);
    assert_eq!(None, child.try_wait().unwrap(), "it still renders");
    drop(output);
    exit(&mut child);
    let reported = reported.expect("the error output closes").unwrap();
    assert!(reported.contains("right_format"), "{reported:?}");
}

/// A prompt that refreshes lasts as long as the shell shows it, and no longer,
/// even while nothing is written that would find the shell gone.
#[test]
fn a_refreshing_stream_ends_once_nothing_reads_it() {
    let directory = TempDir::new().unwrap();
    let configuration = r#"
add_newline = false
format = "${custom.count}"
command_timeout = 10_000
[async.bus]
fallback = 60_000
[custom.count]
command = "echo >> runs; [ $(wc -l < runs) -lt 3 ] && echo early || echo late"
shell = ["/bin/sh"]
when = true
format = "$output"
refresh = 20
"#;
    let mut child = spawn(&mut stream(directory.path(), configuration));
    let mut output = BufReader::new(child.stdout.take().unwrap());
    assert_eq!(["early", ""], prompts(&mut output).each_ref());
    assert_eq!(["late", ""], prompts(&mut output).each_ref());
    assert_eq!(None, child.try_wait().unwrap(), "it still refreshes");

    drop(output);
    assert!(exit(&mut child).success());
}

/// A module that showed nothing in a session's last prompt does not hold up the
/// first paint of the next, as one never measured would for the fallback.
#[test]
fn a_session_remembers_what_its_modules_did() {
    let directory = TempDir::new().unwrap();
    let configuration = r#"
add_newline = false
format = "first${custom.slow}"
[async.bus]
fallback = 60_000
[custom.slow]
command = "[ -e second ] || exit 0; until [ -e painted ]; do sleep 0.01; done; echo slow"
shell = ["/bin/sh"]
when = true
ignore_timeout = true
format = "$output"
"#;
    let start = || {
        let mut command = stream(directory.path(), configuration);
        let mut child = spawn(command.env("STARSHIP_SESSION_KEY", "session"));
        let output = BufReader::new(child.stdout.take().unwrap());
        (child, output)
    };
    let (mut child, mut output) = start();
    assert_eq!(["first", ""], prompts(&mut output).each_ref());
    assert!(exit(&mut child).success());

    fs::write(directory.path().join("second"), "").unwrap();
    let started = Instant::now();
    let (mut child, mut output) = start();
    assert_eq!(["first", ""], prompts(&mut output).each_ref());
    assert!(started.elapsed() < TIMEOUT, "it waited for the fallback");
    fs::write(directory.path().join("painted"), "").unwrap();
    assert_eq!(["firstslow", ""], prompts(&mut output).each_ref());
    assert!(exit(&mut child).success());
}

/// Slow modules get threads of their own, but not past a limit set on purpose.
#[test]
fn a_thread_limit_holds_for_modules_known_to_be_slow() {
    let directory = TempDir::new().unwrap();
    let module = |name| {
        format!(
            r#"
[custom.{name}]
command = "mkdir busy && sleep 0.1 && rmdir busy && echo alone || echo overlapped"
shell = ["/bin/sh"]
when = true
format = "$output "
"#
        )
    };
    let configuration = format!(
        "add_newline = false\nformat = '$custom'\ncommand_timeout = 10_000\n[async]\nenabled = false\n{}{}",
        module("a"),
        module("b")
    );
    // The first prompt of the session measures them, and the second knows.
    for _ in 0..2 {
        let mut child = spawn(
            stream(directory.path(), &configuration)
                .env("STARSHIP_SESSION_KEY", "session")
                .env("STARSHIP_NUM_THREADS", "1"),
        );
        let mut output = BufReader::new(child.stdout.take().unwrap());
        assert_eq!(["alone alone ", ""], prompts(&mut output).each_ref());
        assert!(exit(&mut child).success());
    }
}
