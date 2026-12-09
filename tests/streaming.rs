//! Streamed prompts, driven through real shells in a pseudo-terminal: a
//! correct frame does not by itself make a correct redraw, which is up to the
//! shell's line editor.
#![cfg(unix)]

use std::collections::HashMap;
use std::ffi::{CStr, CString, OsStr, OsString};
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use alacritty_terminal::event::{Event, EventListener, OnResize, WindowSize};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::tty::{self, EventedReadWrite, Options, Shell as Program};
use alacritty_terminal::vte::ansi::Processor;
use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use tempfile::TempDir;
use unicode_width::UnicodeWidthStr;

/// Reads a test fixture or log without allowing it to grow without limit.
fn read_file(path: impl AsRef<Path>) -> std::io::Result<String> {
    let mut text = String::new();
    const LIMIT: u64 = 1024 * 1024;
    #[allow(clippy::disallowed_methods)]
    fs::File::open(path)?
        .take(LIMIT + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > LIMIT {
        return Err(std::io::Error::new(
            ErrorKind::InvalidData,
            "file too large",
        ));
    }
    Ok(text)
}

/// Generous, because these tests share a busy machine with the rest of the
/// suite, and a starved shell is slow without being wrong.
const TIMEOUT: Duration = Duration::from_secs(45);
/// How long a shell has to draw nothing to count as waiting for input.
const QUIET: Duration = Duration::from_millis(250);
const COLUMNS: usize = 160;
const LINES: usize = 24;

/// One shell at a time: several at once can starve each other into timing out.
static ONE_SHELL_AT_A_TIME: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy)]
enum Shell {
    Zsh,
    Fish,
    Nushell,
    /// bash with readline, which draws each prompt once.
    Bash,
    BashWithBle,
    Xonsh,
    Pwsh,
}

impl Shell {
    const fn name(self) -> &'static str {
        match self {
            Self::Zsh => "zsh",
            Self::Fish => "fish",
            Self::Nushell => "nu",
            Self::Bash | Self::BashWithBle => "bash",
            Self::Xonsh => "xonsh",
            Self::Pwsh => "pwsh",
        }
    }

    /// The shell's program: the one `STARSHIP_TEST_<NAME>` names, such as
    /// `STARSHIP_TEST_ZSH`, or else the one on `PATH`.
    fn program(self) -> PathBuf {
        std::env::var_os(format!("STARSHIP_TEST_{}", self.name().to_uppercase()))
            .map_or_else(|| PathBuf::from(self.name()), PathBuf::from)
    }

    /// A command line that prints `RESULT:typed`, to type while a prompt is
    /// being refined.
    const fn input(self) -> &'static str {
        match self {
            Self::Zsh | Self::Fish | Self::Bash | Self::BashWithBle => {
                "printf 'RESULT:%s\\n' typed"
            }
            Self::Nushell | Self::Xonsh => "print ('RESULT:' + 'typed')",
            Self::Pwsh => "Write-Output ('RESULT:' + 'typed')",
        }
    }

    /// A command line that waits until the prompt it was typed at is long
    /// finished, then prints `RESULT:typed`. PowerShell sleeps in steps,
    /// since it runs events between them.
    const fn sleep_then_input(self) -> &'static str {
        match self {
            Self::Zsh | Self::Fish | Self::Bash | Self::BashWithBle => {
                "sleep 3; printf 'RESULT:%s\\n' typed"
            }
            Self::Nushell => "sleep 3sec; print ('RESULT:' + 'typed')",
            Self::Xonsh => "import time; time.sleep(3); print('RESULT:' + 'typed')",
            Self::Pwsh => {
                "1..15 | ForEach-Object { Start-Sleep -Milliseconds 200 }; Write-Output ('RESULT:' + 'typed')"
            }
        }
    }

    /// How many columns the shell leaves right of a right prompt, if it draws
    /// one.
    const fn right_prompt_indent(self) -> Option<usize> {
        match self {
            Self::Zsh => Some(1),
            Self::Fish | Self::Nushell | Self::BashWithBle | Self::Xonsh => Some(0),
            Self::Bash | Self::Pwsh => None,
        }
    }

    /// Whether the shell renders its prompt again for a new width.
    const fn renders_for_a_new_width(self) -> bool {
        matches!(self, Self::Zsh | Self::Fish)
    }

    /// Whether the shell redraws its prompt in place for a new width: ble.sh
    /// leaves the tail of a filled line on the row below it.
    const fn redraws_in_place_for_a_new_width(self) -> bool {
        !matches!(self, Self::BashWithBle)
    }

    /// The command that turns on the shell's vi key bindings, if it has them.
    const fn vi_key_bindings(self) -> Option<&'static str> {
        match self {
            Self::Zsh => Some("bindkey -v"),
            Self::Fish => Some("fish_vi_key_bindings"),
            Self::Nushell | Self::Bash | Self::BashWithBle | Self::Xonsh | Self::Pwsh => None,
        }
    }

    /// The shell's arguments, and the command that then loads starship, if
    /// they do not.
    fn arguments(self, fixture: &Fixture) -> (Vec<String>, Option<&'static str>) {
        let source = Some("source \"$STARSHIP_INIT\"\n");
        match self {
            Self::Zsh => (vec!["-f".into(), "-i".into()], source),
            Self::Fish => (vec!["--no-config".into(), "--interactive".into()], source),
            Self::Nushell => {
                let environment = fixture.directory.path().join("env.nu");
                fs::write(&environment, "$env.config.show_banner = false\n")
                    .expect("a nushell environment");
                let arguments = [
                    "--env-config".as_ref(),
                    environment.as_os_str(),
                    "--config".as_ref(),
                    fixture.init.as_os_str(),
                ];
                (
                    arguments
                        .iter()
                        .map(|argument| argument.to_string_lossy().into_owned())
                        .collect(),
                    None,
                )
            }
            Self::Bash | Self::BashWithBle => {
                let ble = match self {
                    Self::BashWithBle => {
                        let ble = std::env::var_os("STARSHIP_TEST_BLE")
                            .expect("STARSHIP_TEST_BLE names ble.sh");
                        format!("source '{}'\n", Path::new(&ble).display())
                    }
                    _ => String::new(),
                };
                let rcfile = fixture.directory.path().join("bashrc");
                fs::write(&rcfile, format!("{ble}source \"$STARSHIP_INIT\"\n"))
                    .expect("a bash rcfile");
                (
                    vec![
                        "--noprofile".into(),
                        "--rcfile".into(),
                        rcfile.display().to_string(),
                        "-i".into(),
                    ],
                    None,
                )
            }
            Self::Xonsh => (
                vec![
                    "--rc".into(),
                    fixture.init.display().to_string(),
                    "--interactive".into(),
                ],
                None,
            ),
            Self::Pwsh => (
                vec![
                    "-NoLogo".into(),
                    "-NoProfile".into(),
                    "-NoExit".into(),
                    "-Command".into(),
                    "Invoke-Expression (Get-Content -Raw -LiteralPath $env:STARSHIP_INIT)".into(),
                ],
                None,
            ),
        }
    }

    /// The arguments that make starship print the shell's whole init script.
    const fn init_arguments(self) -> &'static [&'static str] {
        match self {
            Self::Zsh => &["init", "zsh", "--print-full-init"],
            Self::Fish => &["init", "fish", "--print-full-init"],
            Self::Nushell => &["init", "nu"],
            Self::Bash | Self::BashWithBle => &["init", "bash", "--print-full-init"],
            Self::Xonsh => &["init", "xonsh", "--print-full-init"],
            Self::Pwsh => &["init", "powershell", "--print-full-init"],
        }
    }

    /// `PATH`, with starship and this shell first, where init scripts look.
    fn search_path(self) -> OsString {
        let program = self.program();
        let first = [starship().parent(), program.parent()];
        let inherited = std::env::var_os("PATH").unwrap_or_default();
        std::env::join_paths(
            first
                .into_iter()
                .flatten()
                .filter(|directory| !directory.as_os_str().is_empty())
                .map(Path::to_path_buf)
                .chain(std::env::split_paths(&inherited)),
        )
        .expect("no directory on PATH holds a separator")
    }
}

/// A scratch directory holding a configuration and the shell's init script.
struct Fixture {
    directory: TempDir,
    init: PathBuf,
}

impl Fixture {
    fn new(shell: Shell, configuration: &str) -> Self {
        let directory = tempfile::tempdir().expect("a scratch directory");
        fs::write(directory.path().join("starship.toml"), configuration).expect("a configuration");
        let output = command(starship())
            .args(shell.init_arguments())
            .env("PATH", shell.search_path())
            .output()
            .expect("starship prints its init script");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let init = directory.path().join("starship-init");
        fs::write(&init, output.stdout).expect("an init script");
        Self { directory, init }
    }

    fn environment(&self, shell: Shell) -> HashMap<String, String> {
        let directory = self.directory.path();
        HashMap::from([
            ("HOME".into(), directory.display().to_string()),
            // Wide and non-ASCII text is measured as the terminal draws it
            // only under a UTF-8 locale.
            ("LANG".into(), utf8_locale().into()),
            ("LC_ALL".into(), utf8_locale().into()),
            ("PATH".into(), shell.search_path().display().to_string()),
            (
                "STARSHIP_CONFIG".into(),
                directory.join("starship.toml").display().to_string(),
            ),
            ("STARSHIP_INIT".into(), self.init.display().to_string()),
            ("TERM".into(), "xterm-256color".into()),
            ("XDG_CONFIG_HOME".into(), directory.display().to_string()),
            ("XDG_DATA_HOME".into(), directory.display().to_string()),
            // xonsh greets a user without a configuration of their own.
            ("XONSH_SUPPRESS_WELCOME".into(), "1".into()),
        ])
    }
}

/// A UTF-8 locale the C library loads, so wide text is measured as drawn:
/// `C.UTF-8`, else `en_US.UTF-8`, else the one these tests run in.
fn utf8_locale() -> &'static str {
    static LOCALE: OnceLock<String> = OnceLock::new();
    LOCALE.get_or_init(|| {
        let inherited = ["LC_ALL", "LC_CTYPE", "LANG"]
            .into_iter()
            .find_map(|variable| {
                std::env::var(variable)
                    .ok()
                    .filter(|value| !value.is_empty())
            });
        ["C.UTF-8", "C.utf8", "en_US.UTF-8", "en_US.utf8"]
            .map(String::from)
            .into_iter()
            .chain(inherited)
            .find(|locale| codeset(locale).as_deref() == Some("UTF-8"))
            .unwrap_or_else(|| {
                panic!("the C library loads no UTF-8 locale for the shells to run in")
            })
    })
}

/// The character set of `locale`, if the C library loads it.
fn codeset(locale: &str) -> Option<String> {
    let name = CString::new(locale).ok()?;
    // SAFETY: `name` is a C string, and a null base asks for a new locale.
    let loaded =
        unsafe { libc::newlocale(libc::LC_CTYPE_MASK, name.as_ptr(), std::ptr::null_mut()) };
    if loaded.is_null() {
        return None;
    }
    // SAFETY: `loaded` is a locale this thread uses only while it reads the
    // locale's character set, which is copied before the thread goes back to
    // the locale it used before and frees `loaded`.
    let codeset = unsafe {
        let previous = libc::uselocale(loaded);
        let codeset = CStr::from_ptr(libc::nl_langinfo(libc::CODESET))
            .to_string_lossy()
            .into_owned();
        libc::uselocale(previous);
        libc::freelocale(loaded);
        codeset
    };
    Some(codeset)
}

fn starship() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_starship"))
}

/// A command running `program`, looked up on `PATH` unless it is a path, so
/// that nothing in the working directory runs in its place.
fn command(program: impl AsRef<OsStr>) -> Command {
    let found = which::which(program.as_ref())
        .unwrap_or_else(|error| panic!("{:?} is not found: {error}", program.as_ref()));
    #[expect(clippy::disallowed_methods, reason = "the program was looked up")]
    Command::new(found)
}

/// `stty tostop`, as some users set it.
fn stop_background_writers(pty: &tty::Pty) {
    let terminal = pty.file().as_raw_fd();
    // SAFETY: `terminal` is open, and `attributes` is read before it is set.
    unsafe {
        let mut attributes = std::mem::zeroed::<libc::termios>();
        assert_eq!(0, libc::tcgetattr(terminal, &raw mut attributes));
        attributes.c_lflag |= libc::TOSTOP;
        assert_eq!(
            0,
            libc::tcsetattr(terminal, libc::TCSANOW, &raw const attributes)
        );
    }
}

#[derive(Clone)]
struct Listener(mpsc::Sender<Event>);

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        let _ = self.0.send(event);
    }
}

/// A terminal `LINES` high and as many columns wide as it holds.
struct Size(usize);

impl Size {
    fn window(&self) -> WindowSize {
        WindowSize {
            num_lines: LINES as u16,
            num_cols: self.0 as u16,
            cell_width: 8,
            cell_height: 16,
        }
    }
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        LINES
    }

    fn screen_lines(&self) -> usize {
        LINES
    }

    fn columns(&self) -> usize {
        self.0
    }
}

/// A shell running in a pseudo-terminal, and the screen it has drawn.
struct Session {
    shell: Shell,
    pty: tty::Pty,
    parser: Processor,
    terminal: Term<Listener>,
    events: mpsc::Receiver<Event>,
    exited: bool,
    closed: bool,
    _fixture: Fixture,
    _turn: MutexGuard<'static, ()>,
}

impl Session {
    fn start(shell: Shell, configuration: &str) -> Self {
        let turn = ONE_SHELL_AT_A_TIME
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let fixture = Fixture::new(shell, configuration);
        let (arguments, load) = shell.arguments(&fixture);
        let pty = tty::new(
            &Options {
                shell: Some(Program::new(
                    shell.program().display().to_string(),
                    arguments,
                )),
                working_directory: Some(fixture.directory.path().into()),
                drain_on_exit: false,
                env: fixture.environment(shell),
            },
            Size(COLUMNS).window(),
            0,
        )
        .unwrap_or_else(|error| panic!("unable to start {}: {error}", shell.name()));
        stop_background_writers(&pty);
        let (sender, events) = mpsc::channel();
        let mut session = Self {
            shell,
            pty,
            parser: Processor::new(),
            terminal: Term::new(Config::default(), &Size(COLUMNS), Listener(sender)),
            events,
            exited: false,
            closed: false,
            _fixture: fixture,
            _turn: turn,
        };
        if let Some(load) = load {
            session.settle();
            session.send(load);
        }
        session
    }

    fn send(&mut self, input: &str) {
        let writer = self.pty.writer();
        writer
            .write_all(input.as_bytes())
            .and_then(|()| writer.flush())
            .unwrap_or_else(|error| panic!("unable to type into {}: {error}", self.shell.name()));
    }

    /// Presses Enter, which a terminal sends as a carriage return.
    fn enter(&mut self) {
        self.send("\r");
    }

    /// Waits for the shell to draw something and then go quiet, so that what
    /// is typed next reaches a line editor that is ready for it.
    fn settle(&mut self) {
        let deadline = Instant::now() + TIMEOUT;
        let mut previous = self.screen();
        while Instant::now() < deadline && !self.exited {
            self.pump(QUIET);
            let current = self.screen();
            if current == previous && !current.trim().is_empty() {
                return;
            }
            previous = current;
        }
    }

    /// Reads what the shell draws for `timeout`, answering its queries.
    fn pump(&mut self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        let mut bytes = [0; 4096];
        while Instant::now() < deadline && !self.exited {
            match self.pty.reader().read(&mut bytes) {
                Ok(0) => self.exited = true,
                Ok(read) => self.parser.advance(&mut self.terminal, &bytes[..read]),
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(10));
                }
                // Linux reports an exited shell as an error rather than as the
                // end of the stream.
                Err(error) if error.raw_os_error() == Some(nix::errno::Errno::EIO as i32) => {
                    self.exited = true;
                }
                Err(error) => panic!("unable to read from {}: {error}", self.shell.name()),
            }
            // A line editor that asks where the cursor is waits for the answer,
            // whether or not anything else has been read in the meantime.
            while let Ok(Event::PtyWrite(reply)) = self.events.try_recv() {
                let _ = self.pty.writer().write_all(reply.as_bytes());
            }
        }
    }

    /// The visible screen, which is what assertions are about.
    fn screen(&self) -> String {
        self.rows(0)
    }

    /// Everything drawn, scrollback included, to explain a failure.
    fn transcript(&self) -> String {
        self.rows(self.terminal.grid().topmost_line().0)
    }

    fn rows(&self, first: i32) -> String {
        self.lines(first).join("\n")
    }

    /// Each row from `first` on, as drawn: a wide character once.
    fn lines(&self, first: i32) -> Vec<String> {
        let grid = self.terminal.grid();
        (first..=grid.bottommost_line().0)
            .map(|row| {
                let text: String = grid[Line(row)]
                    .into_iter()
                    .filter(|cell| {
                        !cell
                            .flags
                            .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
                    })
                    .map(|cell| cell.c)
                    .collect();
                text.trim_end().to_owned()
            })
            .collect()
    }

    /// Makes the terminal `columns` wide, as a window resized is.
    fn resize(&mut self, columns: usize) {
        self.terminal.resize(Size(columns));
        self.pty.on_resize(Size(columns).window());
    }

    fn wait_for(&mut self, text: &str) -> String {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let screen = self.screen();
            if screen.contains(text) {
                return screen;
            }
            assert!(
                !self.exited && Instant::now() < deadline,
                "{} never drew {text:?}; it drew:\n{}",
                self.shell.name(),
                self.transcript(),
            );
            self.pump(Duration::from_millis(25));
        }
    }

    /// Reads what the shell draws until `drawn` holds of the session.
    fn wait_until(&mut self, what: &str, drawn: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + TIMEOUT;
        while !drawn(self) {
            assert!(
                !self.exited && Instant::now() < deadline,
                "{} never drew {what}; it drew:\n{}",
                self.shell.name(),
                self.transcript(),
            );
            self.pump(Duration::from_millis(25));
        }
    }

    /// The rows above the last prompt of [`LAYOUT`], scrollback included, and
    /// those from its filled line down to the last row drawn.
    fn last_prompt(&self) -> Option<(Vec<String>, Vec<String>)> {
        let mut rows = self.lines(self.terminal.grid().topmost_line().0);
        while rows.last().is_some_and(String::is_empty) {
            rows.pop();
        }
        let start = rows
            .iter()
            .rposition(|row| filled(right_prompt(row).0).is_some())?;
        let prompt = rows.split_off(start);
        Some((rows, prompt))
    }

    /// What is wrong, if anything, with the last prompt of [`LAYOUT`],
    /// rendered `width` columns wide: it is to be drawn once, below the rows
    /// `above` as they were, with `typed` after its last cell and the cursor
    /// after that. A shell that counts the prompt otherwise than the terminal
    /// draws it redraws it from the wrong row, over a line above or below a
    /// stale copy, and lays out what follows it from the wrong column.
    fn misdrawn(&self, above: &[String], width: usize, typed: &str) -> Option<String> {
        let columns = self.terminal.columns();
        let Some((drawn, prompt)) = self.last_prompt() else {
            return Some("no prompt".into());
        };
        if drawn != above {
            return Some(format!(
                "the rows above it changed from:\n{}",
                above.join("\n")
            ));
        }
        // A right prompt is drawn on one row at most, ending where the shell
        // ends one.
        let right: Vec<_> = prompt.iter().filter(|row| right_prompt(row).1).collect();
        if right.len() > 1 {
            return Some("its right prompt is drawn twice".into());
        }
        if let Some(row) = right.first() {
            let indent = columns - row.width();
            if self.shell.right_prompt_indent() != Some(indent) {
                return Some(format!(
                    "its right prompt ends {indent} columns from the edge"
                ));
            }
        }
        let rows: Vec<_> = prompt.iter().map(|row| right_prompt(row).0).collect();
        let [first, second, wrapped @ .., _] = rows.as_slice() else {
            return Some(format!("it is {} rows high", rows.len()));
        };
        if filled(first) != Some(width) {
            return Some(format!("its first line is not filled to {width} columns"));
        }
        if *second != "TOP BEL ST SLOW" {
            return Some("its second line is not whole".into());
        }
        // What is typed follows the prompt's last cell, row after row up to a
        // right prompt or the terminal's edge, and the cursor follows it.
        let line = format!("> {typed}");
        if rows[2..].concat() != line.trim_end() {
            return Some(format!("what follows its second line is not {line:?}"));
        }
        let grid = self.terminal.grid();
        let cursor = (
            (grid.cursor.point.line.0 - grid.topmost_line().0) as usize,
            grid.cursor.point.column.0,
        );
        let after = (
            above.len() + rows.len() - 1,
            line[wrapped.concat().len()..].width(),
        );
        (cursor != after).then(|| format!("the cursor is at {cursor:?}, not {after:?}"))
    }

    /// Asserts that [`Session::misdrawn`] finds nothing wrong once the shell
    /// is done drawing, `after` what: a stream started again, for a keymap
    /// or a width, streams its late module in again.
    fn assert_drawn(&mut self, above: &[String], width: usize, typed: &str, after: &str) {
        let deadline = Instant::now() + TIMEOUT;
        while let Some(wrong) = self.misdrawn(above, width, typed) {
            assert!(
                !self.exited && Instant::now() < deadline,
                "{} misdrew the prompt after {after}: {wrong}; it drew:\n{}",
                self.shell.name(),
                self.transcript()
            );
            self.pump(Duration::from_millis(25));
        }
    }

    fn close(mut self) {
        // Typed ahead of the line editor, text meets the terminal's own line
        // discipline, which turns Enter into a line feed.
        self.settle();
        self.send("exit");
        // Typed text and an Enter that arrive together read as a paste to some
        // line editors, which then insert a newline rather than run the line.
        self.wait_for("exit");
        self.enter();
        let deadline = Instant::now() + TIMEOUT;
        while !self.exited {
            assert!(
                Instant::now() < deadline,
                "{} did not exit; it drew:\n{}",
                self.shell.name(),
                self.transcript(),
            );
            self.pump(Duration::from_millis(25));
        }
        self.closed = true;
    }
}

impl Drop for Session {
    /// Ends a shell that a failed test left running. Dropping the pty waits
    /// for the shell to exit, and not every shell exits when it hangs up; nor
    /// does a shell finish exiting while what it wrote waits to be read.
    fn drop(&mut self) {
        if !self.closed {
            let shell = Pid::from_raw(self.pty.child().id().cast_signed());
            let _ = signal::kill(shell, Signal::SIGKILL);
            let deadline = Instant::now() + TIMEOUT;
            while !self.exited && Instant::now() < deadline {
                self.pump(Duration::from_millis(25));
            }
        }
    }
}

/// A prompt with a module that renders at once and one that takes two
/// seconds.
const FAST_AND_SLOW: &str = r#"
format = "${custom.fast}${custom.slow}$line_break$character"
add_newline = true

[custom.fast]
command = "printf FAST"
when = true
shell = ["/bin/sh"]

[custom.slow]
command = "sleep 2; printf SLOW"
when = true
shell = ["/bin/sh"]
ignore_timeout = true

[character]
success_symbol = ">"
"#;

fn streams(shell: Shell) {
    let mut session = Session::start(shell, FAST_AND_SLOW);
    let first = session.wait_for("FAST");
    assert!(!first.contains("SLOW"), "the first paint waited:\n{first}");

    session.send(shell.input());
    let refined = session.wait_for("SLOW");
    assert!(
        refined.contains(shell.input()),
        "typing was lost:\n{refined}"
    );

    session.enter();
    session.wait_for("RESULT:typed");
    session.close();
}

fn redraws_once_finished(shell: Shell) {
    let mut session = Session::start(shell, FAST_AND_SLOW);
    let first = session.wait_for(">");
    assert!(!first.contains("SLOW"), "the first paint waited:\n{first}");
    session.wait_for("FAST SLOW");

    session.send(shell.input());
    session.wait_for(shell.input());
    session.enter();
    session.wait_for("RESULT:typed");
    session.close();
}

fn an_accepted_line_is_left_alone(shell: Shell) {
    let mut session = Session::start(shell, FAST_AND_SLOW);
    let first = session.wait_for(">");
    assert!(!first.contains("SLOW"), "the first paint waited:\n{first}");
    session.send(shell.sleep_then_input());
    session.wait_for(shell.sleep_then_input());
    session.enter();
    session.wait_for("RESULT:typed");
    let screen = session.wait_for("SLOW");
    assert_eq!(
        screen.matches("SLOW").count(),
        1,
        "the prompt of the accepted line was refined:\n{screen}"
    );
    session.close();
}

/// Text that a shell would expand, were it not escaped for that shell.
const LITERAL: &str = r"$(echo EXPANDED) `echo EXPANDED` %n \w {user} 100% \$HOME \$(echo EXPANDED) \`echo EXPANDED` \\$HOME \\";

fn text_is_shown_as_it_is(shell: Shell) {
    let configuration = r#"
format = "${custom.literal}END"
add_newline = false

[custom.literal]
command = '''printf '%s' 'LITERAL' '''
when = true
shell = ["/bin/sh"]
"#;
    let mut session = Session::start(shell, &configuration.replace("LITERAL", LITERAL));
    let screen = session.wait_for("END");
    assert!(
        screen.contains(LITERAL),
        "{} did not show {LITERAL:?}:\n{screen}",
        shell.name()
    );
    session.close();
}

fn the_right_prompt_is_kept_current(shell: Shell) {
    let mut session = Session::start(
        shell,
        r#"
format = "MARK$character"
right_format = "${custom.right}"
add_newline = false

[custom.right]
command = "if test -f right-text; then cat right-text; else printf RIGHT_BEFORE; fi"
when = true
shell = ["/bin/sh"]
format = "$output"
refresh = 100
"#,
    );
    session.wait_for("RIGHT_BEFORE");
    fs::write(
        session._fixture.directory.path().join("right-text"),
        "RIGHT_AFTER",
    )
    .unwrap();
    let screen = session.wait_for("RIGHT_AFTER");
    assert!(
        screen.contains("MARK"),
        "the main prompt was lost:\n{screen}"
    );
    assert!(
        !screen.contains("RIGHT_BEFORE"),
        "stale right prompt:\n{screen}"
    );
    session.close();
}

fn vi_mode_redraws_the_indicator(shell: Shell) {
    let mut session = Session::start(
        shell,
        r#"
format = "MARK$character"
add_newline = false

[character]
success_symbol = "INSERT"
vimcmd_symbol = "NORMAL"
"#,
    );
    session.wait_for("INSERT");
    session.send("bindkey -v");
    session.enter();
    session.wait_for("INSERT");
    session.send("\x1b");
    session.wait_for("NORMAL");
    // Back to insert mode, so that `exit` is typed rather than run as commands.
    session.send("i");
    session.wait_for("INSERT");
    session.close();
}

/// A stream started while the line is edited, as for the vi command keymap,
/// reports into the log alone: here the keymap's malformed symbol, which
/// nothing reported before, must not land in the line.
fn a_stream_started_while_editing_reports_into_the_log_alone(shell: Shell) {
    let mut session = Session::start(
        shell,
        r#"
format = "MARK$character"
add_newline = false

[character]
success_symbol = "INSERT"
vimcmd_symbol = "[NORMAL"
"#,
    );
    session.wait_for("MARKINSERT");
    let bindings = shell
        .vi_key_bindings()
        .expect("a shell with vi key bindings");
    session.send(bindings);
    session.wait_for(bindings);
    session.enter();
    session.settle();
    session.send("\x1b");
    let logs = session._fixture.directory.path().join(".cache/starship");
    let deadline = Instant::now() + TIMEOUT;
    while !logged(&logs, "Error in module `character`") {
        assert!(
            Instant::now() < deadline,
            "the vi command keymap was never drawn"
        );
        session.pump(Duration::from_millis(25));
    }
    session.pump(QUIET);
    let screen = session.screen();
    assert!(
        !screen.contains("Error in module"),
        "a report landed in the line:\n{screen}"
    );
    // Back to insert mode, so that `exit` is typed rather than run as commands.
    session.send("i");
    session.close();
}

/// A stream ends as the command typed at its prompt starts, rather than
/// render and refresh while the command runs, and ends the commands its
/// modules still run with it.
fn a_command_runs_without_its_stream(shell: Shell) {
    let mut session = Session::start(
        shell,
        r#"
format = "${custom.stream}${custom.slow}$character"
add_newline = false

[custom.stream]
command = 'echo $PPID > "$HOME/stream"; printf LIVE'
when = true
shell = ["/bin/sh"]
format = "$output"
refresh = 100

[custom.slow]
command = 'echo $$ > "$HOME/command"; exec sleep 30'
when = true
shell = ["/bin/sh"]
ignore_timeout = true

[character]
success_symbol = ">"
"#,
    );
    session.wait_for("LIVE>");
    // The modules' commands record the process that runs them, the stream,
    // and the one that never finishes.
    let directory = session._fixture.directory.path().to_path_buf();
    let stream = rendering(&directory.join("stream"));
    let command = rendering(&directory.join("command"));
    session.send(shell.sleep_then_input());
    session.wait_for(shell.sleep_then_input());
    session.enter();
    // Both end as the command starts, so long before it prints, three
    // seconds after, however long the shell takes to start it.
    let deadline = Instant::now() + TIMEOUT;
    while signal::kill(stream, None).is_ok() || signal::kill(command, None).is_ok() {
        let screen = session.screen();
        assert!(
            !screen.contains("RESULT:typed"),
            "the stream, or a module's command, outlived the start of the command:\n{screen}"
        );
        assert!(Instant::now() < deadline, "the command never ran");
        session.pump(Duration::from_millis(25));
    }
    // Ended by the next prompt, they would end in the same moment it prints,
    // which may still wait to be read.
    session.pump(QUIET);
    let screen = session.screen();
    assert!(
        !screen.contains("RESULT:typed"),
        "the stream, or a module's command, ended only once the command did:\n{screen}"
    );
    session.wait_for("RESULT:typed");
    session.close();
}

/// What a stream reports before its first paint shows above the prompt, and
/// what it reports later goes to the log alone.
fn warnings_are_shown_only_before_the_first_paint(shell: Shell) {
    let mut session = Session::start(
        shell,
        r#"
format = "${custom.late}MARK$character"
add_newline = false
command_timeout = 500

[character]
success_symbol = ">"
unknown_option = true

[custom.late]
command = "sleep 2"
when = true
shell = ["/bin/sh"]
"#,
    );
    let screen = session.wait_for("MARK>");
    assert!(
        screen.contains("unknown_option"),
        "the configuration's warning is missing:\n{screen}"
    );
    let logs = session._fixture.directory.path().join(".cache/starship");
    let deadline = Instant::now() + TIMEOUT;
    while !logged(&logs, "timed out") {
        assert!(Instant::now() < deadline, "the module never timed out");
        session.pump(Duration::from_millis(25));
    }
    session.pump(QUIET);
    let screen = session.screen();
    assert!(
        !screen.contains("timed out"),
        "a warning landed after the first paint:\n{screen}"
    );
    session.close();
}

/// A prompt a shell redraws in place only if it counts each cell as drawn: a
/// filled line between wide text, styles, links ended by BEL and ST, a late
/// module, and a right prompt refreshing every second.
const LAYOUT: &str = r#"
format = """
[界](bold red)$fill[é](dimmed white)
[TOP](dimmed white) ${custom.links}${custom.slow}
$character"""
right_format = "$time"
add_newline = false

[fill]
symbol = "-"
style = "dimmed white"

[custom.links]
command = '''LINKS'''
when = true
shell = ["/bin/sh"]
format = "$output"
ignore_timeout = true

[custom.slow]
command = "sleep 1; printf SLOW"
when = true
shell = ["/bin/sh"]
format = " $output"
ignore_timeout = true

[time]
disabled = false
format = "[RIGHT $time]($style)"
time_format = "%S"
style = "dimmed white"

[character]
success_symbol = "[>](bold green)"
vimcmd_symbol = "[<](bold green)"
"#;

/// Two links, one ended by BEL and the other by ST.
const LINKS: &str = r"printf '\033]8;;https://starship.rs\007BEL\033]8;;\007 \033]8;;https://starship.rs\033\\ST\033]8;;\033\\'";

/// How wide a row is, if it is the filled line of [`LAYOUT`].
fn filled(row: &str) -> Option<usize> {
    let fill = row.strip_prefix('界')?.strip_suffix('é')?;
    (!fill.is_empty() && fill.chars().all(|c| c == '-')).then(|| row.width())
}

/// A row of [`LAYOUT`] without the right prompt it ends with, and whether it
/// ends with one.
fn right_prompt(row: &str) -> (&str, bool) {
    match row.rfind("RIGHT ") {
        Some(start) => (row[..start].trim_end(), true),
        None => (row, false),
    }
}

/// Whatever redraws a prompt redraws it in place, as [`Session::misdrawn`]
/// checks: an update the stream sends, refreshes, a keymap switch, typing
/// that wraps and is erased again, a resize and a cleared screen.
fn redraws_keep_the_layout(shell: Shell) {
    let mut session = Session::start(shell, &LAYOUT.replace("LINKS", LINKS));
    session.wait_for("SLOW");
    if let Some(bindings) = shell.vi_key_bindings() {
        session.send(bindings);
        session.wait_for(bindings);
        session.enter();
        session.settle();
    }
    // A line printed ahead of the prompt, as its first paint leaves it.
    session.send(shell.input());
    session.wait_for(shell.input());
    session.enter();
    session.wait_until("a prompt below what was printed", |session| {
        session
            .last_prompt()
            .is_some_and(|(above, _)| above.last().is_some_and(|row| row == "RESULT:typed"))
    });
    let (above, _) = session.last_prompt().unwrap();
    session.assert_drawn(&above, COLUMNS, "", "the stream's update");
    if shell.vi_key_bindings().is_some() {
        session.send("\x1b");
        session.wait_until("the command keymap", |session| {
            session
                .last_prompt()
                .is_some_and(|(_, prompt)| prompt.last().is_some_and(|row| row.starts_with('<')))
        });
        session.send("a");
        session.assert_drawn(&above, COLUMNS, "", "a keymap switch");
    }
    // A word that no line editor annotates or completes.
    let typed = "x0123456789";
    session.send(typed);
    session.assert_drawn(&above, COLUMNS, typed, "typing");
    // The right prompt refreshes every second.
    session.pump(Duration::from_secs(3));
    session.assert_drawn(&above, COLUMNS, typed, "refreshes");
    // Typed past the terminal's edge, and erased back across it.
    let wraps = format!("{typed}{}WRAPPED", "a".repeat(COLUMNS - typed.len()));
    session.send(&wraps[typed.len()..]);
    session.assert_drawn(&above, COLUMNS, &wraps, "typing that wraps");
    let erased = &wraps[..COLUMNS - 10];
    session.send(&"\x7f".repeat(wraps.len() - erased.len()));
    session.assert_drawn(&above, COLUMNS, erased, "erasing across where it wraps");
    session.send(&"\x7f".repeat(erased.len() - typed.len()));
    session.assert_drawn(&above, COLUMNS, typed, "erasing");
    let mut width = COLUMNS;
    if shell.redraws_in_place_for_a_new_width() {
        session.resize(COLUMNS + 20);
        // Time for the shell to take the new width in.
        session.pump(Duration::from_secs(1));
        if shell.renders_for_a_new_width() {
            width = COLUMNS + 20;
        }
        session.assert_drawn(&above, width, typed, "a resize");
    }
    // A cleared screen shows the prompt from its top row, and what was above
    // it in the scrollback alone, if at all.
    session.send("\x0c");
    session.wait_until("a cleared screen", |session| {
        session
            .last_prompt()
            .is_some_and(|(above, _)| above.len() == session.terminal.grid().history_size())
    });
    let (above, _) = session.last_prompt().unwrap();
    session.assert_drawn(&above, width, typed, "clearing the screen");
    session.pump(Duration::from_millis(1500));
    session.assert_drawn(&above, width, typed, "refreshes of a cleared screen");
    session.send(&"\x7f".repeat(typed.len()));
    session.close();
}

/// Whether a session's log in `directory` holds `text`.
fn logged(directory: &Path, text: &str) -> bool {
    fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| read_file(entry.path()).is_ok_and(|log| log.contains(text)))
}

/// Each behavior, as a test in each shell that has it, named for both.
macro_rules! in_shells {
    ($($shell:ident, $requirement:literal: $($test:ident => $behavior:ident),+;)+) => {
        $($(
            #[test]
            #[ignore = $requirement]
            fn $test() {
                $behavior(Shell::$shell);
            }
        )+)+
    };
}

in_shells! {
    Zsh, "requires zsh":
        zsh_streams => streams,
        zsh_redraws_keep_the_layout => redraws_keep_the_layout,
        zsh_leaves_an_accepted_line_alone => an_accepted_line_is_left_alone,
        zsh_shows_text_as_it_is => text_is_shown_as_it_is,
        zsh_keeps_the_right_prompt_current => the_right_prompt_is_kept_current,
        zsh_redraws_the_vi_mode_indicator => vi_mode_redraws_the_indicator,
        zsh_runs_a_command_without_its_stream => a_command_runs_without_its_stream,
        zsh_shows_warnings_only_before_the_first_paint => warnings_are_shown_only_before_the_first_paint,
        zsh_reports_into_the_log_alone_while_editing => a_stream_started_while_editing_reports_into_the_log_alone;
    Fish, "requires fish":
        fish_streams => streams,
        fish_redraws_keep_the_layout => redraws_keep_the_layout,
        fish_leaves_an_accepted_line_alone => an_accepted_line_is_left_alone,
        fish_shows_text_as_it_is => text_is_shown_as_it_is,
        fish_keeps_the_right_prompt_current => the_right_prompt_is_kept_current,
        fish_runs_a_command_without_its_stream => a_command_runs_without_its_stream,
        fish_shows_warnings_only_before_the_first_paint => warnings_are_shown_only_before_the_first_paint,
        fish_reports_into_the_log_alone_while_editing => a_stream_started_while_editing_reports_into_the_log_alone;
    Nushell, "requires nu 0.115 or later":
        nushell_streams => streams,
        nushell_redraws_keep_the_layout => redraws_keep_the_layout,
        nushell_leaves_an_accepted_line_alone => an_accepted_line_is_left_alone,
        nushell_shows_text_as_it_is => text_is_shown_as_it_is,
        nushell_keeps_the_right_prompt_current => the_right_prompt_is_kept_current,
        nushell_runs_a_command_without_its_stream => a_command_runs_without_its_stream,
        nushell_shows_warnings_only_before_the_first_paint => warnings_are_shown_only_before_the_first_paint;
    Bash, "requires bash":
        bash_shows_text_as_it_is => text_is_shown_as_it_is,
        bash_redraws_keep_the_layout => redraws_keep_the_layout;
    BashWithBle, "requires bash 4.2 or later, and STARSHIP_TEST_BLE naming ble.sh":
        bash_with_ble_streams => streams,
        bash_with_ble_redraws_keep_the_layout => redraws_keep_the_layout,
        bash_with_ble_leaves_an_accepted_line_alone => an_accepted_line_is_left_alone,
        bash_with_ble_shows_text_as_it_is => text_is_shown_as_it_is,
        bash_with_ble_keeps_the_right_prompt_current => the_right_prompt_is_kept_current,
        bash_with_ble_runs_a_command_without_its_stream => a_command_runs_without_its_stream,
        bash_with_ble_shows_warnings_only_before_the_first_paint => warnings_are_shown_only_before_the_first_paint;
    Xonsh, "requires xonsh":
        xonsh_streams => streams,
        xonsh_redraws_keep_the_layout => redraws_keep_the_layout,
        xonsh_leaves_an_accepted_line_alone => an_accepted_line_is_left_alone,
        xonsh_shows_text_as_it_is => text_is_shown_as_it_is,
        xonsh_keeps_the_right_prompt_current => the_right_prompt_is_kept_current,
        xonsh_runs_a_command_without_its_stream => a_command_runs_without_its_stream,
        xonsh_shows_warnings_only_before_the_first_paint => warnings_are_shown_only_before_the_first_paint;
    Pwsh, "requires pwsh":
        pwsh_redraws_once_finished => redraws_once_finished,
        pwsh_leaves_an_accepted_line_alone => an_accepted_line_is_left_alone,
        pwsh_shows_text_as_it_is => text_is_shown_as_it_is,
        pwsh_runs_a_command_without_its_stream => a_command_runs_without_its_stream,
        pwsh_shows_warnings_only_before_the_first_paint => warnings_are_shown_only_before_the_first_paint;
}

/// PowerShell redraws its prompt once complete only while nothing has been
/// typed: PSReadLine misplaces a prompt redrawn beneath typed text, which
/// command output then overwrites.
#[test]
#[ignore = "requires pwsh"]
fn pwsh_leaves_a_line_being_typed_alone() {
    let mut session = Session::start(
        Shell::Pwsh,
        r#"
format = "${custom.fast}${custom.slow}$line_break$character"
add_newline = true

[custom.fast]
command = "printf FAST"
when = true
shell = ["/bin/sh"]

[custom.slow]
command = "sleep 2; touch finished; printf SLOW"
when = true
shell = ["/bin/sh"]
ignore_timeout = true

[character]
success_symbol = ">"
"#,
    );
    session.wait_for(">");
    let input = Shell::Pwsh.input();
    let (first, rest) = input.split_at(input.len() / 2);
    session.send(first);
    session.wait_for(first);
    let finished = session._fixture.directory.path().join("finished");
    let deadline = Instant::now() + TIMEOUT;
    while !finished.exists() {
        assert!(
            Instant::now() < deadline,
            "the slow module never finished; pwsh drew:\n{}",
            session.transcript()
        );
        session.pump(Duration::from_millis(25));
    }
    // Time for the stream to send the complete prompt, which PSReadLine takes
    // up as it reads the next key.
    session.pump(Duration::from_secs(1));
    for character in rest.chars() {
        session.send(character.encode_utf8(&mut [0; 4]));
        session.pump(Duration::from_millis(50));
    }
    let typed = session.wait_for(input);
    assert!(
        !typed.contains("SLOW"),
        "redrawn beneath typed text:\n{typed}"
    );

    session.enter();
    let screen = session.wait_for("RESULT:typed");
    assert_eq!(1, screen.matches("RESULT:typed").count(), "{screen}");
    assert!(
        screen.contains("FAST"),
        "output overwrote the prompt:\n{screen}"
    );
    session.close();
}

#[test]
#[ignore = "requires zsh"]
fn zsh_draws_what_later_precmd_hooks_leave() {
    let mut session = Session::start(
        Shell::Zsh,
        r#"
format = "${env_var.STREAM_TEST}>"
add_newline = false

[env_var.STREAM_TEST]
default = "old"
format = "$env_value"
"#,
    );
    session.wait_for("old>");
    session.send("late() { export STREAM_TEST=updated }; add-zsh-hook precmd late");
    session.wait_for("add-zsh-hook precmd late");
    session.enter();
    session.wait_for("updated>");
    session.close();
}

#[test]
#[ignore = "requires fish"]
fn fish_stops_its_stream_which_removes_its_directory() {
    let fixture = Fixture::new(
        Shell::Fish,
        r#"
format = "MARK${custom.slow}"
add_newline = false
[custom.slow]
command = 'touch rendering; sleep 30'
when = true
shell = ["/bin/sh"]
ignore_timeout = true
"#,
    );
    let output = command(Shell::Fish.program())
        .args([
            "--no-config",
            "--command",
            r#"
source "$STARSHIP_INIT"
__starship_prompt 1 --status=0 >/dev/null
set -l directory $__starship_stream_directory
test -d "$directory"; or exit 1
for attempt in (seq 50)
    test -f rendering; and break
    sleep 0.1
end
test -f rendering; or exit 2
__starship_stream_stop
for attempt in (seq 20)
    test -d "$directory"; or break
    sleep 0.1
end
test -d "$directory"; and exit 3
printf 'STOPPED\n'
"#,
        ])
        .envs(fixture.environment(Shell::Fish))
        .current_dir(fixture.directory.path())
        .output()
        .expect("fish starts and stops a stream");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(b"STOPPED\n", output.stdout.as_slice());
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
#[ignore = "requires fish"]
fn fish_retries_failed_streams_and_caches_complete_prompt_pairs() {
    let fixture = Fixture::new(Shell::Fish, "format = \"MARK\"\nadd_newline = false\n");
    // Replace only the native command, keeping the generated integration intact.
    let source = read_file(&fixture.init).unwrap();
    fs::write(
        &fixture.init,
        source.replace(starship().to_str().unwrap(), "__starship_test_command"),
    )
    .unwrap();
    let output = command(Shell::Fish.program())
        .arg("--no-config")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fish-stream.fish"))
        .envs(fixture.environment(Shell::Fish))
        .current_dir(fixture.directory.path())
        .output()
        .expect("fish exercises stream startup and caching");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        b"PASS: stream fallback and prompt pair caching\n",
        output.stdout.as_slice()
    );
    assert!(output.stderr.is_empty(), "{output:?}");
}

/// A module whose command never finishes, writing the command's process ID to
/// `$STARSHIP_RENDERING` once it runs.
fn never_finishing(asynchronous: bool) -> String {
    format!(
        r#"
format = "${{custom.slow}}"
add_newline = false
[async]
enabled = {asynchronous}
[custom.slow]
command = 'echo $$ > "$STARSHIP_RENDERING"; exec sleep 30'
shell = ["/bin/sh"]
when = true
ignore_timeout = true
format = "$output"
"#
    )
}

/// The process the module of [`never_finishing`] runs, once it runs.
fn rendering(path: &Path) -> Pid {
    let started = Instant::now();
    loop {
        if let Some(process) = read_file(path)
            .ok()
            .and_then(|process| process.trim().parse().ok())
        {
            return Pid::from_raw(process);
        }
        assert!(
            started.elapsed() < TIMEOUT,
            "the module never started rendering"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

/// Whether `process` ends within two seconds.
fn ends(process: Pid) -> bool {
    let deadline = Instant::now() + Duration::from_secs(2);
    while signal::kill(process, None).is_ok() {
        if Instant::now() > deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(10));
    }
    true
}

/// A stream rendering a module that never finishes ends the moment the shell
/// stops reading it, whether or not it has drawn the first paint, and ends
/// the command the module runs with it.
#[expect(clippy::disallowed_methods, reason = "Starship's spawner is its own")]
fn a_stream_ends_once_its_shell_stops_reading(asynchronous: bool) {
    let fixture = Fixture::new(Shell::Bash, &never_finishing(asynchronous));
    let rendering = fixture.directory.path().join("rendering");
    let mut stream = command(starship())
        .args(["prompt", "--stream"])
        .envs(fixture.environment(Shell::Bash))
        .env("STARSHIP_RENDERING", &rendering)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut prompts = stream.stdout.take().unwrap();
    if asynchronous {
        let mut first = [0; 2];
        prompts.read_exact(&mut first).unwrap();
        assert_eq!(
            b"\0\0", &first,
            "the first paint, before the module renders"
        );
    }
    let command = self::rendering(&rendering);

    drop(prompts);
    let closed = Instant::now();
    let status = loop {
        if let Some(status) = stream.try_wait().unwrap() {
            break status;
        }
        if closed.elapsed() > Duration::from_secs(2) {
            let _ = stream.kill();
            let _ = stream.wait();
            panic!("the stream kept rendering for a shell that stopped reading");
        }
        thread::sleep(Duration::from_millis(10));
    };
    assert!(status.success(), "{status}");
    assert!(ends(command), "the module's command outlived the stream");
}

/// Fish can stop waiting for the first prompts before it knows where they
/// will be, and so before it could ask the stream to stop: the stream stops,
/// removing its directory and ending the command its module runs.
#[test]
#[expect(clippy::disallowed_methods, reason = "Starship's spawner is its own")]
fn a_stream_for_fish_ends_once_fish_stops_waiting_for_the_first_prompts() {
    let fixture = Fixture::new(Shell::Bash, &never_finishing(false));
    let rendering = fixture.directory.path().join("rendering");
    let temporary = fixture.directory.path().join("temporary");
    fs::create_dir(&temporary).unwrap();
    let mut fish = command("sleep").arg("30").spawn().unwrap();
    let mut stream = command(starship())
        .args(["prompt", "--stream", &format!("--signal-pid={}", fish.id())])
        .envs(fixture.environment(Shell::Bash))
        .env("STARSHIP_RENDERING", &rendering)
        .env("TMPDIR", &temporary)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let waiting = stream.stdout.take().unwrap();
    let command = self::rendering(&rendering);
    assert_eq!(1, fs::read_dir(&temporary).unwrap().count(), "a directory");

    drop(waiting);
    let stopped = ends(command);
    let _ = stream.wait();
    let _ = fish.kill();
    let _ = fish.wait();
    assert!(stopped, "the module's command outlived the stream");
    assert_eq!(
        0,
        fs::read_dir(&temporary).unwrap().count(),
        "the directory remains"
    );
}

/// The shells run under a locale the C library loads as UTF-8, and a locale
/// it does not have is not taken for one.
#[test]
fn shells_run_under_a_utf8_locale_the_host_has() {
    assert_eq!(Some("UTF-8"), codeset(utf8_locale()).as_deref());
    assert_eq!(None, codeset("xx_NOWHERE.UTF-8"));
}

#[test]
fn a_stream_ends_once_its_shell_stops_reading_the_first_paint() {
    a_stream_ends_once_its_shell_stops_reading(true);
}

#[test]
fn a_stream_without_async_ends_once_its_shell_stops_waiting_for_it() {
    a_stream_ends_once_its_shell_stops_reading(false);
}

#[test]
#[ignore = "requires pwsh"]
fn pwsh_reads_prompts_split_anywhere_and_cancels_its_reader() {
    let output = command(Shell::Pwsh.program())
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-File"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/powershell-stream.ps1"))
        .arg("-Starship")
        .arg(starship())
        .output()
        .expect("PowerShell exercises the production stream pump");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("PASS: split UTF-8"));
}
