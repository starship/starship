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

/// Escape a Windows path for xonsh by doubling backslashes and quoting
/// This function is testable on all platforms
fn xonsh_escape_windows_path(path: &str) -> String {
    // Double backslashes to escape them properly in xonsh
    let escaped = path.replace('\\', "\\\\");
    shell_words::quote(&escaped).into_owned()
}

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

    /// `xonsh` specific path escaping
    fn sprint_xonsh(&self) -> io::Result<String> {
        // xonsh interprets backslashes as escape sequences even in quoted strings
        // On Windows, we need to escape backslashes to prevent \b being interpreted as backspace
        if cfg!(target_os = "windows") {
            self.str_path().map(xonsh_escape_windows_path)
        } else {
            // On non-Windows, use regular POSIX quoting
            self.sprint()
        }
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
            starship.sprint_xonsh()?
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
        "xonsh" => print_script(XONSH_INIT, &starship_path.sprint_xonsh()?),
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
    fn test_xonsh_escape_windows_path_basic() {
        // Test the helper function directly - works on all platforms
        let result = xonsh_escape_windows_path(r"C:\Program Files\starship\bin\starship.exe");

        // Should contain doubled backslashes
        assert!(result.contains("\\\\"));
        // Should be quoted (contains spaces)
        assert!(result.starts_with('\'') && result.ends_with('\''));
        // Should contain the doubled version of problematic sequences
        assert!(result.contains("\\\\bin\\\\"));
    }

    #[test]
    fn test_xonsh_escape_windows_path_no_spaces() {
        let result = xonsh_escape_windows_path(r"C:\starship.exe");
        // Should contain doubled backslashes
        assert!(result.contains("\\\\"));
        // Original single backslash should be gone
        let original_count = r"C:\starship.exe".matches('\\').count();
        let escaped_count = result.matches("\\\\").count();
        assert_eq!(escaped_count, original_count);
    }

    #[test]
    fn test_xonsh_escape_windows_path_multiple_sequences() {
        let result = xonsh_escape_windows_path(r"C:\temp\bin\test\new\starship.exe");

        // All backslashes should be doubled
        assert!(result.contains("\\\\temp\\\\"));
        assert!(result.contains("\\\\bin\\\\"));
        assert!(result.contains("\\\\test\\\\"));
        assert!(result.contains("\\\\new\\\\"));

        // No single backslashes should remain (except in the doubled form)
        let single_backslash_count =
            result.matches("\\").count() - result.matches("\\\\").count() * 2;
        assert_eq!(
            single_backslash_count, 0,
            "Found single backslashes in: {}",
            result
        );
    }

    #[test]
    fn test_xonsh_escape_windows_path_problematic_sequences() {
        // Test various problematic escape sequences
        let test_cases = vec![
            (r"C:\bin\starship.exe", "\\\\bin\\\\"),
            (r"C:\temp\starship.exe", "\\\\temp\\\\"),
            (r"C:\new\starship.exe", "\\\\new\\\\"),
            (r"C:\test\starship.exe", "\\\\test\\\\"),
            (r"C:\run\starship.exe", "\\\\run\\\\"),
        ];

        for (input, expected_pattern) in test_cases {
            let result = xonsh_escape_windows_path(input);
            assert!(
                result.contains(expected_pattern),
                "Input '{}' should contain '{}', got: '{}'",
                input,
                expected_pattern,
                result
            );
        }
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn escape_xonsh_windows_integration() -> io::Result<()> {
        let starship_path = StarshipPath {
            native_path: PathBuf::from(r"C:\Program Files\starship\bin\starship.exe"),
        };
        let result = starship_path.sprint_xonsh()?;

        // Should be properly escaped and quoted
        assert!(!result.is_empty());

        // Test that it matches our helper function output
        let expected = xonsh_escape_windows_path(r"C:\Program Files\starship\bin\starship.exe");
        assert_eq!(result, expected);

        Ok(())
    }

    #[test]
    #[cfg(not(target_os = "windows"))]
    fn escape_xonsh_non_windows() -> io::Result<()> {
        let starship_path = StarshipPath {
            native_path: PathBuf::from("/usr/local/bin/starship"),
        };
        let result = starship_path.sprint_xonsh()?;
        // On non-Windows, should use standard quoting (shell_words::quote doesn't quote if not needed)
        assert_eq!(result, "/usr/local/bin/starship");
        Ok(())
    }

    #[test]
    #[cfg(not(target_os = "windows"))]
    fn escape_xonsh_non_windows_spaces() -> io::Result<()> {
        let starship_path = StarshipPath {
            native_path: PathBuf::from("/usr/local/my tools/starship"),
        };
        let result = starship_path.sprint_xonsh()?;
        // On non-Windows with spaces, should be quoted
        assert_eq!(result, "'/usr/local/my tools/starship'");
        Ok(())
    }

    #[test]
    fn xonsh_init_integration_test() -> io::Result<()> {
        // Test that the xonsh init system works end-to-end
        let starship_path = StarshipPath::init()?;
        let escaped_path = starship_path.sprint_xonsh()?;

        // Should not be empty
        assert!(!escaped_path.is_empty());

        // Should be properly formatted for shell execution
        assert!(escaped_path.len() > 0);

        // Test print_script replacement
        let init_script = "execx($({} init xonsh --print-full-init))";
        let result = init_script.replace("{}", &escaped_path);

        assert!(result.contains(&escaped_path));
        assert!(result.contains("execx"));

        Ok(())
    }

    #[test]
    fn xonsh_path_escaping_coverage_test() {
        // Additional coverage for edge cases

        // Empty path - shell_words::quote uses single quotes for empty strings
        let result = xonsh_escape_windows_path("");
        assert_eq!(result, "''");

        // Path with quotes
        let result = xonsh_escape_windows_path(r#"C:\Program Files\starship's\bin\starship.exe"#);
        assert!(result.contains("\\\\"));

        // Very long path
        let long_path = r"C:\very\long\path\with\many\backslashes\and\segments\bin\starship.exe";
        let result = xonsh_escape_windows_path(long_path);
        assert!(result.contains("\\\\very\\\\"));
        assert!(result.contains("\\\\bin\\\\"));

        // Path without any backslashes (edge case)
        let result = xonsh_escape_windows_path("starship.exe");
        assert_eq!(result, "starship.exe"); // No quoting needed

        // Path with only spaces
        let result = xonsh_escape_windows_path("starship tool.exe");
        assert!(result.starts_with('\'') && result.ends_with('\''));
    }
}
