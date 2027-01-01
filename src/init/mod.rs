use crate::utils::create_command;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::{env, io};

use crate::utils::which;

/* We use a two-phase init here: the first phase gives a simple command to the
shell. This command evaluates a more complicated script using `source` and
process substitution.

Directly using `eval` on a shell script without proper quoting causes it to be
evaluated in a single line, which sucks because things like comments will
comment out the rest of the script, and you have to spam semicolons
everywhere. By using source and process substitutions, we make it possible to
comment and debug the init scripts.

In the future, this may be changed to just directly evaluating the initscript
using whatever mechanism is available in the host shell--this two-phase solution
has been developed as a compatibility measure with `eval $(starship init X)`
*/

struct StarshipPath {
    native_path: PathBuf,
}
impl StarshipPath {
    fn init() -> io::Result<Self> {
        let exe_name = option_env!("CARGO_PKG_NAME").unwrap_or("starship");

        let native_path = which(exe_name).or_else(|_| env::current_exe())?;

        Ok(Self { native_path })
    }
    fn str_path(&self) -> io::Result<&str> {
        let current_exe = self
            .native_path
            .to_str()
            .ok_or_else(|| io::Error::other("can't convert to str"))?;
        Ok(current_exe)
    }

    /// Returns POSIX quoted path to starship binary
    fn sprint(&self) -> io::Result<String> {
        self.str_path().map(|p| shell_words::quote(p).into_owned())
    }

    /// `PowerShell` specific path escaping
    fn sprint_pwsh(&self) -> io::Result<String> {
        self.str_path()
            .map(|s| s.replace('\'', "''"))
            .map(|s| format!("'{s}'"))
    }

    /// `Elvish` specific path escaping
    fn sprint_elv(&self) -> io::Result<String> {
        // Prefix with `e:` to force elvish to interpret it as an executable path
        // also avoids issues with paths starting with `E:` like `E:\path\to\starship.exe`
        self.str_path()
            .map(|s| format!("e:{s}"))
            .map(|s| shell_words::quote(&s).into_owned())
    }

    /// Command Shell specific path escaping
    fn sprint_cmdexe(&self) -> io::Result<String> {
        self.str_path().map(|s| format!("\"{s}\""))
    }
    fn sprint_posix(&self) -> io::Result<String> {
        // On non-Windows platform, return directly.
        if cfg!(not(target_os = "windows")) {
            return self.sprint();
        }
        let str_path = self.str_path()?;
        let res = create_command("cygpath").and_then(|mut cmd| cmd.arg(str_path).output());
        let output = match res {
            Ok(output) => output,
            Err(e) => {
                if e.kind() != io::ErrorKind::NotFound {
                    log::warn!("Failed to convert \"{str_path}\" to unix path:\n{e:?}");
                }
                // Failed to execute cygpath.exe means there're not inside cygwin environment,return directly.
                return self.sprint();
            }
        };
        let res = String::from_utf8(output.stdout);
        let posix_path = match res {
            Ok(ref cygpath_path) if output.status.success() => cygpath_path.trim(),
            Ok(_) => {
                log::warn!(
                    "Failed to convert \"{}\" to unix path:\n{}",
                    str_path,
                    String::from_utf8_lossy(&output.stderr),
                );
                str_path
            }
            Err(e) => {
                log::warn!("Failed to convert \"{str_path}\" to unix path:\n{e}");
                str_path
            }
        };
        Ok(shell_words::quote(posix_path).into_owned())
    }
}

/* This prints the setup stub, the short piece of code which sets up the main
init code. The stub produces the main init script, then evaluates it with
`source` and process substitution */
pub fn init_stub(shell_name: &str) -> io::Result<()> {
    log::debug!("Shell name: {shell_name}");

    let shell_basename = Path::new(shell_name)
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or(shell_name);

    let starship = StarshipPath::init()?;

    match shell_basename {
        "bash" => print!(
            /* We now use the following bootstrap:
             *      `eval -- "$(starship init bash --print-full-init)"`
             * which works in any version of Bash from 3.2 to the latest
             * version and also works in the POSIX mode.
             *
             * ----
             * Historically, the standard bash bootstrap was:
             *      `source <(starship init bash --print-full-init)`
             *
             * Unfortunately there is an issue with bash 3.2 (the MacOS
             * default) which prevents this from working. It does not support
             * `source` with process substitution.
             *
             * There are more details here: https://stackoverflow.com/a/32596626
             *
             * The workaround for MacOS is to use the `/dev/stdin` trick you
             * see below. However, there are some systems with emulated POSIX
             * environments which do not support `/dev/stdin`. For example,
             * `Git Bash` within `Git for Windows and `Termux` on Android.
             *
             * Fortunately, these apps ship with recent-ish versions of bash.
             * Git Bash is currently shipping bash 4.4 and Termux is shipping
             * bash 5.0.
             *
             * Some testing has suggested that bash 4.0 is also incompatible
             * with the standard bootstrap, whereas bash 4.1 appears to be
             * consistently compatible.
             *
             * We had been using the standard bootstrap whenever the bash
             * version is 4.1 or higher. Otherwise, we fell back to the
             * `/dev/stdin` solution.
             *
             * However, process substitutions <(...) are not supported in the
             * POSIX mode of Bash <= 5.0, so we switch to the approach with
             * `eval -- "$(...)"`.  The reason for not using `eval` seems to be
             * explained at the top of this file, i.e., the script will be
             * evaluated as if it is a single line, but that is caused by an
             * improper quoting.
             *
             * More background can be found in these pull requests:
             * https://github.com/starship/starship/pull/241
             * https://github.com/starship/starship/pull/278
             * https://github.com/starship/starship/issues/1674
             * https://github.com/starship/starship/pull/5020
             * https://github.com/starship/starship/issues/5382
             */
            r#"eval -- "$({0} init bash --print-full-init)""#,
            starship.sprint_posix()?
        ),
        "zsh" => print_script(ZSH_INIT, &starship.sprint_posix()?),
        "fish" => print!(
            // Fish does process substitution with pipes and psub instead of bash syntax
            r"source ({} init fish --print-full-init | psub)",
            starship.sprint_posix()?
        ),
        "powershell" => print!(
            r"Invoke-Expression (& {} init powershell --print-full-init | Out-String)",
            starship.sprint_pwsh()?
        ),
        "ion" => print!("eval $({} init ion --print-full-init)", starship.sprint()?),
        "elvish" => print!(
            r"eval ({} init elvish --print-full-init | slurp)",
            starship.sprint_elv()?
        ),
        "tcsh" => print!(
            r"eval `({} init tcsh --print-full-init)`",
            starship.sprint_posix()?
        ),
        "nu" => print_script(NU_INIT, &StarshipPath::init()?.sprint()?),
        "xonsh" => print!(
            r"execx($({} init xonsh --print-full-init))",
            starship.sprint_posix()?
        ),
        "cmd" => print_script(CMDEXE_INIT, &StarshipPath::init()?.sprint_cmdexe()?),
        _ => {
            eprintln!(
                "{shell_basename} is not yet supported by starship.\n\
                 For the time being, we support the following shells:\n\
                 * bash\n\
                 * elvish\n\
                 * fish\n\
                 * ion\n\
                 * powershell\n\
                 * tcsh\n\
                 * zsh\n\
                 * nu\n\
                 * xonsh\n\
                 * cmd\n\
                 \n\
                 Please open an issue in the starship repo if you would like to \
                 see support for {shell_basename}:\n\
                 https://github.com/starship/starship/issues/new\n"
            );
        }
    }
    Ok(())
}

/* This function (called when `--print-full-init` is passed to `starship init`)
prints out the main initialization script */
pub fn init_main(shell_name: &str) -> io::Result<()> {
    let starship_path = StarshipPath::init()?;

    match shell_name {
        "bash" => print_script(BASH_INIT, &starship_path.sprint_posix()?),
        "zsh" => print_script(ZSH_INIT, &starship_path.sprint_posix()?),
        "fish" => print_script(FISH_INIT, &starship_path.sprint_posix()?),
        "powershell" => print_script(PWSH_INIT, &starship_path.sprint_pwsh()?),
        "ion" => print_script(ION_INIT, &starship_path.sprint()?),
        "elvish" => print_script(ELVISH_INIT, &starship_path.sprint_elv()?),
        "tcsh" => print_script(TCSH_INIT, &starship_path.sprint_posix()?),
        "xonsh" => print_script(XONSH_INIT, &starship_path.sprint_posix()?),
        _ => {
            println!(
                "printf \"Shell name detection failed on phase two init.\\n\
                 This probably indicates a bug within starship: please open\\n\
                 an issue at https://github.com/starship/starship/issues/new\\n\""
            );
        }
    }
    Ok(())
}

fn print_script(script: &str, path: &str) {
    let script = script.replace("::STARSHIP::", path);
    print!("{script}");
}

/* GENERAL INIT SCRIPT NOTES

Each init script will be passed as-is. Global notes for init scripts are in this
comment, with additional per-script comments in the strings themselves.

JOBS: The argument to `--jobs` is quoted because MacOS's `wc` leaves whitespace
in the output. We pass it to starship and do the whitespace removal in Rust,
to avoid the cost of an additional shell fork every shell draw.

Note that the init scripts are not in their final form--they are processed by
`starship init` prior to emitting the final form. In this processing, some tokens
are replaced, e.g. `::STARSHIP::` is replaced by the full path to the
starship binary.
*/

const BASH_INIT: &str = include_str!("starship.bash");

const ZSH_INIT: &str = include_str!("starship.zsh");

const FISH_INIT: &str = include_str!("starship.fish");

const PWSH_INIT: &str = include_str!("starship.ps1");

const ION_INIT: &str = include_str!("starship.ion");

const ELVISH_INIT: &str = include_str!("starship.elv");

const TCSH_INIT: &str = include_str!("starship.tcsh");

const NU_INIT: &str = include_str!("starship.nu");

const XONSH_INIT: &str = include_str!("starship.xsh");

const CMDEXE_INIT: &str = include_str!("starship.lua");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escape_pwsh() -> io::Result<()> {
        let starship_path = StarshipPath {
            native_path: PathBuf::from(r"C:\starship.exe"),
        };
        assert_eq!(starship_path.sprint_pwsh()?, r"'C:\starship.exe'");
        Ok(())
    }

    #[test]
    fn escape_tick_pwsh() -> io::Result<()> {
        let starship_path = StarshipPath {
            native_path: PathBuf::from(r"C:\'starship.exe"),
        };
        assert_eq!(starship_path.sprint_pwsh()?, r"'C:\''starship.exe'");
        Ok(())
    }

    #[test]
    fn escape_cmdexe() -> io::Result<()> {
        let starship_path = StarshipPath {
            native_path: PathBuf::from(r"C:\starship.exe"),
        };
        assert_eq!(starship_path.sprint_cmdexe()?, r#""C:\starship.exe""#);
        Ok(())
    }

    #[test]
    fn escape_space_cmdexe() -> io::Result<()> {
        let starship_path = StarshipPath {
            native_path: PathBuf::from(r"C:\Cool Tools\starship.exe"),
        };
        assert_eq!(
            starship_path.sprint_cmdexe()?,
            r#""C:\Cool Tools\starship.exe""#
        );
        Ok(())
    }

    #[test]
    fn init_scripts_pass_redraw_count_with_cmd_duration() {
        // Ion's PROMPT function cannot persist redraw state across draws, so it
        // omits --redraw-count and falls back to the CLI default of 1.
        let scripts = [
            ("bash", BASH_INIT),
            ("zsh", ZSH_INIT),
            ("fish", FISH_INIT),
            ("powershell", PWSH_INIT),
            ("elvish", ELVISH_INIT),
            ("tcsh", TCSH_INIT),
            ("nu", NU_INIT),
            ("xonsh", XONSH_INIT),
            ("cmd", CMDEXE_INIT),
        ];

        // Each snippet is the prompt invocation, or the argument list that invocation uses.
        let prompt_invocations: &[(&str, &[&str])] = &[
            (
                "bash",
                &[
                    "--cmd-duration=\"${STARSHIP_DURATION}\"",
                    "--redraw-count=\"${STARSHIP_REDRAW_COUNT}\"",
                    "prompt \"${ARGS[@]}\"",
                ],
            ),
            (
                "zsh",
                &[
                    "--cmd-duration=\"${STARSHIP_DURATION:-}\"",
                    "--redraw-count=\"${STARSHIP_REDRAW_COUNT}\"",
                ],
            ),
            (
                "fish",
                &[
                    "--cmd-duration=$STARSHIP_DURATION --jobs=$STARSHIP_JOBS --redraw-count=$STARSHIP_REDRAW_COUNT",
                ],
            ),
            (
                "powershell",
                &[
                    "--cmd-duration=$($duration)",
                    "--redraw-count=$($redrawCount)",
                    "Invoke-Native -Executable ::STARSHIP:: -Arguments $arguments",
                ],
            ),
            (
                "elvish",
                &[
                    "--cmd-duration=$cmd-duration --status=$cmd-status-code --logical-path=$pwd --redraw-count=$starship-redraw-count",
                ],
            ),
            (
                "tcsh",
                &["--cmd-duration $STARSHIP_DURATION --redraw-count $STARSHIP_REDRAW_COUNT"],
            ),
            (
                "nu",
                &[
                    "--cmd-duration $cmd_duration",
                    "--redraw-count $redraw_count",
                ],
            ),
            (
                "xonsh",
                &["--cmd-duration=@(duration) --redraw-count=@(redraw_count)"],
            ),
            (
                "cmd",
                &[
                    "--cmd-duration=\"..math.floor(curr_duration*1000)",
                    "--redraw-count=\"..redraw_count",
                ],
            ),
        ];

        for (shell, script) in scripts {
            let required = prompt_invocations
                .iter()
                .find(|(name, _)| *name == shell)
                .map(|(_, snippets)| *snippets)
                .expect("missing prompt invocation check");
            for snippet in required {
                assert!(
                    script.contains(snippet),
                    "{shell} prompt invocation is missing {snippet}"
                );
            }
        }

        assert!(
            ION_INIT.contains("cmd-duration") && !ION_INIT.contains("redraw-count"),
            "ion init should keep passing command duration without redraw-count"
        );
    }

    #[test]
    fn tcsh_init_detects_redraws_without_history_list() {
        assert!(
            !TCSH_INIT.contains("history"),
            "tcsh init should not inspect the history list for redraws"
        );
        assert!(
            TCSH_INIT.contains("STARSHIP_LAST_CMD"),
            "tcsh init should remember the command that postcmd is about to run"
        );
        assert!(
            TCSH_INIT.contains("STARSHIP_CMD_REF") && TCSH_INIT.contains("histchars"),
            "tcsh postcmd should record the current command using the active histchars"
        );
        assert!(
            TCSH_INIT
                .contains(r#"if ( "$STARSHIP_LAST_CMD" != "" ) set STARSHIP_REDRAW_COUNT = 1"#),
            "tcsh precmd should treat a recorded command as the first draw"
        );
        assert!(
            TCSH_INIT.contains("@ STARSHIP_REDRAW_COUNT = $STARSHIP_REDRAW_COUNT + 1"),
            "tcsh precmd should increment redraw-count when no command ran"
        );
        assert!(
            TCSH_INIT.contains("if ( ! $?STARSHIP_TCSH_INIT ) set USER_PRECMD"),
            "tcsh init should keep user precmd aliases across re-sourcing"
        );
        assert!(
            TCSH_INIT.contains("if ( ! $?STARSHIP_TCSH_INIT ) set USER_POSTCMD"),
            "tcsh init should keep user postcmd aliases across re-sourcing"
        );
    }

    fn redraw_counts_from_log(log: &str, flag: &str) -> Vec<u32> {
        let mut counts = Vec::new();
        for line in log.lines() {
            if flag == "--redraw-count=" && line.contains("--right") {
                continue;
            }
            let Some((_, raw)) = line.rsplit_once(flag) else {
                continue;
            };
            match raw.trim().parse::<u32>() {
                Ok(count) => counts.push(count),
                Err(_) => continue,
            }
        }
        counts
    }

    fn redraw_counts_match(counts: &[u32], expected: &[u32]) -> bool {
        counts == expected
    }

    #[test]
    fn redraw_count_log_parsing_and_comparison() {
        let tcsh_log = "\
PROMPT_ARGS --status 0 --cmd-duration 12 --redraw-count 1
PROMPT_ARGS --status 0 --cmd-duration 12 --redraw-count 2
PROMPT_ARGS --redraw-count nope
noise
";
        let fish_log = "\
PROMPT_ARGS --cmd-duration=12 --redraw-count=1
PROMPT_ARGS --right --redraw-count=9
PROMPT_ARGS --cmd-duration=12 --redraw-count=2
";
        let tcsh_counts = redraw_counts_from_log(tcsh_log, "--redraw-count ");
        let fish_counts = redraw_counts_from_log(fish_log, "--redraw-count=");
        assert!(redraw_counts_match(&tcsh_counts, &[1, 2]));
        assert!(redraw_counts_match(&fish_counts, &[1, 2]));
        assert!(!redraw_counts_match(&fish_counts, &[1, 1]));
    }

    #[cfg(unix)]
    const TCSH_FAKE_STARSHIP: &[u8] = br#"#!/bin/sh
log="$(dirname "$0")/calls.log"
if [ "$1" = "time" ]; then
  python3 -c 'import time; print(int(time.time()*1000))'
  exit 0
fi
if [ "$1" = "session" ]; then
  echo testsess
  exit 0
fi
if [ "$1" = "prompt" ]; then
  shift
  echo "PROMPT_ARGS $*" >> "$log"
  printf 'P> '
  exit 0
fi
exit 0
"#;

    #[cfg(unix)]
    const FISH_FAKE_STARSHIP: &[u8] = br#"#!/bin/sh
log="$(dirname "$0")/calls.log"
if [ "$1" = "prompt" ]; then
  shift
  echo "PROMPT_ARGS $*" >> "$log"
  printf 'P> '
  exit 0
fi
exit 0
"#;

    #[cfg(unix)]
    struct RedrawFixture {
        _dir: tempfile::TempDir,
        starship: std::path::PathBuf,
        init: std::path::PathBuf,
        driver: std::path::PathBuf,
        log: std::path::PathBuf,
    }

    #[cfg(unix)]
    fn prepare_redraw_fixture(
        init_name: &str,
        init_template: &str,
        driver: &str,
        fake_starship: &[u8],
    ) -> io::Result<RedrawFixture> {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir()?;
        let starship = dir.path().join("starship");
        let init = dir.path().join(init_name);
        let driver_path = dir.path().join("driver.py");
        let log = dir.path().join("calls.log");

        let mut fake = std::fs::File::create(&starship)?;
        fake.write_all(fake_starship)?;
        fake.sync_all()?;
        let mut perms = fake.metadata()?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&starship, perms)?;

        let starship_path = match starship.to_str() {
            Some(path) => path,
            None => return Err(io::Error::other("starship path is not valid UTF-8")),
        };
        let mut init_file = std::fs::File::create(&init)?;
        init_file.write_all(
            init_template
                .replace("::STARSHIP::", starship_path)
                .as_bytes(),
        )?;
        init_file.sync_all()?;

        let mut driver_file = std::fs::File::create(&driver_path)?;
        driver_file.write_all(driver.as_bytes())?;
        driver_file.sync_all()?;

        Ok(RedrawFixture {
            _dir: dir,
            starship,
            init,
            driver: driver_path,
            log,
        })
    }

    #[cfg(unix)]
    fn run_redraw_driver(fixture: &RedrawFixture, label: &str) -> io::Result<()> {
        let output = create_command("python3")?
            .arg(&fixture.driver)
            .arg(&fixture.init)
            .arg(&fixture.log)
            .output()?;
        assert!(
            output.status.success(),
            "{label} redraw driver failed with {}:\nstdout:\n{}\nstderr:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn redraw_fixtures_are_prepared_without_optional_shells() -> io::Result<()> {
        let fish = prepare_redraw_fixture(
            "init.fish",
            FISH_INIT,
            FISH_REDRAW_DRIVER,
            FISH_FAKE_STARSHIP,
        )?;
        let tcsh = prepare_redraw_fixture(
            "init.tcsh",
            TCSH_INIT,
            TCSH_REDRAW_DRIVER,
            TCSH_FAKE_STARSHIP,
        )?;
        let fish_init = crate::utils::read_file(&fish.init)?;
        let tcsh_init = crate::utils::read_file(&tcsh.init)?;
        let fish_starship = fish.starship.to_string_lossy();
        let tcsh_starship = tcsh.starship.to_string_lossy();
        assert!(fish_init.contains(fish_starship.as_ref()));
        assert!(tcsh_init.contains(tcsh_starship.as_ref()));
        assert!(crate::utils::read_file(&fish.driver)?.contains("pty.fork"));
        assert!(crate::utils::read_file(&tcsh.driver)?.contains("pty.fork"));
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn redraw_driver_runner_executes_python_without_optional_shells() -> io::Result<()> {
        use std::io::Write;

        if which("python3").is_err() {
            return Ok(());
        }

        let dir = tempfile::tempdir()?;
        let driver = dir.path().join("driver.py");
        let init = dir.path().join("init");
        let log = dir.path().join("calls.log");
        let mut driver_file = std::fs::File::create(&driver)?;
        driver_file.write_all(b"print('redraw driver probe')\n")?;
        driver_file.sync_all()?;
        std::fs::File::create(&init)?.sync_all()?;
        std::fs::File::create(&log)?.sync_all()?;

        let fixture = RedrawFixture {
            _dir: dir,
            starship: init.clone(),
            init,
            driver,
            log,
        };
        run_redraw_driver(&fixture, "probe")
    }

    #[cfg(unix)]
    #[test]
    fn tcsh_redraw_count_survives_history_and_alias_customizations() -> io::Result<()> {
        let fixture = prepare_redraw_fixture(
            "init.tcsh",
            TCSH_INIT,
            TCSH_REDRAW_DRIVER,
            TCSH_FAKE_STARSHIP,
        )?;
        if which("tcsh").is_err() || which("python3").is_err() {
            return Ok(());
        }

        run_redraw_driver(&fixture, "tcsh")
    }

    #[cfg(unix)]
    const TCSH_REDRAW_DRIVER: &str = r#"
import os, pty, select, signal, sys, time

init_path, log_path = sys.argv[1], sys.argv[2]

def fail(message):
    print(message, file=sys.stderr)
    raise SystemExit(1)

def read_all(fd, timeout=0.5):
    out = b""
    end = time.time() + timeout
    while time.time() < end:
        ready, _, _ = select.select([fd], [], [], 0.1)
        if fd in ready:
            try:
                chunk = os.read(fd, 4096)
            except OSError:
                break
            if not chunk:
                break
            out += chunk
            end = time.time() + 0.25
        elif out:
            break
    return out.decode("utf-8", "replace")

def read_log():
    try:
        with open(log_path, encoding="utf-8") as handle:
            return handle.read()
    except FileNotFoundError:
        return ""

def redraw_counts():
    counts = []
    for line in read_log().splitlines():
        marker = "--redraw-count "
        if marker not in line:
            continue
        raw = line.rsplit(marker, 1)[1].strip()
        try:
            counts.append(int(raw))
        except ValueError:
            fail(f"could not parse redraw-count from log line {line!r}")
    return counts

def drain(fd, timeout=0.2):
    return read_all(fd, timeout)

def wait_for_prompt_count(fd, previous, timeout=4.0):
    drained = ""
    end = time.time() + timeout
    while time.time() < end:
        drained += drain(fd, 0.1)
        if len(redraw_counts()) > previous:
            drained += drain(fd, 0.15)
            return drained
    fail(
        "timed out waiting for a prompt redraw "
        f"(had {previous}, now {redraw_counts()})\n"
        f"prompt log:\n{read_log()}"
    )

def wait_for_quiet_log(fd, quiet=0.3, timeout=2.0):
    drained = ""
    end = time.time() + timeout
    last = read_log()
    stable_at = time.time()
    while time.time() < end:
        drained += drain(fd, 0.1)
        now = read_log()
        if now != last:
            last = now
            stable_at = time.time()
        elif time.time() - stable_at >= quiet:
            return drained
    return drained

def stop_session(pid, fd):
    try:
        os.close(fd)
    except OSError:
        pass
    try:
        os.kill(pid, signal.SIGHUP)
    except OSError:
        pass
    deadline = time.time() + 2
    while time.time() < deadline:
        try:
            waited, _ = os.waitpid(pid, os.WNOHANG)
        except ChildProcessError:
            return
        if waited == pid:
            return
        time.sleep(0.05)
    try:
        os.kill(pid, signal.SIGKILL)
    except OSError:
        pass
    try:
        os.waitpid(pid, 0)
    except ChildProcessError:
        pass

def run_session(setup, actions, source_twice=False):
    open(log_path, "w", encoding="utf-8").close()
    pid, fd = pty.fork()
    if pid == 0:
        os.environ["TERM"] = "xterm"
        os.environ["HOME"] = os.path.dirname(init_path)
        os.execvp("tcsh", ["tcsh", "-f"])

    def send(data, wait=0.55):
        os.write(fd, data if isinstance(data, bytes) else data.encode())
        time.sleep(wait)
        return read_all(fd, wait)

    read_all(fd, 0.5)
    transcript = ""
    for command in setup:
        transcript += send(command + "\n")
    before = len(redraw_counts())
    transcript += send("source " + init_path + "\n", 0.7)
    transcript += wait_for_prompt_count(fd, before)
    if source_twice:
        before = len(redraw_counts())
        transcript += send("source " + init_path + "\n", 0.7)
        transcript += wait_for_prompt_count(fd, before)
    for action in actions:
        before = len(redraw_counts())
        if isinstance(action, bytes):
            transcript += send(action)
            # Ctrl-L reprints the prompt without running precmd, so the log
            # does not grow. Wait until any in-flight draw has settled.
            transcript += wait_for_quiet_log(fd)
        else:
            transcript += send(action + "\n", 0.6)
            transcript += wait_for_prompt_count(fd, before)
    # Do not send `exit`: some tcsh builds leave the shell before drawing
    # another prompt, so the log must contain only the draws under test.
    transcript += wait_for_quiet_log(fd)
    counts = redraw_counts()
    log = read_log()
    stop_session(pid, fd)
    return transcript, counts, log

def expect_counts(label, counts, expected, log):
    if counts != expected:
        fail(
            f"{label}: expected redraw counts {expected}, got {counts}\n"
            f"prompt log:\n{log}"
        )

# source, two identical commands, empty ENTER, Ctrl-L, empty ENTER, command.
# Ctrl-L reprints the current prompt without running precmd, so it adds no draw.
transcript, counts, log = run_session([], ["echo same", "echo same", "", b"\x0c", "", "echo same"])
expect_counts("default", counts, [1, 1, 1, 2, 3, 1], log)

_, counts, log = run_session(["set histdup=all"], ["echo same", "echo same", ""])
expect_counts("histdup=all", counts, [1, 1, 1, 2], log)

_, counts, log = run_session(["set histdup=prev"], ["echo same", "echo same", ""])
expect_counts("histdup=prev", counts, [1, 1, 1, 2], log)

_, counts, log = run_session(['set history=(1000 "%R\\n")'], ["echo same", "echo same", ""])
expect_counts("custom history format", counts, [1, 1, 1, 2], log)

_, counts, log = run_session(["set histchars='^;'"], ["echo same", "echo same", ""])
expect_counts("custom histchars", counts, [1, 1, 1, 2], log)

transcript, counts, log = run_session(
    ["alias precmd 'echo USERPRE'", "alias postcmd 'echo USERPOST'"],
    ["echo hi", ""],
)
if "USERPRE" not in transcript or "USERPOST" not in transcript:
    fail("user precmd/postcmd aliases were not preserved\n" + transcript)
expect_counts("user aliases", counts, [1, 1, 2], log)

# A glob in a user hook must stay literal in the alias, as it did on main.
# The driver inherits the test cwd, so move into the temp home first.
glob_home = os.path.dirname(init_path)
open(os.path.join(glob_home, "glob-marker"), "w", encoding="utf-8").close()
transcript, counts, log = run_session(
    [
        "cd " + glob_home,
        "alias precmd 'echo USERPRE *'",
        "alias postcmd 'echo USERPOST *'",
    ],
    ["alias precmd", "alias postcmd", "echo hi", ""],
)
alias_lines = [
    line for line in transcript.splitlines()
    if "STARSHIP_LAST_CMD" in line or "STARSHIP_REDRAW_COUNT" in line
]
if not any("echo USERPRE *" in line and "glob-marker" not in line for line in alias_lines):
    fail("precmd glob was expanded while installing the alias\n" + transcript)
if not any("echo USERPOST *" in line and "glob-marker" not in line for line in alias_lines):
    fail("postcmd glob was expanded while installing the alias\n" + transcript)
if "USERPRE" not in transcript or "USERPOST" not in transcript or "glob-marker" not in transcript:
    fail("user hooks with globs did not run\n" + transcript)
if "echo USERPRE glob-marker" in transcript or "echo USERPOST glob-marker" in transcript:
    fail("user hook globs were expanded while installing aliases\n" + transcript)
expect_counts("glob hooks", counts, [1, 1, 1, 1, 2], log)

transcript, counts, log = run_session(
    ["alias precmd 'echo USERPRE'", "alias postcmd 'echo USERPOST'"],
    ["echo hi", ""],
    source_twice=True,
)
if "USERPRE" not in transcript or "USERPOST" not in transcript:
    fail("user aliases were lost after re-sourcing init\n" + transcript)
if "Variable name" in transcript or "Too many" in transcript:
    fail("re-sourcing tcsh init produced a shell error:\n" + transcript)
expect_counts("re-source", counts, [1, 1, 1, 2], log)

print("tcsh redraw checks passed")
"#;

    #[cfg(unix)]
    #[test]
    fn fish_redraw_count_tracks_commands_and_repaints() -> io::Result<()> {
        let fixture = prepare_redraw_fixture(
            "init.fish",
            FISH_INIT,
            FISH_REDRAW_DRIVER,
            FISH_FAKE_STARSHIP,
        )?;
        if which("fish").is_err() || which("python3").is_err() {
            return Ok(());
        }

        run_redraw_driver(&fixture, "fish")
    }

    #[cfg(unix)]
    const FISH_REDRAW_DRIVER: &str = r#"
import os, pty, select, sys, time

init_path, log_path = sys.argv[1], sys.argv[2]

def fail(message):
    print(message, file=sys.stderr)
    raise SystemExit(1)

def read_all(fd, timeout=0.4):
    end = time.time() + timeout
    while time.time() < end:
        ready, _, _ = select.select([fd], [], [], 0.1)
        if fd in ready:
            try:
                if not os.read(fd, 4096):
                    break
            except OSError:
                break
        else:
            break

def left_counts():
    counts = []
    try:
        lines = open(log_path, encoding="utf-8").read().splitlines()
    except FileNotFoundError:
        return counts
    for line in lines:
        if "--right" in line or "--redraw-count=" not in line:
            continue
        counts.append(int(line.rsplit("--redraw-count=", 1)[1].strip()))
    return counts

def wait_for_count(fd, previous, timeout=4.0):
    end = time.time() + timeout
    while time.time() < end:
        read_all(fd, 0.1)
        if len(left_counts()) > previous:
            read_all(fd, 0.15)
            return
    fail(f"timed out waiting for fish prompt (had {previous}, now {left_counts()})")

open(log_path, "w", encoding="utf-8").close()
pid, fd = pty.fork()
if pid == 0:
    os.environ["TERM"] = "xterm"
    os.environ["HOME"] = os.path.dirname(init_path)
    os.execvp("fish", ["fish", "--no-config", "-i"])

def send(data, wait=0.5):
    os.write(fd, data if isinstance(data, bytes) else data.encode())
    time.sleep(wait)
    read_all(fd, wait)

read_all(fd, 0.4)
before = len(left_counts())
send("source " + init_path + "\n", 0.6)
wait_for_count(fd, before)
for action in ["echo same\n", "echo same\n", "\n", b"\x0c", "\n", "echo same\n"]:
    before = len(left_counts())
    send(action, 0.5)
    wait_for_count(fd, before)

counts = left_counts()
expected = [1, 1, 1, 2, 3, 4, 1]
if counts != expected:
    fail(f"expected fish redraw counts {expected}, got {counts}")
print("fish redraw checks passed")
"#;
}
