//! Prompts as real shells draw them.
//!
//! A shell counts the columns of its prompt to edit the line after it, so a
//! correct prompt can still be drawn wrong. Each test runs a shell in a
//! pseudo-terminal, and compares every cell of its screen with those of a
//! terminal given the same prompt directly.
#![cfg(unix)]

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use std::{env, fmt, fs, sync::mpsc, thread};

use alacritty_terminal::event::{Event, EventListener, OnResize, WindowSize};
use alacritty_terminal::index::{Line, Point};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Config, Term, test::TermSize};
use alacritty_terminal::tty::{self, EventedReadWrite};
use alacritty_terminal::vte::ansi::{Color, NamedColor, Processor};
use tempfile::TempDir;

/// Generous: a starved shell is slow without being wrong.
const TIMEOUT: Duration = Duration::from_secs(30);
/// How long a shell draws nothing before it counts as done.
const QUIET: Duration = Duration::from_millis(250);
/// How long a screen stays up before it counts as seen.
const SEEN: Duration = Duration::from_millis(20);
const COLUMNS: usize = 80;
const LINES: usize = 24;

/// What is easily miscounted, or drawn in another style: a filled line between
/// wide and combining characters, styles of each kind, and `TEXT`.
const CONFIGURATION: &str = r##"
format = """
[界](bold red)$fill[e\u0301](italic #ff8800)
${custom.text}
[ 256 ](underline fg:220 bg:blue)$status$character"""
right_format = "[right 界](dimmed strikethrough)"
command_timeout = 30_000

[fill]
symbol = "-"
style = "inverted"

[custom.text]
command = "cat text"
shell = ["/bin/sh"]
when = true
format = "$output"

[status]
disabled = false
format = "[$status]($style) "

[character]
vimcmd_symbol = "[N](bold yellow)"
"##;

/// Text a shell would expand if it were not escaped, and links ended by BEL
/// and by ST.
const TEXT: &str = concat!(
    r"$(echo A) `echo B` %n %% \w \\ {user} $HOME \$HOME ",
    "\x1b]8;;https://a.example\x07BEL\x1b]8;;\x07 ",
    "\x1b]8;;https://b.example\x1b\\ST\x1b]8;;\x1b\\",
);

#[derive(Clone, Copy)]
enum Shell {
    Bash,
    Fish,
    Zsh,
}

impl Shell {
    const fn name(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Fish => "fish",
            Self::Zsh => "zsh",
        }
    }

    /// The shell `STARSHIP_TEST_BASH` and the like name, or the one on `PATH`.
    fn program(self) -> PathBuf {
        let name = self.name();
        let program = env::var_os(format!("STARSHIP_TEST_{}", name.to_uppercase()));
        which::which(program.unwrap_or_else(|| name.into()))
            .unwrap_or_else(|error| panic!("{name}: {error}"))
    }

    /// Arguments that load the startup file at `path`, and what it holds
    /// besides starship's init script.
    fn startup(self, path: &str) -> (Vec<&str>, &'static str) {
        match self {
            Self::Bash => (vec!["--noprofile", "--rcfile", path, "-i"], ""),
            Self::Zsh => (vec!["-d", "-i"], "bindkey -v\n"),
            // Typed text is to look as it does in any other shell.
            Self::Fish => (
                vec!["--no-config", "-i", "-C", "source ~/.zshrc"],
                "set -g fish_greeting
                set -g fish_autosuggestion_enabled 0
                for part in normal command error param option quote valid_path
                    set -g fish_color_$part normal
                end
                fish_vi_key_bindings\n",
            ),
        }
    }

    /// How many columns are left of the edge after a right prompt, in a shell
    /// that draws one.
    const fn right_prompt_indent(self) -> Option<usize> {
        match self {
            Self::Bash => None,
            Self::Fish => Some(0),
            Self::Zsh => Some(1),
        }
    }
}

/// Everything about a cell that shows.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    text: String,
    colors: [Color; 2],
    underline: Option<Color>,
    flags: Flags,
    link: Option<String>,
}

impl From<&Cell> for Look {
    fn from(cell: &Cell) -> Self {
        let mut look = Self {
            text: cell.zerowidth().into_iter().flatten().collect(),
            colors: [cell.fg, cell.bg],
            underline: cell.underline_color(),
            flags: cell.flags - Flags::WRAPLINE,
            link: cell.hyperlink().map(|link| link.uri().to_owned()),
        };
        look.text.insert(0, cell.c);
        let lined = Flags::INVERSE | Flags::ALL_UNDERLINES | Flags::STRIKEOUT;
        if look.text == " " && !look.flags.intersects(lined) {
            // Nothing of a blank is drawn in the foreground.
            look.colors[0] = Color::Named(NamedColor::Foreground);
            look.flags -= Flags::DIM_BOLD | Flags::ITALIC;
        }
        look
    }
}

#[derive(Clone)]
struct Events(mpsc::Sender<Event>);

impl EventListener for Events {
    fn send_event(&self, event: Event) {
        let _ = self.0.send(event);
    }
}

/// A terminal, and what it was asked to answer.
struct Terminal {
    term: Term<Events>,
    parser: Processor,
    events: mpsc::Receiver<Event>,
}

impl Terminal {
    fn new(columns: usize) -> Self {
        let (sender, events) = mpsc::channel();
        let size = TermSize::new(columns, LINES);
        Self {
            term: Term::new(Config::default(), &size, Events(sender)),
            parser: Processor::new(),
            events,
        }
    }

    fn feed(&mut self, bytes: &[u8]) {
        self.parser.advance(&mut self.term, bytes);
    }

    fn picture(&self) -> Picture {
        let grid = self.term.grid();
        let row = |line| grid[Line(line as i32)].into_iter().map(Look::from);
        Picture {
            rows: (0..LINES).map(|line| row(line).collect()).collect(),
            cursor: grid.cursor.point,
        }
    }
}

/// All a terminal shows at once.
#[derive(PartialEq)]
struct Picture {
    rows: Vec<Vec<Look>>,
    cursor: Point,
}

impl Picture {
    /// The first thing that is not as in `expected`.
    fn difference(&self, expected: &Self) -> Option<String> {
        for (line, (row, expected)) in self.rows.iter().zip(&expected.rows).enumerate() {
            for (column, (drawn, expected)) in row.iter().zip(expected).enumerate() {
                if drawn != expected {
                    return Some(format!(
                        "line {line}, column {column}\n   drew: {drawn:?}\nexpected: {expected:?}"
                    ));
                }
            }
        }
        (self != expected).then(|| {
            format!(
                "the cursor is at {:?}, not {:?}",
                self.cursor, expected.cursor
            )
        })
    }
}

impl fmt::Display for Picture {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let drawn = |row: &Vec<Look>| row.iter().any(|look| look.text != " ");
        let height = self.rows.iter().rposition(drawn).map_or(0, |last| last + 1);
        for (line, row) in self.rows[..height].iter().enumerate() {
            let row: String = row.iter().map(|look| look.text.as_str()).collect();
            writeln!(f, "{line:2}|{}", row.trim_end())?;
        }
        Ok(())
    }
}

/// A shell in a pseudo-terminal, and what its prompt is to show.
struct Session {
    shell: Shell,
    home: TempDir,
    pty: tty::Pty,
    terminal: Terminal,
    columns: usize,
    /// What the screen shows above the prompt.
    above: Vec<u8>,
    /// What was seen since the shell was last asked for something.
    seen: Vec<Picture>,
    /// What the shell is to tell starship, in fish's words.
    arguments: Vec<&'static str>,
}

impl Session {
    fn start(shell: Shell) -> Self {
        let home = tempfile::tempdir().unwrap();
        let file = |name| home.path().join(name);
        fs::write(file("starship.toml"), CONFIGURATION).unwrap();
        fs::write(file("text"), TEXT).unwrap();
        // zsh finds its startup file by this name, and the rest are told it.
        let startup = file(".zshrc").display().to_string();
        let (arguments, script) = shell.startup(&startup);
        let mut script = Vec::from(script);
        script.extend(starship(
            home.path(),
            &["init", shell.name(), "--print-full-init"],
        ));
        fs::write(&startup, script).unwrap();

        // `env -i` keeps the shell from what these tests run under.
        let environment = environment(home.path());
        let arguments = std::iter::once("-i".to_owned())
            .chain(environment.map(|(name, value)| format!("{name}={}", value.display())))
            .chain([shell.program().display().to_string()])
            .chain(arguments.into_iter().map(String::from))
            .collect();
        let options = tty::Options {
            shell: Some(tty::Shell::new("/usr/bin/env".into(), arguments)),
            working_directory: Some(home.path().into()),
            ..Default::default()
        };
        Self {
            shell,
            pty: tty::new(&options, window(COLUMNS), 0).unwrap(),
            home,
            terminal: Terminal::new(COLUMNS),
            columns: COLUMNS,
            above: Vec::new(),
            seen: Vec::new(),
            arguments: vec!["--status=0"],
        }
    }

    /// Reads what the shell draws until it is quiet, answering its queries.
    fn read(&mut self) {
        let mut bytes = [0; 4096];
        let mut last = Instant::now();
        let mut drew = false;
        while last.elapsed() < QUIET {
            match self.pty.reader().read(&mut bytes) {
                // Linux reports a shell that exited as an error.
                Ok(0) => panic!("{} exited:\n{}", self.shell.name(), self.terminal.picture()),
                Ok(read) => {
                    self.terminal.feed(&bytes[..read]);
                    last = Instant::now();
                    drew = true;
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    if drew && last.elapsed() >= SEEN {
                        self.seen.push(self.terminal.picture());
                        drew = false;
                    }
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("{}: {error}", self.shell.name()),
            }
            while let Ok(event) = self.terminal.events.try_recv() {
                if let Event::PtyWrite(reply) = event {
                    self.send(&reply);
                }
            }
        }
    }

    fn send(&mut self, input: &str) {
        self.pty.writer().write_all(input.as_bytes()).unwrap();
    }

    /// The prompt with `typed` after it, as a terminal draws it by itself.
    fn prompt(&self, typed: &str) -> Vec<u8> {
        let columns = match self.shell {
            Shell::Zsh => self.columns,
            // These render no new prompt for a new width.
            Shell::Bash | Shell::Fish => COLUMNS,
        };
        let width = format!("--terminal-width={columns}");
        let print = |side: &[&str]| {
            let arguments = [&["prompt", &width], side, &self.arguments].concat();
            let printed = String::from_utf8(starship(self.home.path(), &arguments)).unwrap();
            printed.replace('\n', "\r\n")
        };
        let width = |text: &str| {
            let mut terminal = Terminal::new(self.columns);
            terminal.feed(text.as_bytes());
            terminal.term.grid().cursor.point.column.0
        };
        let mut prompt = print(&[]);
        if let Some(indent) = self.shell.right_prompt_indent() {
            let right = print(&["--right"]);
            let start = self.columns - indent - width(&right);
            // A shell hides the right prompt from a line that reaches it.
            if width(&prompt) + typed.len() < start {
                let _ = write!(prompt, "\x1b7\x1b[{}G{right}\x1b8", start + 1);
            }
        }
        (prompt + typed).into_bytes()
    }

    /// Asserts that the screen comes to show the prompt with `typed` after it,
    /// and nothing else but what is above it.
    #[track_caller]
    fn shows(&mut self, typed: &str, when: &str) {
        let mut expected = Terminal::new(self.columns);
        expected.feed(&self.above);
        expected.feed(&self.prompt(typed));
        let expected = expected.picture();
        let started = Instant::now();
        self.seen.clear();
        loop {
            self.read();
            let drawn = self.terminal.picture();
            let Some(difference) = drawn.difference(&expected) else {
                return;
            };
            assert!(
                started.elapsed() < TIMEOUT,
                "{} misdrew {when}: {difference}\n\ndrew:\n{drawn}\nexpected:\n{expected}",
                self.shell.name(),
            );
        }
    }

    /// Asserts that the screen comes to show what [`Session::shows`] would, and
    /// that nothing but the screens before and after is seen on the way.
    #[track_caller]
    fn turns_into(&mut self, typed: &str, when: &str) {
        let before = self.terminal.picture();
        self.shows(typed, when);
        let after = self.terminal.picture();
        for seen in &self.seen {
            assert!(
                *seen == before || *seen == after,
                "{} flashed at {when}:\n{seen}\nbetween:\n{before}\nand:\n{after}",
                self.shell.name(),
            );
        }
    }
}

impl Drop for Session {
    /// Dropping the pseudo-terminal waits for the shell to exit, which not every
    /// shell does when its terminal hangs up, and which macOS lets none do
    /// before all it wrote is read.
    fn drop(&mut self) {
        let shell = nix::unistd::Pid::from_raw(self.pty.child().id().cast_signed());
        let _ = nix::sys::signal::kill(shell, nix::sys::signal::SIGKILL);
        let killed = Instant::now();
        while killed.elapsed() < TIMEOUT {
            match self.pty.reader().read(&mut [0; 4096]) {
                Ok(1..) => {}
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Ok(0) | Err(_) => break,
            }
        }
    }
}

fn window(columns: usize) -> WindowSize {
    WindowSize {
        num_lines: LINES as u16,
        num_cols: columns as u16,
        cell_width: 8,
        cell_height: 16,
    }
}

fn environment(home: &Path) -> impl Iterator<Item = (&'static str, OsString)> {
    let starship = Path::new(env!("CARGO_BIN_EXE_starship")).parent().unwrap();
    let path = env::var_os("PATH").unwrap_or_default();
    let path = env::join_paths([starship.into()].into_iter().chain(env::split_paths(&path)));
    // Shells measure text as terminals do only under a UTF-8 locale.
    let locale = if cfg!(target_os = "macos") {
        "en_US.UTF-8"
    } else {
        "C.UTF-8"
    };
    [
        // Apple's bash otherwise recommends zsh.
        ("BASH_SILENCE_DEPRECATION_WARNING", "1".into()),
        ("HOME", home.into()),
        ("LC_ALL", locale.into()),
        ("PATH", path.unwrap()),
        ("STARSHIP_CACHE", home.join("cache").into()),
        ("STARSHIP_CONFIG", home.join("starship.toml").into()),
        ("TERM", "xterm-256color".into()),
    ]
    .into_iter()
}

/// What starship prints for fish, which takes a prompt as a terminal does.
#[expect(clippy::disallowed_methods, reason = "the program is a full path")]
fn starship(home: &Path, arguments: &[&str]) -> Vec<u8> {
    let output = Command::new(env!("CARGO_BIN_EXE_starship"))
        .args(arguments)
        .env_clear()
        .envs(environment(home))
        .env("STARSHIP_SHELL", "fish")
        .current_dir(home)
        .output()
        .unwrap();
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    output.stdout
}

/// The prompt keeps its place and its looks whatever makes the shell draw it.
fn redraws_in_place(shell: Shell) {
    let mut session = Session::start(shell);
    session.shows("", "the first prompt");

    let command = "sh -c 'echo out; exit 3'";
    session.send(command);
    session.shows(command, "a command being typed");
    session.above = session.prompt(command);
    session.above.extend(b"\r\nout\r\n");
    session.arguments = vec!["--status=3"];
    session.send("\r");
    session.shows("", "the prompt after a command that failed");

    let typed = "x0123456789";
    let wrapped = typed.repeat(COLUMNS / 4);
    session.send(&wrapped);
    session.shows(&wrapped, "typing that wraps");
    session.send(&"\x7f".repeat(wrapped.len() - typed.len()));
    session.shows(typed, "erasing what wrapped");

    session.above.clear();
    session.send("\x0c");
    session.shows(typed, "a cleared screen");

    session.columns += 20;
    let size = TermSize::new(session.columns, LINES);
    session.terminal.term.resize(size);
    session.pty.on_resize(window(session.columns));
    // fish takes a new width in at the next key.
    session.read();
    session.send("y");
    session.shows(&format!("{typed}y"), "typing in a wider terminal");
}

/// The prompt shows which of vi's modes the line is edited in.
fn follows_the_keymap(shell: Shell) {
    let mut session = Session::start(shell);
    session.shows("", "the first prompt");
    for (key, keymap) in [("\x1b", "--keymap=default"), ("i", "--keymap=insert")] {
        session.arguments = vec!["--status=0", keymap];
        session.send(key);
        session.turns_into("", keymap);
    }
}

#[test]
#[ignore = "requires bash"]
fn bash_redraws_in_place() {
    redraws_in_place(Shell::Bash);
}

#[test]
#[ignore = "requires fish"]
fn fish_redraws_in_place() {
    redraws_in_place(Shell::Fish);
}

#[test]
#[ignore = "requires zsh"]
fn zsh_redraws_in_place() {
    redraws_in_place(Shell::Zsh);
}

#[test]
#[ignore = "requires fish"]
fn fish_follows_the_keymap() {
    follows_the_keymap(Shell::Fish);
}

#[test]
#[ignore = "requires zsh"]
fn zsh_follows_the_keymap() {
    follows_the_keymap(Shell::Zsh);
}
