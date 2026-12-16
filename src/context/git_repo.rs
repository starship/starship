use std::ffi::OsStr;
use std::fmt::Debug;
use std::path::PathBuf;
use std::time::Duration;

use gix::{Repository, ThreadSafeRepository, state as git_state};

use crate::utils::{CommandOutput, create_command, exec_timeout};
use gix::sec::Trust as TrustLevel;

use super::Context;

pub struct GitRepo {
    pub repo: ThreadSafeRepository,

    /// If `current_dir` is a git repository or is contained within one,
    /// this is the short name of the current branch name of that repo,
    /// i.e. `main`.
    pub branch: Option<String>,

    /// If `current_dir` is a git repository or is contained within one,
    /// this is the path to the root of that repo.
    pub workdir: Option<PathBuf>,

    /// The path of the repository's `.git` directory.
    pub path: PathBuf,

    /// State
    pub state: Option<git_state::InProgress>,

    /// Remote repository
    pub remote: Option<GitRemote>,

    /// Contains `true` if the value of `core.fsmonitor` is set to `true`.
    /// If not `true`, `fsmonitor` is explicitly disabled in git commands.
    pub(crate) fs_monitor_value_is_true: bool,

    /// The trust level of the repository's `.git` directory.
    pub trust: TrustLevel,
}

/// Remote repository
pub struct GitRemote {
    pub branch: Option<String>,
    pub name: Option<String>,
}

impl GitRepo {
    /// Opens the associated git repository.
    pub fn open(&self) -> Repository {
        self.repo.to_thread_local()
    }

    pub(crate) fn uses_reftables(&self) -> bool {
        self.open()
            .config_snapshot()
            .string("extensions.refstorage")
            .is_some_and(|kind| kind == "reftable")
    }

    pub(crate) fn index_for_status(&self) -> gix::Result<gix::worktree::Index> {
        index_for_status(self.open())
    }

    /// Select the Git executable for status and metrics only in fully trusted repositories.
    pub(crate) fn use_git_executable(&self, enabled: bool) -> Option<bool> {
        // TODO: remove the sparse-index fallback once gitoxide supports tree-index comparisons.
        let use_git = enabled || self.uses_reftables() || self.index_for_status().ok()?.is_sparse();
        if use_git && self.trust != TrustLevel::Full {
            log::info!(
                "Not using the Git executable for status or metrics because repository trust is reduced."
            );
            return Some(false);
        }
        Some(use_git)
    }

    /// Wrapper to execute external git commands.
    /// Handles adding the appropriate `--git-dir` and `--work-tree` flags to the command.
    /// Also handles additional features required for security, such as disabling `fsmonitor`.
    /// Requires full repository trust.
    /// At this time, mocking is not supported.
    pub fn exec_git<T: AsRef<OsStr> + Debug>(
        &self,
        context: &Context,
        git_args: impl IntoIterator<Item = T>,
    ) -> Option<CommandOutput> {
        self.exec_git_with_required_trust(context, TrustLevel::Full, git_args)
    }

    /// Execute a Git command only if the repository meets the required trust level.
    /// Callers allowing reduced trust must ensure the command and its arguments cannot
    /// execute repository-configured external commands (such as filters or hooks).
    pub fn exec_git_with_required_trust<T: AsRef<OsStr> + Debug>(
        &self,
        context: &Context,
        minimum_trust: TrustLevel,
        git_args: impl IntoIterator<Item = T>,
    ) -> Option<CommandOutput> {
        let repo_trust = self.trust;
        if minimum_trust > repo_trust {
            log::warn!(
                "Not executing git command because the minimum trust level {minimum_trust:?} is greater than the repository trust level {repo_trust:?}."
            );
            return None;
        }

        let mut command = create_command("git").ok()?;

        // A value of `true` should not execute external commands.
        let fsm_config_value = if self.fs_monitor_value_is_true {
            "core.fsmonitor=true"
        } else {
            "core.fsmonitor="
        };

        // Block all transports even on Git versions that ignore GIT_NO_LAZY_FETCH.
        command
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_ALLOW_PROTOCOL", "")
            .args([
                OsStr::new("-C"),
                context.current_dir.as_os_str(),
                OsStr::new("--git-dir"),
                self.path.as_os_str(),
                OsStr::new("-c"),
                OsStr::new(fsm_config_value),
            ]);

        // Bare repositories might not have a workdir, so we need to check for that.
        if let Some(wt) = self.workdir.as_ref() {
            command.args([OsStr::new("--work-tree"), wt.as_os_str()]);
        }

        command.args(git_args);
        log::trace!("Executing git command: {command:?}");

        exec_timeout(
            &mut command,
            Duration::from_millis(context.root_config.command_timeout),
        )
    }
}

/// Load the shared index using Gitoxide's status checksum policy.
pub fn index_for_status(mut repo: Repository) -> gix::Result<gix::worktree::Index> {
    let mut config = repo.config_snapshot_mut();
    // Limit the override to this read. Status writeback uses the original configuration.
    config.append_config(["index.skipHash=true"], gix::config::Source::Api)?;
    config.commit()?.index_or_empty()
}
