#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use super::{CommandOutput, process};

/// Prompt commands retain their sandbox policy until execution. The standard
/// command is a builder on Windows, where restricted launches use the native
/// process API instead of Command::spawn.
#[derive(Debug)]
pub struct PromptCommand(Backend);

#[derive(Debug)]
enum Backend {
    Standard(Command),
    #[cfg(target_os = "linux")]
    LinuxSandboxed(Command),
    #[cfg(windows)]
    WindowsSandboxed(Command),
}

impl PromptCommand {
    pub(crate) fn new(command: Command) -> Self {
        Self(Backend::Standard(command))
    }

    fn command_mut(&mut self) -> &mut Command {
        match &mut self.0 {
            Backend::Standard(command) => command,
            #[cfg(target_os = "linux")]
            Backend::LinuxSandboxed(command) => command,
            #[cfg(windows)]
            Backend::WindowsSandboxed(command) => command,
        }
    }

    pub fn args<I, S>(&mut self, args: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.command_mut().args(args);
        self
    }

    pub fn current_dir(&mut self, dir: impl AsRef<Path>) -> &mut Self {
        self.command_mut().current_dir(dir);
        self
    }

    pub fn env(&mut self, key: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> &mut Self {
        self.command_mut().env(key, value);
        self
    }

    #[cfg(test)]
    pub fn envs<I, K, V>(&mut self, envs: I) -> &mut Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    {
        self.command_mut().envs(envs);
        self
    }

    pub fn output_timeout(&mut self, timeout: Duration) -> io::Result<Option<Output>> {
        match &mut self.0 {
            Backend::Standard(command) => process::output_timeout(command, timeout),
            #[cfg(target_os = "linux")]
            Backend::LinuxSandboxed(command) => linux::output(command, timeout),
            #[cfg(windows)]
            Backend::WindowsSandboxed(command) => windows::output(command, timeout),
        }
    }

    pub fn exec_timeout(&mut self, timeout: Duration) -> Option<CommandOutput> {
        let start = Instant::now();
        let result = self.output_timeout(timeout);
        super::decode_command_output(self.command_mut().get_program(), start, result)
    }
}

/// Prepare a command with standard stdio and the platform's sandbox policy.
pub fn create_command(full_path: PathBuf) -> PromptCommand {
    #[cfg(target_os = "linux")]
    {
        PromptCommand(Backend::LinuxSandboxed(process::command(full_path)))
    }
    #[cfg(target_os = "macos")]
    {
        PromptCommand::new(macos::create_command(full_path))
    }
    #[cfg(windows)]
    {
        #[allow(clippy::disallowed_methods)]
        let cmd = Command::new(full_path);
        PromptCommand(Backend::WindowsSandboxed(cmd))
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        PromptCommand::new(process::command(full_path))
    }
}
