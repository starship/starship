use crate::config::{ModuleConfig, StarshipConfig};
use crate::configs::StarshipRootConfig;
use crate::module::Module;
use crate::utils::{CommandOutput, PathExt, read_file};

use crate::modules;
use crate::utils;
use clap::Parser;
use gix::config::tree::{Key, Safe};
use gix::{Repository, ThreadSafeRepository};
#[cfg(test)]
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt::Debug;
use std::fs;
use std::marker::PhantomData;
use std::num::ParseIntError;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::string::String;
use std::sync::{OnceLock, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use terminal_size::terminal_size;

pub use crate::utils::env::Env;
pub use crate::utils::statusline::{
    ClaudeCodeData, ContextWindow, CostInfo, CurrentUsage, ModelInfo, Workspace,
};

mod command;
mod git_repo;
mod jj_repo;

pub use command::ContextCommand;
pub use git_repo::{GitRemote, GitRepo};
pub use jj_repo::JJRepo;
#[cfg(test)]
pub use jj_repo::mock_jj_cmd;

/// Context contains data or common methods that may be used by multiple modules.
/// The data contained within Context will be relevant to this particular rendering
/// of the prompt.
pub struct Context<'a> {
    /// The deserialized configuration map from the user's `starship.toml` file.
    pub config: StarshipConfig,

    /// The current working directory that starship is being called in.
    pub current_dir: PathBuf,

    /// A logical directory path which should represent the same directory as `current_dir`,
    /// though may appear different.
    /// E.g. when navigating to a `PSDrive` in `PowerShell`, or a path without symlinks resolved.
    pub logical_dir: PathBuf,

    /// A struct containing directory contents in a lookup-optimized format.
    dir_contents: OnceLock<Result<DirContents, std::io::Error>>,

    /// Properties to provide to modules.
    pub properties: Properties,

    /// Private field to store Git information for modules who need it
    git_repo: OnceLock<Result<GitRepo, gix::Error>>,

    /// Private field to store JJ information for modules who need it
    jj_repo: OnceLock<Option<JJRepo>>,

    /// Cached result of whether `fossil` accepts `--no-th-hook`
    fossil_supports_no_th_hook: OnceLock<Option<bool>>,

    /// The shell the user is assumed to be running
    pub shell: Shell,

    /// Which prompt to print (main, right, ...)
    pub target: Target,

    /// Width of terminal, or zero if width cannot be detected.
    pub width: usize,

    /// A `HashMap` of environment variable mocks
    pub env: Env<'a>,

    /// A `HashMap` of command mocks
    #[cfg(test)]
    pub cmd: HashMap<&'a str, Option<CommandOutput>>,

    /// a mock of the root directory
    #[cfg(test)]
    pub root_dir: tempfile::TempDir,

    #[cfg(feature = "battery")]
    pub battery_info_provider: &'a (dyn crate::modules::BatteryInfoProvider + Send + Sync),

    /// Starship root config
    pub root_config: StarshipRootConfig,

    /// Claude Code session data (when running as statusline)
    pub claude_code_data: Option<Box<ClaudeCodeData>>,

    /// Avoid issues with unused lifetimes when features are disabled
    _marker: PhantomData<&'a ()>,
}

impl<'a> Context<'a> {
    /// Identify the current working directory and create an instance of Context
    /// for it. "logical-path" is used when a shell allows the "current working directory"
    /// to be something other than a file system path (like powershell provider specific paths).
    pub fn new(arguments: Properties, target: Target) -> Self {
        let shell = Context::get_shell();

        // Retrieve the "current directory".
        // If the path argument is not set fall back to the OS current directory.
        let path = arguments
            .path
            .clone()
            .or_else(|| env::current_dir().ok())
            .or_else(|| env::var("PWD").map(PathBuf::from).ok())
            .or_else(|| arguments.logical_path.clone())
            .unwrap_or_default();

        // Retrieve the "logical directory".
        // If the path argument is not set fall back to the PWD env variable set by many shells
        // or to the other path.
        let logical_path = arguments
            .logical_path
            .clone()
            .or_else(|| env::var("PWD").map(PathBuf::from).ok())
            .unwrap_or_else(|| path.clone());

        Self::new_with_shell_and_path(
            arguments,
            shell,
            target,
            path,
            logical_path,
            Default::default(),
        )
    }

    /// Create a new instance of Context for the provided directory
    pub fn new_with_shell_and_path(
        mut properties: Properties,
        shell: Shell,
        target: Target,
        path: PathBuf,
        logical_path: PathBuf,
        env: Env<'a>,
    ) -> Self {
        let config = StarshipConfig::initialize(get_config_path_os(&env).as_deref());

        // If the vector is zero-length, we should pretend that we didn't get a
        // pipestatus at all (since this is the input `--pipestatus=""`)
        if properties
            .pipestatus
            .as_deref()
            .is_some_and(|p| p.len() == 1 && p[0].is_empty())
        {
            properties.pipestatus = None;
        }
        log::trace!(
            "Received completed pipestatus of {:?}",
            properties.pipestatus
        );

        // If status-code is empty, set it to None
        if matches!(properties.status_code.as_deref(), Some("")) {
            properties.status_code = None;
        }

        // Canonicalize the current path to resolve symlinks, etc.
        // NOTE: On Windows this may convert the path to extended-path syntax.
        let current_dir = Context::expand_tilde(path);
        let current_dir = dunce::canonicalize(&current_dir).unwrap_or(current_dir);
        let logical_dir = logical_path;

        let root_config = config
            .config
            .as_ref()
            .map_or_else(StarshipRootConfig::default, StarshipRootConfig::load);

        let width = properties.terminal_width;

        Self {
            config,
            properties,
            current_dir,
            logical_dir,
            dir_contents: OnceLock::new(),
            git_repo: OnceLock::new(),
            jj_repo: OnceLock::new(),
            fossil_supports_no_th_hook: OnceLock::new(),
            shell,
            target,
            width,
            env,
            #[cfg(test)]
            root_dir: tempfile::TempDir::new().unwrap(),
            #[cfg(test)]
            cmd: HashMap::new(),
            #[cfg(feature = "battery")]
            battery_info_provider: &crate::modules::BatteryInfoProviderImpl,
            root_config,
            claude_code_data: None,
            _marker: PhantomData,
        }
    }

    /// Sets the context config, overwriting the existing config
    pub fn set_config(mut self, config: toml::Table) -> Self {
        self.root_config = StarshipRootConfig::load(&config);
        self.config = StarshipConfig {
            config: Some(config),
        };
        self
    }

    /// Sets the Claude Code session data
    pub fn with_claude_code_data(mut self, data: ClaudeCodeData) -> Self {
        self.claude_code_data = Some(Box::new(data));
        self
    }

    // Tries to retrieve home directory from a table in testing mode or else retrieves it from the os
    pub fn get_home(&self) -> Option<PathBuf> {
        home_dir(&self.env)
    }

    // Retrieves a environment variable from the os or from a table if in testing mode
    #[inline]
    pub fn get_env<K: AsRef<str>>(&self, key: K) -> Option<String> {
        self.env.get_env(key)
    }

    // Retrieves a environment variable from the os or from a table if in testing mode (os version)
    #[inline]
    pub fn get_env_os<K: AsRef<str>>(&self, key: K) -> Option<OsString> {
        self.env.get_env_os(key)
    }

    /// Convert a `~` in a path to the home directory
    pub fn expand_tilde(dir: PathBuf) -> PathBuf {
        if dir.starts_with("~") {
            let without_home = dir.strip_prefix("~").unwrap();
            return utils::home_dir().unwrap().join(without_home);
        }
        dir
    }

    /// Create a new module
    pub fn new_module(&self, name: &str) -> Module<'_> {
        let config = self.config.get_module_config(name);
        let desc = modules::description(name);

        Module::new(name, desc, config)
    }

    /// Check if `disabled` option of the module is true in configuration file.
    pub fn is_module_disabled_in_config(&self, name: &str) -> bool {
        let config = self.config.get_module_config(name);

        // If the segment has "disabled" set to "true", don't show it
        let disabled = config.and_then(|table| table.as_table()?.get("disabled")?.as_bool());

        disabled == Some(true)
    }

    /// Returns true when a negated environment variable is defined in `env_vars` and is present
    fn has_negated_env_var(&self, env_vars: &'a [&'a str]) -> bool {
        env_vars
            .iter()
            .filter_map(|env_var| env_var.strip_prefix('!'))
            .any(|env_var| self.get_env(env_var).is_some())
    }

    /// Returns true if `detect_env_vars` is empty,
    /// or if at least one environment variable is set and no negated environment variable is set
    pub fn detect_env_vars(&'a self, env_vars: &'a [&'a str]) -> bool {
        if env_vars.is_empty() {
            return true;
        }

        if self.has_negated_env_var(env_vars) {
            return false;
        }

        // Returns true if at least one environment variable is set
        let mut iter = env_vars
            .iter()
            .filter(|env_var| !env_var.starts_with('!'))
            .peekable();

        iter.peek().is_none() || iter.any(|env_var| self.get_env(env_var).is_some())
    }

    /// Returns an enum indicating if `detect_env_vars` contains negated or non-negated variables
    pub fn detect_env_vars2(&'a self, env_vars: &'a [&'a str]) -> Detected {
        if env_vars.is_empty() {
            return Detected::Empty;
        }

        if self.has_negated_env_var(env_vars) {
            return Detected::Negated;
        }

        let mut iter = env_vars
            .iter()
            .filter(|env_var| !env_var.starts_with('!'))
            .peekable();

        if iter.any(|env_var| self.get_env(env_var).is_some()) {
            Detected::Yes
        } else {
            Detected::No
        }
    }

    // returns a new ScanDir struct with reference to current dir_files of context
    // see ScanDir for methods
    pub fn try_begin_scan(&'a self) -> Option<ScanDir<'a>> {
        Some(ScanDir {
            dir_contents: self.dir_contents().ok()?,
            files: &[],
            folders: &[],
            extensions: &[],
        })
    }

    /// Begins an ancestor scan at the current directory, see [`ScanAncestors`] for available
    /// methods.
    pub fn begin_ancestor_scan(&'a self) -> ScanAncestors<'a> {
        self.begin_ancestor_scan_from(&self.current_dir)
    }

    /// Resume scanning above a directory already checked, without crossing its device boundary.
    pub(crate) fn begin_parent_scan(&'a self, child: &'a Path) -> Option<ScanAncestors<'a>> {
        let parent = child.parent()?;
        if parent.device_id() != child.device_id() {
            return None;
        }
        Some(self.begin_ancestor_scan_from(parent))
    }

    /// Begins an ancestor scan at the given directory, see [`ScanAncestors`] for available
    /// methods.
    pub fn begin_ancestor_scan_from(&'a self, path: &'a Path) -> ScanAncestors<'a> {
        let dir_contents = if path == self.current_dir {
            self.dir_contents().ok()
        } else {
            None
        };
        ScanAncestors {
            path,
            dir_contents,
            files: &[],
            folders: &[],
        }
    }

    /// Will lazily get repo root and branch when a module requests it.
    pub fn get_git_repo(&self) -> Result<&GitRepo, &gix::Error> {
        self.git_repo
            .get_or_init(|| -> Result<GitRepo, gix::Error> {
                // Load all the configuration as it affects aspects of the
                // `git_status` and `git_metrics` modules.
                let config = gix::open::permissions::Config {
                    git_binary: true,
                    ..gix::open::permissions::Config::all()
                };

                let bare_repository_override =
                    Safe::BARE_REPOSITORY.validated_assignment("explicit".into())?;

                let shared_repo =
                    match ThreadSafeRepository::discover_with_environment_overrides_opts(
                        &self.current_dir,
                        gix::discover::upwards::Options {
                            match_ceiling_dir_or_error: false,
                            ..Default::default()
                        },
                        |options, trust| {
                            // Implicitly treat bare repositories as untrusted
                            options
                                .config_overrides([bare_repository_override])
                                .permissions(gix::open::Permissions {
                                    config,
                                    ..gix::open::Permissions::default_for_level(trust)
                                })
                        },
                    ) {
                        Ok(repo) => repo,
                        Err(e) => {
                            log::debug!("Failed to find git repo: {e}");
                            return Err(e);
                        }
                    };

                let repository = shared_repo.to_thread_local();
                let trust = repository.git_dir_trust();
                log::trace!("Found git repo: {repository:?}, (trust: {trust:?})");

                let branch = get_current_branch(&repository);
                let remote =
                    get_remote_repository_info(&repository, branch.as_ref().map(AsRef::as_ref));
                let path = repository.path().to_path_buf();

                let fs_monitor_value_is_true = repository
                    .config_snapshot()
                    .boolean("core.fsmonitor")
                    .unwrap_or(false);

                Ok(GitRepo {
                    repo: shared_repo,
                    branch: branch.map(|b| b.shorten().to_string()),
                    workdir: repository.workdir().map(PathBuf::from),
                    path,
                    state: repository.state(),
                    remote,
                    fs_monitor_value_is_true,
                    trust,
                })
            })
            .as_ref()
    }

    /// Will lazily discover Jujutsu repo root when a module requests it.
    pub fn get_jj_repo(&self) -> Option<&JJRepo> {
        self.jj_repo.get_or_init(|| JJRepo::discover(self)).as_ref()
    }

    #[cfg(test)]
    pub(crate) fn set_git_trust(&mut self, trust: gix::sec::Trust) {
        // Override only Starship's command policy, leaving discovery and gix permissions intact.
        self.get_git_repo().expect("test repository must open");
        self.git_repo.get_mut().unwrap().as_mut().unwrap().trust = trust;
    }

    #[cfg(test)]
    pub fn set_jj_repo(&mut self, repo: JJRepo) {
        self.jj_repo = OnceLock::from(Some(repo));
    }

    pub fn dir_contents(&self) -> Result<&DirContents, &std::io::Error> {
        self.dir_contents
            .get_or_init(|| {
                let timeout = self.root_config.scan_timeout;
                DirContents::from_path_with_timeout(
                    &self.current_dir,
                    Duration::from_millis(timeout),
                    self.root_config.follow_symlinks,
                )
            })
            .as_ref()
    }

    fn get_shell() -> Shell {
        let shell = env::var("STARSHIP_SHELL").unwrap_or_default();
        match shell.as_str() {
            "bash" => Shell::Bash,
            "fish" => Shell::Fish,
            "ion" => Shell::Ion,
            "pwsh" => Shell::Pwsh,
            "powershell" => Shell::PowerShell,
            "zsh" => Shell::Zsh,
            "elvish" => Shell::Elvish,
            "tcsh" => Shell::Tcsh,
            "nu" => Shell::Nu,
            "xonsh" => Shell::Xonsh,
            "cmd" => Shell::Cmd,
            _ => Shell::Unknown,
        }
    }

    // TODO: This should be used directly by clap parse
    pub fn get_cmd_duration(&self) -> Option<u128> {
        self.properties
            .cmd_duration
            .as_deref()
            .and_then(|cd| cd.parse::<u128>().ok())
    }

    /// Execute a command and return the output on stdout and stderr if successful.
    /// Use [`Context::command`] for more options or to find out why it failed.
    #[inline]
    pub fn exec_cmd<T: AsRef<OsStr> + Debug, U: AsRef<OsStr> + Debug>(
        &self,
        cmd: T,
        args: &[U],
    ) -> Option<CommandOutput> {
        self.command(cmd).args(args).run().ok()
    }

    /// Suppress repository TH1 hooks on Fossil builds that support them.
    pub fn exec_fossil_cmd(&self, args: &[&str]) -> Option<CommandOutput> {
        let supports_no_th_hook = *self
            .fossil_supports_no_th_hook
            .get_or_init(|| self.probe_fossil_no_th_hook());

        let mut command = self.command("fossil");
        command.args(args);
        if supports_no_th_hook? {
            command.arg("--no-th-hook");
        }
        command.run().ok()
    }

    fn probe_fossil_no_th_hook(&self) -> Option<bool> {
        let result = self
            .command("fossil")
            .args(["version", "--no-th-hook"])
            .in_empty_dir()
            .run();
        let stderr = match result {
            Ok(output) if output.stdout.is_empty() => output.stderr,
            Ok(_) => return Some(true),
            Err(utils::CommandError::Failed { stderr, .. }) => stderr,
            Err(_) => return None,
        };
        if stderr.contains("--no-th-hook") && stderr.to_ascii_lowercase().contains("unrecognized") {
            Some(false)
        } else {
            None
        }
    }

    /// Attempt to execute several commands with `exec_cmd`, return the results of the first that works
    pub fn exec_cmds_return_first(&self, commands: &[Vec<&str>]) -> Option<CommandOutput> {
        commands
            .iter()
            .find_map(|attempt| self.exec_cmd(attempt[0], &attempt[1..]))
    }

    /// Returns the string contents of a file from the current working directory
    pub fn read_file_from_pwd(&self, file_name: &str) -> Option<String> {
        if !self.try_begin_scan()?.set_files(&[file_name]).is_match() {
            log::debug!(
                "Not attempting to read {file_name} because, it was not found during scan."
            );
            return None;
        }

        read_file(self.current_dir.join(file_name)).ok()
    }

    pub fn get_config_path_os(&self) -> Option<OsString> {
        get_config_path_os(&self.env)
    }

    /// Checks if it is a SSH session
    pub fn is_ssh_session(&self) -> bool {
        ["SSH_CONNECTION", "SSH_TTY", "SSH_CLIENT"]
            .iter()
            .any(|s| self.get_env_os(s).is_some())
    }
}

impl Default for Context<'_> {
    fn default() -> Self {
        Self::new(Default::default(), Target::Main)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Detected {
    /// `detect_env_vars` was empty.
    Empty,
    /// A negated variable was found.
    Negated,
    /// A non-negated variable was found.
    Yes,
    /// No non-negated variables were found.
    No,
}

fn home_dir(env: &Env) -> Option<PathBuf> {
    if cfg!(test)
        && let Some(home) = env.get_env("HOME")
    {
        return Some(PathBuf::from(home));
    }
    utils::home_dir()
}

/// The configuration file a new context reads.
///
/// In-crate unit tests read only explicitly mocked configuration. Integration
/// tests compile the library normally and must isolate their own environment.
fn get_config_path_os(env: &Env) -> Option<OsString> {
    if cfg!(test) && env.get_env_os("STARSHIP_CONFIG").is_none() && env.get_env("HOME").is_none() {
        return None;
    }
    if let Some(config_path) = env.get_env_os("STARSHIP_CONFIG") {
        return Some(config_path);
    }
    Some(home_dir(env)?.join(".config").join("starship.toml").into())
}

#[derive(Debug)]
pub struct DirContents {
    // HashSet of all files, no folders, relative to the base directory given at construction.
    files: HashSet<PathBuf>,
    // HashSet of all file names, e.g. the last section without any folders, as strings.
    file_names: HashSet<String>,
    // HashSet of all folders, relative to the base directory given at construction.
    folders: HashSet<PathBuf>,
    // HashSet of all extensions found, without dots, e.g. "js" instead of ".js".
    extensions: HashSet<String>,
    // Whether every directory entry was read before the timeout.
    complete: bool,
    // Whether symlinks were followed when classifying directory entries.
    follow_symlinks: bool,
}

enum DirScanMessage {
    Entry(PathBuf, bool),
    EntryFailed,
    Finished,
}

impl DirContents {
    #[cfg(test)]
    fn from_path(base: &Path, follow_symlinks: bool) -> Result<Self, std::io::Error> {
        Self::from_path_with_timeout(base, Duration::from_secs(30), follow_symlinks)
    }

    fn from_path_with_timeout(
        base: &Path,
        timeout: Duration,
        follow_symlinks: bool,
    ) -> Result<Self, std::io::Error> {
        let start = Instant::now();
        let base = base.to_owned();
        let (tx, rx) = mpsc::channel();

        // Opening the directory and resolving symlinks can both block on network mounts.
        thread::Builder::new()
            .name("from_path_with_timeout worker".into())
            .spawn(move || {
                let entries = match fs::read_dir(base) {
                    Ok(entries) => entries,
                    Err(err) => {
                        let _ = tx.send(Err(err));
                        return;
                    }
                };
                for entry in entries {
                    let Ok(entry) = entry else {
                        if tx.send(Ok(DirScanMessage::EntryFailed)).is_err() {
                            return;
                        }
                        continue;
                    };
                    let is_dir = match entry.file_type() {
                        Ok(kind) if follow_symlinks && kind.is_symlink() => entry.path().is_dir(),
                        Ok(kind) => kind.is_dir(),
                        Err(_) if follow_symlinks => entry.path().is_dir(),
                        Err(_) => false,
                    };
                    if tx
                        .send(Ok(DirScanMessage::Entry(entry.file_name().into(), is_dir)))
                        .is_err()
                    {
                        break;
                    }
                }
                let _ = tx.send(Ok(DirScanMessage::Finished));
            })?;

        let timeout = (!cfg!(test)).then_some(timeout);
        Self::from_entries(rx, start, timeout, follow_symlinks)
    }

    fn from_entries(
        rx: mpsc::Receiver<std::io::Result<DirScanMessage>>,
        start: Instant,
        timeout: Option<Duration>,
        follow_symlinks: bool,
    ) -> std::io::Result<Self> {
        let mut folders: HashSet<PathBuf> = HashSet::new();
        let mut files: HashSet<PathBuf> = HashSet::new();
        let mut file_names: HashSet<String> = HashSet::new();
        let mut extensions: HashSet<String> = HashSet::new();
        let mut complete = false;
        let mut entry_failed = false;

        loop {
            let msg = match timeout {
                Some(timeout) => rx.recv_timeout(timeout.saturating_sub(start.elapsed())),
                None => rx.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected),
            };
            match msg {
                Ok(Err(err)) => return Err(err),
                Ok(Ok(DirScanMessage::EntryFailed)) => entry_failed = true,
                Ok(Ok(DirScanMessage::Finished)) => {
                    complete = !entry_failed;
                    break;
                }
                Ok(Ok(DirScanMessage::Entry(path, is_dir))) => {
                    if is_dir {
                        folders.insert(path);
                    } else {
                        let name = path.to_string_lossy();
                        // Index both tar.gz and gz for foo.tar.gz, skipping dotfiles.
                        if !name.starts_with('.')
                            && let Some((_, full)) = name.split_once('.')
                        {
                            if !extensions.contains(full) {
                                extensions.insert(full.to_owned());
                            }
                            if let Some((_, short)) = full.rsplit_once('.')
                                && !extensions.contains(short)
                            {
                                extensions.insert(short.to_owned());
                            }
                        }
                        file_names.insert(name.into_owned());
                        files.insert(path);
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    log::warn!("Scanning current directory timed out.");
                    log::warn!(
                        "You can set scan_timeout in your config to a higher value to allow longer-running scans to keep executing."
                    );
                    break;
                }
            }
        }

        log::trace!(
            "Building HashSets of directory files, folders and extensions took {:?}",
            start.elapsed()
        );

        Ok(Self {
            files,
            file_names,
            folders,
            extensions,
            complete,
            follow_symlinks,
        })
    }

    pub fn files(&self) -> impl Iterator<Item = &PathBuf> {
        self.files.iter()
    }

    pub fn has_file(&self, path: &str) -> bool {
        self.files.contains(Path::new(path))
    }

    pub fn has_file_name(&self, name: &str) -> bool {
        self.file_names.contains(name)
    }

    pub fn has_folder(&self, path: &str) -> bool {
        self.folders.contains(Path::new(path))
    }

    pub fn has_extension(&self, ext: &str) -> bool {
        self.extensions.contains(ext)
    }

    pub fn has_any_positive_file_name(&self, names: &[&str]) -> bool {
        names
            .iter()
            .any(|name| !name.starts_with('!') && self.has_file_name(name))
    }

    pub fn has_any_positive_folder(&self, paths: &[&str]) -> bool {
        paths
            .iter()
            .any(|path| !path.starts_with('!') && self.has_folder(path))
    }

    pub fn has_any_positive_extension(&self, exts: &[&str]) -> bool {
        exts.iter()
            .any(|ext| !ext.starts_with('!') && self.has_extension(ext))
    }

    pub fn has_no_negative_file_name(&self, names: &[&str]) -> bool {
        !names
            .iter()
            .any(|name| name.starts_with('!') && self.has_file_name(&name[1..]))
    }

    pub fn has_no_negative_folder(&self, paths: &[&str]) -> bool {
        !paths
            .iter()
            .any(|path| path.starts_with('!') && self.has_folder(&path[1..]))
    }

    pub fn has_no_negative_extension(&self, exts: &[&str]) -> bool {
        !exts
            .iter()
            .any(|ext| ext.starts_with('!') && self.has_extension(&ext[1..]))
    }
}

// A struct of Criteria which will be used to verify current PathBuf is
// of X language, criteria can be set via the builder pattern
pub struct ScanDir<'a> {
    dir_contents: &'a DirContents,
    files: &'a [&'a str],
    folders: &'a [&'a str],
    extensions: &'a [&'a str],
}

impl<'a> ScanDir<'a> {
    #[must_use]
    pub const fn set_files(mut self, files: &'a [&'a str]) -> Self {
        self.files = files;
        self
    }

    #[must_use]
    pub const fn set_extensions(mut self, extensions: &'a [&'a str]) -> Self {
        self.extensions = extensions;
        self
    }

    #[must_use]
    pub const fn set_folders(mut self, folders: &'a [&'a str]) -> Self {
        self.folders = folders;
        self
    }

    /// based on the current `PathBuf` check to see
    /// if any of this criteria match or exist and returning a boolean
    pub fn is_match(&self) -> bool {
        // if there exists a file with a file/folder/ext we've said we don't want,
        // fail the match straight away
        self.dir_contents.has_no_negative_extension(self.extensions)
            && self.dir_contents.has_no_negative_file_name(self.files)
            && self.dir_contents.has_no_negative_folder(self.folders)
            && (self
                .dir_contents
                .has_any_positive_extension(self.extensions)
                || self.dir_contents.has_any_positive_file_name(self.files)
                || self.dir_contents.has_any_positive_folder(self.folders))
    }
}

fn is_single_component(marker: &str) -> bool {
    let mut components = Path::new(marker).components();
    matches!(components.next(), Some(std::path::Component::Normal(_)))
        && components.next().is_none()
}

/// Scans the ancestors of a given path until a directory containing one of the given files or
/// folders is found.
pub struct ScanAncestors<'a> {
    path: &'a Path,
    dir_contents: Option<&'a DirContents>,
    files: &'a [&'a str],
    folders: &'a [&'a str],
}

impl<'a> ScanAncestors<'a> {
    #[must_use]
    pub const fn set_files(mut self, files: &'a [&'a str]) -> Self {
        self.files = files;
        self
    }

    #[must_use]
    pub const fn set_folders(mut self, folders: &'a [&'a str]) -> Self {
        self.folders = folders;
        self
    }

    fn probe_entry(&self, buf: &mut PathBuf, marker: &str, check: fn(&Path) -> bool) -> bool {
        if is_single_component(marker) {
            buf.push(marker);
            let matched = check(buf);
            buf.pop();
            matched
        } else {
            check(&buf.join(marker))
        }
    }

    /// Checks `buf` using cached `DirContents` first, falling back to filesystem probes for
    /// multi-component markers, file-hit verification, symlinked folders when `dc` did not
    /// follow symlinks, and absent markers when `dc` is incomplete.
    ///
    /// Returns whether a marker was found.
    fn matches_with_dir_contents(&self, buf: &mut PathBuf, dc: &DirContents) -> bool {
        for file in self.files {
            if is_single_component(file)
                && dc.has_file(file)
                && self.probe_entry(buf, file, Path::is_file)
            {
                return true;
            }
        }

        for folder in self.folders {
            if is_single_component(folder) && dc.has_folder(folder) {
                return true;
            }
        }

        for file in self.files {
            if (!is_single_component(file) || (!dc.complete && !dc.has_file(file)))
                && self.probe_entry(buf, file, Path::is_file)
            {
                return true;
            }
        }

        for folder in self.folders {
            let needs_probe = !is_single_component(folder)
                || (!dc.has_folder(folder)
                    && (!dc.complete || (!dc.follow_symlinks && dc.has_file(folder))));
            if needs_probe && self.probe_entry(buf, folder, Path::is_dir) {
                return true;
            }
        }

        false
    }

    /// Scans upwards starting from the initial path until a directory containing one of the given
    /// files or folders is found.
    ///
    /// The scan does not cross device boundaries.
    pub fn scan(&self) -> Option<PathBuf> {
        let path = self.path;
        let initial_device_id = path.device_id();

        // We want to avoid reallocations during the search so we pre-allocate a buffer with enough
        // capacity to hold the longest path + any marker (we could find the length of the longest
        // marker programmatically but that would actually cost more than preallocating a few bytes too many).
        let mut buf = PathBuf::with_capacity(path.as_os_str().len() + 15);
        path.clone_into(&mut buf);

        if let Some(dc) = self.dir_contents {
            if initial_device_id != buf.device_id() {
                return None;
            }

            if self.matches_with_dir_contents(&mut buf, dc) {
                return Some(buf);
            }

            if !buf.pop() {
                return None;
            }
        }

        loop {
            if initial_device_id != buf.device_id() {
                break;
            }

            for file in self.files {
                // Then for each file, we look for `buf/file`
                if self.probe_entry(&mut buf, file, Path::is_file) {
                    return Some(buf);
                }
            }

            for folder in self.folders {
                // Then for each folder, we look for `buf/folder`
                if self.probe_entry(&mut buf, folder, Path::is_dir) {
                    return Some(buf);
                }
            }

            // Then we go up one level until there is no more level to go up with
            if !buf.pop() {
                break;
            }
        }

        None
    }
}

fn get_current_branch(repository: &Repository) -> Option<gix::refs::FullName> {
    repository.head_name().ok()?
}

fn get_remote_repository_info(
    repository: &Repository,
    branch_name: Option<&gix::refs::FullNameRef>,
) -> Option<GitRemote> {
    let branch_name = branch_name?;
    let branch = repository
        .branch_remote_ref_name(branch_name, gix::remote::Direction::Fetch)
        .and_then(std::result::Result::ok)
        .map(|r| r.shorten().to_string());
    let name = repository
        .branch_remote_name(branch_name.shorten(), gix::remote::Direction::Fetch)
        .map(|n| n.to_string());

    Some(GitRemote { branch, name })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Fish,
    Ion,
    Pwsh,
    PowerShell,
    Zsh,
    Elvish,
    Tcsh,
    Nu,
    Xonsh,
    Cmd,
    Unknown,
}

/// Which kind of prompt target to print (main prompt, rprompt, ...)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Main,
    Right,
    Continuation,
    Profile(String),
}

/// Properties as passed on from the shell as arguments
#[derive(Parser, Debug)]
pub struct Properties {
    /// The status code of the previously run command as an unsigned or signed 32bit integer
    #[clap(short = 's', long = "status", allow_negative_numbers = true)]
    pub status_code: Option<String>,
    /// Bash, Fish and Zsh support returning codes for each process in a pipeline.
    #[clap(long, value_delimiter = ' ')]
    pub pipestatus: Option<Vec<String>>,
    /// The width of the current interactive terminal.
    #[clap(short = 'w', long, default_value_t=default_width(), value_parser=parse_width)]
    terminal_width: usize,
    /// The path that the prompt should render for.
    #[clap(short, long)]
    path: Option<PathBuf>,
    /// The logical path that the prompt should render for.
    /// This path should be a virtual/logical representation of the PATH argument.
    #[clap(short = 'P', long)]
    logical_path: Option<PathBuf>,
    /// The execution duration of the last command, in milliseconds
    #[clap(short = 'd', long)]
    pub cmd_duration: Option<String>,
    /// The keymap of fish/zsh/cmd
    #[clap(short = 'k', long, default_value = "viins")]
    pub keymap: String,
    /// The number of currently running jobs
    #[clap(short, long, default_value_t, value_parser=parse_i64)]
    pub jobs: i64,
    /// The current value of SHLVL, for shells that mis-handle it in $()
    #[clap(long, value_parser=parse_i64)]
    pub shlvl: Option<i64>,
}

impl Default for Properties {
    fn default() -> Self {
        Self {
            status_code: None,
            pipestatus: None,
            terminal_width: default_width(),
            path: None,
            logical_path: None,
            cmd_duration: None,
            keymap: "viins".to_string(),
            jobs: 0,
            shlvl: None,
        }
    }
}

/// Parse String, but treat empty strings as `None`
fn parse_trim<F: FromStr>(value: &str) -> Option<Result<F, F::Err>> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    Some(F::from_str(value))
}

fn parse_i64(value: &str) -> Result<i64, ParseIntError> {
    parse_trim(value).unwrap_or(Ok(0))
}

fn default_width() -> usize {
    terminal_size().map_or(80, |(w, _)| w.0 as usize)
}

fn parse_width(width: &str) -> Result<usize, ParseIntError> {
    parse_trim(width).unwrap_or_else(|| Ok(default_width()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::default_context;
    use std::io;

    #[test]
    fn properties_accept_signed_and_unsigned_status_codes() {
        for status in ["-1", "-2147483648", "0", "4294967295"] {
            for flag in ["-s", "--status"] {
                let properties =
                    Properties::try_parse_from(["starship", flag, status, "--jobs", "2"]).unwrap();

                assert_eq!(properties.status_code.as_deref(), Some(status));
                assert_eq!(properties.jobs, 2);
            }
        }
    }

    #[test]
    fn properties_require_a_status_value() {
        for flag in ["-s", "--status"] {
            assert!(Properties::try_parse_from(["starship", flag, "--jobs"]).is_err());
            assert!(Properties::try_parse_from(["starship", flag, "--not-a-number"]).is_err());
        }
    }

    #[test]
    fn git_discovery_treats_implicit_bare_repositories_as_explicit() -> io::Result<()> {
        use crate::test::{ModuleRenderer, config_cmd_for_tests};
        use crate::utils::create_command;
        use gix::sec::Trust;

        let dir = tempfile::tempdir()?;
        let embedded = dir.path().join("embedded.git");
        let mut init = create_command("git")?;
        config_cmd_for_tests(&mut init);
        init.args(["init", "--bare", "-q"]).arg(&embedded);
        assert!(init.status()?.success());
        let mut local_policy = create_command("git")?;
        local_policy
            .args(["-C"])
            .arg(&embedded)
            .args(["config", "safe.bareRepository", "all"]);
        assert!(local_policy.status()?.success());

        let context: Context = ModuleRenderer::new("git_status").path(&embedded).into();
        let repo = context.get_git_repo().unwrap();
        assert_eq!(
            repo.trust,
            Trust::Reduced,
            "the injected explicit policy overrides both the unset default and repository-local config"
        );
        assert_eq!(
            repo.use_git_executable(true),
            Some(false),
            "reduced trust must not run the Git executable"
        );
        dir.close()
    }

    #[test]
    fn git_executable_preference_requires_full_trust() -> io::Result<()> {
        use crate::test::{COMMON_GIT_PROVIDERS, fixture_repo};
        use gix::sec::Trust;

        let repo_dir = fixture_repo(COMMON_GIT_PROVIDERS[0])?;
        let mut context: Context = crate::test::ModuleRenderer::new("git_status")
            .path(repo_dir.path())
            .into();

        for (trust, enabled, expected) in [
            (Trust::Full, false, false),
            (Trust::Full, true, true),
            (Trust::Reduced, false, false),
            (Trust::Reduced, true, false),
        ] {
            context.set_git_trust(trust);
            assert_eq!(
                context.get_git_repo().unwrap().use_git_executable(enabled),
                Some(expected),
            );
        }
        repo_dir.close()
    }

    #[test]
    fn git_executable_handles_backend_requirements() -> io::Result<()> {
        use crate::test::{FixtureProvider, ModuleRenderer, fixture_repo};
        use gix::sec::Trust;

        for (reftable, fsmonitor, sparse) in [
            (false, true, false),
            (true, false, false),
            (false, false, true),
        ] {
            let repo_dir = fixture_repo(FixtureProvider::Git {
                reftable,
                bare: false,
            })?;
            if sparse {
                crate::modules::git_status::tests::make_sparse(repo_dir.path())?;
            }
            let mut context: Context = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .into();

            for (trust, expected) in [(Trust::Full, true), (Trust::Reduced, false)] {
                context.set_git_trust(trust);
                context
                    .git_repo
                    .get_mut()
                    .unwrap()
                    .as_mut()
                    .unwrap()
                    .fs_monitor_value_is_true = fsmonitor;
                assert_eq!(
                    context.get_git_repo().unwrap().use_git_executable(false),
                    Some(expected),
                    "reftable={reftable}, fsmonitor={fsmonitor}, sparse={sparse}, trust={trust:?}",
                );
            }
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn git_commands_require_full_trust_by_default() -> io::Result<()> {
        use crate::test::{COMMON_GIT_PROVIDERS, fixture_repo};
        use gix::sec::Trust;

        let repo_dir = fixture_repo(COMMON_GIT_PROVIDERS[0])?;
        let mut context: Context = crate::test::ModuleRenderer::new("git_status")
            .path(repo_dir.path())
            .into();

        for (trust, allowed) in [(Trust::Full, true), (Trust::Reduced, false)] {
            context.set_git_trust(trust);
            let output = context
                .get_git_repo()
                .unwrap()
                .exec_git(&context, ["rev-parse", "--is-inside-work-tree"]);
            if allowed {
                assert_eq!(output.unwrap().stdout.trim(), "true");
            } else {
                assert!(output.is_none());
            }
        }
        repo_dir.close()
    }

    #[test]
    fn git_commands_honor_explicit_required_trust() -> io::Result<()> {
        use crate::test::{COMMON_GIT_PROVIDERS, fixture_repo};
        use gix::sec::Trust;

        let repo_dir = fixture_repo(COMMON_GIT_PROVIDERS[0])?;
        let mut context: Context = crate::test::ModuleRenderer::new("git_status")
            .path(repo_dir.path())
            .into();

        for (trust, required, allowed) in [
            (Trust::Full, Trust::Full, true),
            (Trust::Full, Trust::Reduced, true),
            (Trust::Reduced, Trust::Reduced, true),
            (Trust::Reduced, Trust::Full, false),
        ] {
            context.set_git_trust(trust);
            let output = context
                .get_git_repo()
                .unwrap()
                .exec_git_with_required_trust(
                    &context,
                    required,
                    ["for-each-ref", "--format=%(refname)", "refs/heads/master"],
                );
            if allowed {
                assert_eq!(output.unwrap().stdout.trim(), "refs/heads/master");
            } else {
                assert!(output.is_none());
            }
        }
        repo_dir.close()
    }

    fn testdir(paths: &[&str]) -> Result<tempfile::TempDir, std::io::Error> {
        let dir = tempfile::tempdir()?;
        for path in paths {
            let p = dir.path().join(Path::new(path));
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::File::create(p)?.sync_all()?;
        }
        Ok(dir)
    }

    #[test]
    fn test_scan_dir_no_symlinks() -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(not(target_os = "windows"))]
        use std::os::unix::fs::{symlink as symlink_dir, symlink as symlink_file};
        #[cfg(target_os = "windows")]
        use std::os::windows::fs::{symlink_dir, symlink_file};

        let d = testdir(&["file"])?;
        fs::create_dir(d.path().join("folder"))?;

        symlink_dir(d.path().join("folder"), d.path().join("link_to_folder"))?;
        symlink_file(d.path().join("file"), d.path().join("link_to_file"))?;

        let dc_following_symlinks = DirContents::from_path(d.path(), true)?;

        assert!(
            ScanDir {
                dir_contents: &dc_following_symlinks,
                files: &["link_to_file"],
                extensions: &[],
                folders: &[],
            }
            .is_match()
        );

        assert!(
            ScanDir {
                dir_contents: &dc_following_symlinks,
                files: &[],
                extensions: &[],
                folders: &["link_to_folder"],
            }
            .is_match()
        );

        let dc_not_following_symlinks = DirContents::from_path(d.path(), false)?;

        assert!(
            ScanDir {
                dir_contents: &dc_not_following_symlinks,
                files: &["link_to_file"],
                extensions: &[],
                folders: &[],
            }
            .is_match()
        );

        assert!(
            !ScanDir {
                dir_contents: &dc_not_following_symlinks,
                files: &[],
                extensions: &[],
                folders: &["link_to_folder"],
            }
            .is_match()
        );

        Ok(())
    }

    #[test]
    fn test_scan_dir() -> Result<(), Box<dyn std::error::Error>> {
        let empty = testdir(&[])?;
        let follow_symlinks = true;
        let empty_dc = DirContents::from_path(empty.path(), follow_symlinks)?;

        assert!(
            !ScanDir {
                dir_contents: &empty_dc,
                files: &["package.json"],
                extensions: &["js"],
                folders: &["node_modules"],
            }
            .is_match()
        );
        empty.close()?;

        let rust = testdir(&["README.md", "Cargo.toml", "src/main.rs"])?;
        let rust_dc = DirContents::from_path(rust.path(), follow_symlinks)?;
        assert!(
            !ScanDir {
                dir_contents: &rust_dc,
                files: &["package.json"],
                extensions: &["js"],
                folders: &["node_modules"],
            }
            .is_match()
        );
        rust.close()?;

        let java = testdir(&["README.md", "src/com/test/Main.java", "pom.xml"])?;
        let java_dc = DirContents::from_path(java.path(), follow_symlinks)?;
        assert!(
            !ScanDir {
                dir_contents: &java_dc,
                files: &["package.json"],
                extensions: &["js"],
                folders: &["node_modules"],
            }
            .is_match()
        );
        java.close()?;

        let node = testdir(&["README.md", "node_modules/lodash/main.js", "package.json"])?;
        let node_dc = DirContents::from_path(node.path(), follow_symlinks)?;
        assert!(
            ScanDir {
                dir_contents: &node_dc,
                files: &["package.json"],
                extensions: &["js"],
                folders: &["node_modules"],
            }
            .is_match()
        );
        node.close()?;

        let tarballs = testdir(&["foo.tgz", "foo.tar.gz"])?;
        let tarballs_dc = DirContents::from_path(tarballs.path(), follow_symlinks)?;
        assert!(
            ScanDir {
                dir_contents: &tarballs_dc,
                files: &[],
                extensions: &["tar.gz"],
                folders: &[],
            }
            .is_match()
        );
        tarballs.close()?;

        let dont_match_ext = testdir(&["foo.js", "foo.ts"])?;
        let dont_match_ext_dc = DirContents::from_path(dont_match_ext.path(), follow_symlinks)?;
        assert!(
            !ScanDir {
                dir_contents: &dont_match_ext_dc,
                files: &[],
                extensions: &["js", "!notfound", "!ts"],
                folders: &[],
            }
            .is_match()
        );
        dont_match_ext.close()?;

        let dont_match_file = testdir(&["goodfile", "evilfile"])?;
        let dont_match_file_dc = DirContents::from_path(dont_match_file.path(), follow_symlinks)?;
        assert!(
            !ScanDir {
                dir_contents: &dont_match_file_dc,
                files: &["goodfile", "!notfound", "!evilfile"],
                extensions: &[],
                folders: &[],
            }
            .is_match()
        );
        dont_match_file.close()?;

        let dont_match_folder = testdir(&["gooddir/somefile", "evildir/somefile"])?;
        let dont_match_folder_dc =
            DirContents::from_path(dont_match_folder.path(), follow_symlinks)?;
        assert!(
            !ScanDir {
                dir_contents: &dont_match_folder_dc,
                files: &[],
                extensions: &[],
                folders: &["gooddir", "!notfound", "!evildir"],
            }
            .is_match()
        );
        dont_match_folder.close()?;

        Ok(())
    }

    #[test]
    fn test_scan_dir_open_error() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let err = DirContents::from_path(&dir.path().join("missing"), true).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        dir.close()
    }

    #[test]
    fn test_scan_dir_drains_queued_entries() -> io::Result<()> {
        let (tx, rx) = mpsc::channel();
        for (name, is_dir) in [("README.md", false), ("Cargo.toml", false), ("src", true)] {
            tx.send(Ok(DirScanMessage::Entry(name.into(), is_dir)))
                .unwrap();
        }

        tx.send(Ok(DirScanMessage::Finished)).unwrap();
        let contents = DirContents::from_entries(rx, Instant::now(), Some(Duration::ZERO), true)?;
        assert!(contents.complete);
        assert!(contents.has_file("README.md"));
        assert!(contents.has_file("Cargo.toml"));
        assert!(contents.has_folder("src"));
        drop(tx);
        Ok(())
    }

    #[test]
    fn test_scan_dir_disconnected_worker() {
        let (tx, rx) = mpsc::channel();
        drop(tx);
        let contents = DirContents::from_entries(rx, Instant::now(), None, true).unwrap();
        assert!(!contents.complete);
    }

    #[test]
    fn test_scan_dir_stalled_sender() {
        let (tx, rx) = mpsc::channel();

        let contents =
            DirContents::from_entries(rx, Instant::now(), Some(Duration::ZERO), true).unwrap();
        assert!(contents.files.is_empty());
        assert!(!contents.complete);
        drop(tx);
    }

    #[test]
    fn test_scan_ancestors_lazily_initializes_dir_contents_only_for_current_dir() -> io::Result<()>
    {
        let root = testdir(&["root-marker", "sub/child-marker"])?;
        let sub = dunce::canonicalize(root.path().join("sub"))?;
        let context = Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            sub.clone(),
            sub.clone(),
            Env::default(),
        );

        assert!(context.dir_contents.get().is_none());

        // Scanning from a different directory must not initialize or reuse current_dir's cache.
        let found = context
            .begin_ancestor_scan_from(root.path())
            .set_files(&["root-marker"])
            .scan();
        assert_eq!(found, Some(root.path().to_path_buf()));
        assert!(context.dir_contents.get().is_none());

        // Scanning from current_dir lazily populates and reuses dir_contents.
        let found = context
            .begin_ancestor_scan()
            .set_files(&["child-marker"])
            .scan();
        assert_eq!(found, Some(sub));
        assert!(context.dir_contents.get().is_some());
        assert!(
            context
                .dir_contents
                .get()
                .unwrap()
                .as_ref()
                .unwrap()
                .complete
        );

        root.close()
    }

    #[test]
    fn test_scan_ancestors_follows_symlinks_when_disabled_in_dir_contents() -> io::Result<()> {
        #[cfg(not(target_os = "windows"))]
        use std::os::unix::fs::{symlink as symlink_dir, symlink as symlink_file};
        #[cfg(target_os = "windows")]
        use std::os::windows::fs::{symlink_dir, symlink_file};

        let root = testdir(&["target-file"])?;
        let root_path = dunce::canonicalize(root.path())?;
        fs::create_dir(root_path.join("target-dir"))?;
        let sub = root_path.join("sub");
        fs::create_dir(&sub)?;

        // Symlinks in both ancestor (root) and current_dir (sub)
        symlink_file(root_path.join("target-file"), root_path.join("link-file"))?;
        symlink_dir(root_path.join("target-dir"), root_path.join("link-dir"))?;
        symlink_file(root_path.join("target-file"), sub.join("cwd-link-file"))?;
        symlink_dir(root_path.join("target-dir"), sub.join("cwd-link-dir"))?;

        let ctx_no_follow = Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            sub.clone(),
            sub.clone(),
            Env::default(),
        )
        .set_config(toml::toml! { follow_symlinks = false });

        // DirContents stores cwd-link-dir as a file entry because it did not follow symlinks,
        // yet ScanAncestors still resolves both symlinked files and folders.
        assert!(!ctx_no_follow.dir_contents().unwrap().follow_symlinks);
        assert!(
            ctx_no_follow
                .dir_contents()
                .unwrap()
                .has_file("cwd-link-dir")
        );
        assert!(
            !ctx_no_follow
                .dir_contents()
                .unwrap()
                .has_folder("cwd-link-dir")
        );

        assert_eq!(
            ctx_no_follow
                .begin_ancestor_scan()
                .set_files(&["cwd-link-file"])
                .scan(),
            Some(sub.clone())
        );
        assert_eq!(
            ctx_no_follow
                .begin_ancestor_scan()
                .set_folders(&["cwd-link-dir"])
                .scan(),
            Some(sub)
        );
        assert_eq!(
            ctx_no_follow
                .begin_ancestor_scan()
                .set_files(&["link-file"])
                .scan(),
            Some(root_path.clone())
        );
        assert_eq!(
            ctx_no_follow
                .begin_ancestor_scan()
                .set_folders(&["link-dir"])
                .scan(),
            Some(root_path)
        );

        root.close()
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn test_scan_ancestors_rejects_broken_symlink_in_dir_contents() -> io::Result<()> {
        use std::os::unix::fs::symlink;

        let root = testdir(&[])?;
        let root_path = dunce::canonicalize(root.path())?;
        symlink(root_path.join("does-not-exist"), root_path.join("marker"))?;

        let context = Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            root_path.clone(),
            root_path.clone(),
            Env::default(),
        );

        // DirContents records the broken symlink as a file name,
        // but ScanAncestors must verify is_file_entry and reject it.
        assert!(context.dir_contents().unwrap().has_file("marker"));
        assert_eq!(
            context.begin_ancestor_scan().set_files(&["marker"]).scan(),
            None
        );

        root.close()
    }

    #[test]
    fn test_scan_ancestors_incomplete_dir_contents_fallback() -> io::Result<()> {
        let root = testdir(&["cached", "missed"])?;
        let root_path = dunce::canonicalize(root.path())?;

        let (tx, rx) = mpsc::channel();
        tx.send(Ok(DirScanMessage::EntryFailed)).unwrap();
        tx.send(Ok(DirScanMessage::Entry("cached".into(), false)))
            .unwrap();
        tx.send(Ok(DirScanMessage::Finished)).unwrap();
        let partial = DirContents::from_entries(rx, Instant::now(), None, true)?;
        assert!(!partial.complete);

        let scanner = ScanAncestors {
            path: &root_path,
            dir_contents: Some(&partial),
            files: &["cached"],
            folders: &[],
        };
        assert_eq!(scanner.scan(), Some(root_path.clone()));

        let scanner_miss = ScanAncestors {
            path: &root_path,
            dir_contents: Some(&partial),
            files: &["missed"],
            folders: &[],
        };
        assert_eq!(scanner_miss.scan(), Some(root_path));

        root.close()
    }

    #[test]
    fn test_scan_ancestors_matches_multi_component_marker_with_complete_cache() -> io::Result<()> {
        let root = testdir(&["gradle/wrapper/gradle-wrapper.properties"])?;
        let root_path = dunce::canonicalize(root.path())?;
        let context = Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            root_path.clone(),
            root_path.clone(),
            Env::default(),
        );

        assert!(context.dir_contents().unwrap().complete);
        assert_eq!(
            context
                .begin_ancestor_scan()
                .set_files(&["gradle/wrapper/gradle-wrapper.properties"])
                .scan(),
            Some(root_path)
        );

        root.close()
    }

    #[test]
    fn context_constructor_should_canonicalize_current_dir() -> io::Result<()> {
        #[cfg(not(windows))]
        use std::os::unix::fs::symlink as symlink_dir;
        #[cfg(windows)]
        use std::os::windows::fs::symlink_dir;

        let tmp_dir = tempfile::TempDir::new()?;
        let path = tmp_dir.path().join("a/xxx/yyy");
        fs::create_dir_all(path)?;

        // Set up a mock symlink
        let path_actual = tmp_dir.path().join("a/xxx");
        let path_symlink = tmp_dir.path().join("a/symlink");
        symlink_dir(&path_actual, &path_symlink).expect("create symlink");

        // Mock navigation into the symlink path
        let test_path = path_symlink.join("yyy");
        let context = Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            test_path.clone(),
            test_path.clone(),
            Env::default(),
        );

        assert_ne!(context.current_dir, context.logical_dir);

        let expected_current_dir =
            dunce::canonicalize(path_actual.join("yyy")).expect("canonicalize");
        assert_eq!(expected_current_dir, context.current_dir);

        let expected_logical_dir = test_path;
        assert_eq!(expected_logical_dir, context.logical_dir);

        tmp_dir.close()
    }

    #[test]
    fn context_constructor_should_fail_gracefully_when_canonicalization_fails() {
        // Mock navigation to a directory which does not exist on disk
        let test_path = Path::new("/path_which_does_not_exist").to_path_buf();
        let context = Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            test_path.clone(),
            test_path.clone(),
            Env::default(),
        );

        let expected_current_dir = &test_path;
        assert_eq!(expected_current_dir, &context.current_dir);

        let expected_logical_dir = &test_path;
        assert_eq!(expected_logical_dir, &context.logical_dir);
    }

    #[test]
    fn context_constructor_should_fall_back_to_tilde_replacement_when_canonicalization_fails() {
        use utils::home_dir;

        // Mock navigation to a directory which does not exist on disk
        let test_path = Path::new("~/path_which_does_not_exist").to_path_buf();
        let context = Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            test_path.clone(),
            test_path.clone(),
            Env::default(),
        );

        let expected_current_dir = home_dir()
            .expect("home_dir")
            .join("path_which_does_not_exist");
        assert_eq!(expected_current_dir, context.current_dir);

        let expected_logical_dir = test_path;
        assert_eq!(expected_logical_dir, context.logical_dir);
    }

    #[test]
    fn set_config_method_overwrites_constructor() {
        let context = default_context();
        let mod_context = default_context().set_config(toml::toml! {
            add_newline = true
        });

        assert_ne!(context.config.config, mod_context.config.config);
    }

    #[test]
    fn unit_test_configuration_requires_an_explicit_config_or_home() {
        let mut environment = Env::default();
        assert_eq!(None, super::get_config_path_os(&environment));

        environment.insert("HOME", "/test-home".to_owned());
        assert_eq!(
            Some(
                PathBuf::from("/test-home")
                    .join(".config")
                    .join("starship.toml")
                    .into_os_string()
            ),
            super::get_config_path_os(&environment),
        );

        environment.insert("STARSHIP_CONFIG", "/explicit/starship.toml".to_owned());
        assert_eq!(
            Some(PathBuf::from("/explicit/starship.toml").into_os_string()),
            super::get_config_path_os(&environment),
        );
    }

    #[cfg(windows)]
    #[test]
    fn strip_extended_path_prefix() {
        let test_path = Path::new(r"\\?\C:\").to_path_buf();
        let context = Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            test_path.clone(),
            test_path,
            Default::default(),
        );

        let expected_path = Path::new(r"C:\");

        assert_eq!(&context.current_dir, expected_path);
    }
}
