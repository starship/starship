#[cfg(target_os = "macos")]
mod macos;

use std::path::PathBuf;
use std::process::Command;

/// Create a `Command` for `full_path` with standard stdio setup and best-effort OS sandboxing
/// (read-only filesystem except `/dev/null`, no network) where supported.
pub fn create_command(full_path: PathBuf) -> Command {
    #[cfg(target_os = "macos")]
    {
        macos::create_command(full_path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        use std::process::Stdio;
        #[allow(clippy::disallowed_methods)]
        let mut cmd = Command::new(full_path);
        cmd.stderr(Stdio::piped())
            .stdout(Stdio::piped())
            .stdin(Stdio::null());
        cmd
    }
}
