use std::ffi::{OsStr, OsString};
use std::time::Duration;

use super::Context;
use crate::utils::{CommandError, CommandOutput, create_command, run_command};

enum WorkingDir {
    Context,
    Inherit,
    Empty,
}

/// An external command which is mockable in tests, see [`Context::command`]
#[must_use]
pub struct ContextCommand<'c, 'a> {
    context: &'c Context<'a>,
    program: OsString,
    args: Vec<OsString>,
    envs: Vec<(OsString, OsString)>,
    dir: WorkingDir,
    stdin: Option<Vec<u8>>,
    timeout: bool,
    lossy: bool,
}

impl<'a> Context<'a> {
    /// Create a command which runs in `physical_dir` and is limited by `command_timeout`
    pub fn command<'c, T: AsRef<OsStr>>(&'c self, program: T) -> ContextCommand<'c, 'a> {
        ContextCommand {
            context: self,
            program: program.as_ref().to_owned(),
            args: Vec::new(),
            envs: Vec::new(),
            dir: WorkingDir::Context,
            stdin: None,
            timeout: true,
            lossy: false,
        }
    }
}

impl ContextCommand<'_, '_> {
    pub fn arg<T: AsRef<OsStr>>(&mut self, arg: T) -> &mut Self {
        self.args.push(arg.as_ref().to_owned());
        self
    }

    pub fn args<I>(&mut self, args: I) -> &mut Self
    where
        I: IntoIterator,
        I::Item: AsRef<OsStr>,
    {
        self.args
            .extend(args.into_iter().map(|arg| arg.as_ref().to_owned()));
        self
    }

    pub fn env<K: AsRef<OsStr>, V: AsRef<OsStr>>(&mut self, key: K, value: V) -> &mut Self {
        self.envs
            .push((key.as_ref().to_owned(), value.as_ref().to_owned()));
        self
    }

    /// Run in a fresh, empty temporary directory so the command cannot load untrusted files
    /// from `physical_dir`
    pub fn in_empty_dir(&mut self) -> &mut Self {
        self.dir = WorkingDir::Empty;
        self
    }

    /// Keep the working directory of the starship process
    pub fn inherit_dir(&mut self) -> &mut Self {
        self.dir = WorkingDir::Inherit;
        self
    }

    pub fn stdin(&mut self, input: impl Into<Vec<u8>>) -> &mut Self {
        self.stdin = Some(input.into());
        self
    }

    pub fn no_timeout(&mut self) -> &mut Self {
        self.timeout = false;
        self
    }

    /// Replace invalid UTF-8 in the output instead of returning [`CommandError::Decode`]
    pub fn lossy_output(&mut self) -> &mut Self {
        self.lossy = true;
        self
    }

    pub fn run(&self) -> Result<CommandOutput, CommandError> {
        let Self {
            context,
            program,
            args,
            ..
        } = self;
        let working_dir = match self.dir {
            WorkingDir::Context => Some(
                context
                    .physical_dir
                    .as_deref()
                    .ok_or(CommandError::MissingWorkingDirectory)?,
            ),
            WorkingDir::Inherit | WorkingDir::Empty => None,
        };
        log::trace!("Executing command {program:?} with args {args:?} from context");

        #[cfg(test)]
        {
            let command = crate::utils::display_command(program, args);
            if let Some(output) = context
                .cmd
                .get(command.as_str())
                .cloned()
                .or_else(|| crate::utils::mock_cmd(program, args))
            {
                return output.ok_or_else(|| CommandError::Failed {
                    code: None,
                    stdout: String::new(),
                    stderr: String::new(),
                });
            }
        }

        let mut command = create_command(program).map_err(|_| CommandError::NotFound)?;
        #[cfg(test)]
        command.envs(&context.env.env);
        command
            .args(args)
            .envs(self.envs.iter().map(|(key, value)| (key, value)));

        if let Some(dir) = working_dir {
            command.current_dir(dir);
        }
        let empty_dir = match self.dir {
            WorkingDir::Context | WorkingDir::Inherit => None,
            WorkingDir::Empty => {
                let dir = tempfile::tempdir().map_err(CommandError::Io)?;
                command.current_dir(dir.path());
                Some(dir)
            }
        };

        let time_limit = self
            .timeout
            .then(|| Duration::from_millis(context.root_config.command_timeout));
        let result = run_command(&mut command, self.stdin.as_deref(), time_limit, self.lossy);
        drop(empty_dir);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{Properties, Shell, Target};
    use std::io;
    use std::path::{Path, PathBuf};

    fn context(dir: &Path) -> Context<'static> {
        Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            dir.to_path_buf(),
            dir.to_path_buf(),
            Default::default(),
        )
    }

    fn shell<'c, 'a>(context: &'c Context<'a>, script: &str) -> ContextCommand<'c, 'a> {
        let (program, flag) = if cfg!(windows) {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };
        let mut command = context.command(program);
        command.args([flag, script]);
        command
    }

    #[test]
    fn in_empty_dir_does_not_use_current_dir() -> io::Result<()> {
        let project_dir = tempfile::tempdir()?;
        let context = context(project_dir.path());

        let output = shell(&context, if cfg!(windows) { "cd" } else { "pwd" })
            .in_empty_dir()
            .run()
            .expect("printing the working directory should succeed");

        let ran_dir = PathBuf::from(output.stdout.trim());
        assert_ne!(
            dunce::canonicalize(&ran_dir).unwrap_or_else(|_| ran_dir.clone()),
            context.physical_dir.unwrap()
        );
        assert!(!ran_dir.exists());

        project_dir.close()
    }

    #[test]
    fn env_is_passed_to_the_command() {
        let context = context(&std::env::temp_dir());
        let script = if cfg!(windows) {
            "echo %STARSHIP_TEST_VALUE%"
        } else {
            "echo $STARSHIP_TEST_VALUE"
        };

        let output = shell(&context, script)
            .env("STARSHIP_TEST_VALUE", "passed")
            .run()
            .unwrap();

        assert_eq!("passed", output.stdout.trim());
    }

    #[test]
    fn failure_keeps_exit_code_and_stderr() {
        let context = context(&std::env::temp_dir());

        let result = shell(&context, "echo oops>&2 && exit 3").run();

        let Err(CommandError::Failed { code, stderr, .. }) = result else {
            panic!("expected a failed command, got {result:?}");
        };
        assert_eq!(Some(3), code);
        assert_eq!("oops", stderr.trim());
    }

    #[test]
    fn slow_command_times_out() {
        let mut context = context(&std::env::temp_dir());
        context.root_config.command_timeout = 100;
        let (program, args): (&str, &[&str]) = if cfg!(windows) {
            ("powershell", &["-NoProfile", "-Command", "Start-Sleep 10"])
        } else {
            ("sleep", &["10"])
        };

        let result = context.command(program).args(args).run();

        assert!(matches!(result, Err(CommandError::TimedOut)), "{result:?}");
    }
}
