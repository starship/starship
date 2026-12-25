use super::utils::format;
use super::{Context, Module, ModuleConfig};
use crate::configs::git_status::GitStatusConfig;
use crate::formatter::StringFormatter;
use crate::segment::Segment;
use crate::{context, num_configured_starship_threads, num_rayon_threads};
use gix::bstr::ByteSlice;
use gix::status::Submodule;
use regex::Regex;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

const ALL_STATUS_FORMAT: &str =
    "$conflicted$stashed$deleted$renamed$modified$typechanged$staged$untracked";

/// Creates a module with the Git branch in the current directory
///
/// Will display the branch name if the current directory is a git repo
/// By default, the following symbols will be used to represent the repo's status:
///   - `=` – This branch has merge conflicts
///   - `⇡` – This branch is ahead of the branch being tracked
///   - `⇣` – This branch is behind of the branch being tracked
///   - `⇕` – This branch has diverged from the branch being tracked
///   - `` – This branch is up-to-date with the branch being tracked
///   - `?` — There are untracked files in the working directory
///   - `$` — A stash exists for the local repository
///   - `!` — There are file modifications in the working directory
///   - `+` — A new file has been added to the staging area
///   - `»` — A renamed file has been added to the staging area
///   - `✘` — A file's deletion has been added to the staging area
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("git_status");
    let config: GitStatusConfig = GitStatusConfig::try_load(module.config);

    // Return None if not in git repository
    let repo = context.get_git_repo().ok()?;

    if repo.open().workdir().is_none() {
        log::debug!("This is a bare repository, git_status is not applicable");
        return None;
    }

    if let Some(git_status) = git_status_wsl(context, &config) {
        if git_status.is_empty() {
            return None;
        }
        module.set_segments(Segment::verbatim(None, git_status));
        return Some(module);
    }

    let info = GitStatusInfo::load(context, repo, config.clone());

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_meta(|variable, _| match variable {
                "all_status" => Some(ALL_STATUS_FORMAT),
                _ => None,
            })
            .map_style(|variable: &str| match variable {
                "style" => Some(Ok(config.style)),
                _ => None,
            })
            .map_variables_to_segments(|variable: &str| {
                let segments = match variable {
                    "stashed" => info.get_stashed().and_then(|count| {
                        format::count(config.stashed, "git_status.stashed", context, count)
                    }),
                    "ahead_behind" => info.get_ahead_behind().and_then(|(ahead, behind)| {
                        let (ahead, behind) = (ahead?, behind?);
                        if ahead > 0 && behind > 0 {
                            format::text(
                                config.diverged,
                                "git_status.diverged",
                                context,
                                |variable| match variable {
                                    "ahead_count" => Some(ahead.to_string()),
                                    "behind_count" => Some(behind.to_string()),
                                    _ => None,
                                },
                            )
                        } else if ahead > 0 && behind == 0 {
                            format::count(config.ahead, "git_status.ahead", context, ahead)
                        } else if behind > 0 && ahead == 0 {
                            format::count(config.behind, "git_status.behind", context, behind)
                        } else {
                            format::symbol(config.up_to_date, "git_status.up_to_date", context)
                        }
                    }),
                    "conflicted" => info.get_conflicted().and_then(|count| {
                        format::count(config.conflicted, "git_status.conflicted", context, count)
                    }),
                    "deleted" => info.get_deleted().and_then(|count| {
                        format::count(config.deleted, "git_status.deleted", context, count)
                    }),
                    "renamed" => info.get_renamed().and_then(|count| {
                        format::count(config.renamed, "git_status.renamed", context, count)
                    }),
                    "modified" => info.get_modified().and_then(|count| {
                        format::count(config.modified, "git_status.modified", context, count)
                    }),
                    "staged" => info.get_staged().and_then(|count| {
                        format::count(config.staged, "git_status.staged", context, count)
                    }),
                    "untracked" => info.get_untracked().and_then(|count| {
                        format::count(config.untracked, "git_status.untracked", context, count)
                    }),
                    "typechanged" => info.get_typechanged().and_then(|count| {
                        format::count(config.typechanged, "git_status.typechanged", context, count)
                    }),
                    "worktree_added" => info.get_worktree_added().and_then(|count| {
                        format::count(
                            config.worktree_added,
                            "git_status.worktree_added",
                            context,
                            count,
                        )
                    }),
                    "worktree_deleted" => info.get_worktree_deleted().and_then(|count| {
                        format::count(
                            config.worktree_deleted,
                            "git_status.worktree_deleted",
                            context,
                            count,
                        )
                    }),
                    "worktree_modified" => info.get_worktree_modified().and_then(|count| {
                        format::count(
                            config.worktree_modified,
                            "git_status.worktree_modified",
                            context,
                            count,
                        )
                    }),
                    "worktree_typechanged" => info.get_worktree_typechanged().and_then(|count| {
                        format::count(
                            config.worktree_typechanged,
                            "git_status.worktree_typechanged",
                            context,
                            count,
                        )
                    }),
                    "index_added" => info.get_index_added().and_then(|count| {
                        format::count(config.index_added, "git_status.index_added", context, count)
                    }),
                    "index_deleted" => info.get_index_deleted().and_then(|count| {
                        format::count(
                            config.index_deleted,
                            "git_status.index_deleted",
                            context,
                            count,
                        )
                    }),
                    "index_modified" => info.get_index_modified().and_then(|count| {
                        format::count(
                            config.index_modified,
                            "git_status.index_modified",
                            context,
                            count,
                        )
                    }),
                    "index_typechanged" => info.get_index_typechanged().and_then(|count| {
                        format::count(
                            config.index_typechanged,
                            "git_status.index_typechanged",
                            context,
                            count,
                        )
                    }),
                    _ => None,
                };
                segments.map(Ok)
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => {
            if segments.is_empty() {
                return None;
            }
            segments
        }
        Err(error) => {
            log::warn!("Error in module `git_status`:\n{error}");
            return None;
        }
    });

    Some(module)
}

struct GitStatusInfo<'a> {
    context: &'a Context<'a>,
    repo: &'a context::GitRepo,
    config: GitStatusConfig<'a>,
    repo_status: OnceLock<Option<Arc<RepoStatus>>>,
    stashed_count: OnceLock<Option<usize>>,
}

impl<'a> GitStatusInfo<'a> {
    pub const fn load(
        context: &'a Context,
        repo: &'a context::GitRepo,
        config: GitStatusConfig<'a>,
    ) -> Self {
        Self {
            context,
            repo,
            config,
            repo_status: OnceLock::new(),
            stashed_count: OnceLock::new(),
        }
    }

    pub fn get_ahead_behind(&self) -> Option<(Option<usize>, Option<usize>)> {
        self.get_repo_status().map(|data| (data.ahead, data.behind))
    }

    pub fn get_repo_status(&self) -> Option<&RepoStatus> {
        self.repo_status
            .get_or_init(|| {
                get_static_repo_status(self.context, self.repo, &self.config).or_else(|| {
                    log::debug!("get_repo_status: git status execution failed");
                    None
                })
            })
            .as_deref()
    }

    pub fn get_stashed(&self) -> &Option<usize> {
        self.stashed_count.get_or_init(|| {
            get_stashed_count(self.repo).or_else(|| {
                log::debug!("get_stashed_count: git stash execution failed");
                None
            })
        })
    }

    pub fn get_conflicted(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.conflicted)
    }

    pub fn get_deleted(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.deleted)
    }

    pub fn get_renamed(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.renamed)
    }

    pub fn get_modified(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.modified)
    }

    pub fn get_staged(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.staged)
    }

    pub fn get_untracked(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.untracked)
    }

    pub fn get_typechanged(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.typechanged)
    }

    pub fn get_worktree_added(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.worktree_added)
    }

    pub fn get_worktree_deleted(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.worktree_deleted)
    }

    pub fn get_worktree_modified(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.worktree_modified)
    }

    pub fn get_worktree_typechanged(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.worktree_typechanged)
    }

    pub fn get_index_added(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.index_added)
    }

    pub fn get_index_deleted(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.index_deleted)
    }

    pub fn get_index_modified(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.index_modified)
    }

    pub fn get_index_typechanged(&self) -> Option<usize> {
        self.get_repo_status().map(|data| data.index_typechanged)
    }
}

/// Return a globally shared version the repository status so it can be reused.
/// It's shared so those who received a copy can keep it, even if the next call uses a different
/// path so the cache is trashed.
///
/// The trashing is only expected when tests run though, as otherwise one path is used with a variety of modules.
pub fn get_static_repo_status(
    context: &Context,
    repo: &context::GitRepo,
    config: &GitStatusConfig,
) -> Option<Arc<RepoStatus>> {
    static REPO_STATUS: parking_lot::Mutex<Option<(Arc<RepoStatus>, PathBuf)>> =
        parking_lot::Mutex::new(None);
    let mut status = REPO_STATUS.lock();
    let needs_update = status
        .as_ref()
        .is_none_or(|(_status, status_path)| status_path != &context.current_dir);
    if needs_update {
        *status = get_repo_status(context, repo, config)
            .map(|status| (Arc::new(status), context.current_dir.clone()));
    }
    status.as_ref().map(|(status, _)| Arc::clone(status))
}

/// Gets the number of files in various git states (staged, modified, deleted, etc...)
fn get_repo_status(
    context: &Context,
    repo: &context::GitRepo,
    config: &GitStatusConfig,
) -> Option<RepoStatus> {
    log::debug!("New repo status created");

    let mut repo_status = RepoStatus::default();
    let has_untracked = !config.untracked.is_empty();
    let has_branch_status = !config.ahead.is_empty()
        || !config.behind.is_empty()
        || !config.up_to_date.is_empty()
        || !config.diverged.is_empty();
    if repo.use_git_executable(config.use_git_executable)? {
        let mut args = vec!["status", "--porcelain=2"];

        // for performance reasons, only pass flags if necessary...
        if has_branch_status {
            args.push("--branch");
        }

        // ... and add flags that omit information the user doesn't want
        if !has_untracked {
            args.push("--untracked-files=no");
        }
        if config.ignore_submodules {
            args.push("--ignore-submodules=dirty");
        } else if !has_untracked {
            args.push("--ignore-submodules=untracked");
        }

        let status_output = repo.exec_git(context, &args)?;
        let statuses = status_output.stdout.lines();

        statuses.for_each(|status| {
            if status.starts_with("# branch.ab ") {
                repo_status.set_ahead_behind(status);
            } else if !status.starts_with('#') {
                repo_status.add(status);
            }
        });
    } else if repo.uses_reftables() {
        // Gitoxide cannot read reftable refs, and `git status` requires full trust.
        // In reduced-trust repositories, show only the upstream counts from a read-only query.
        if has_branch_status {
            (repo_status.ahead, repo_status.behind) = ahead_behind_from_git(context, repo).unzip();
        }
    } else {
        let gix_repo = repo.open();
        let git_config = gix_repo.config_snapshot();
        let abort_after = std::time::Duration::from_millis(context.root_config.command_timeout);
        // A zero budget has already expired; skip the timer thread so the walk cannot publish a
        // partial result before the flag is observed.
        let is_interrupted = Arc::new(AtomicBool::new(abort_after.is_zero()));
        if !abort_after.is_zero() {
            std::thread::Builder::new()
                .name("starship timer".into())
                .stack_size(256 * 1024)
                .spawn({
                    let is_interrupted = is_interrupted.clone();
                    move || {
                        std::thread::sleep(abort_after);
                        is_interrupted.store(true, std::sync::atomic::Ordering::SeqCst);
                    }
                })
                .expect("should be able to spawn timer thread");
        }
        // We don't show details in submodules.
        // Precedence matches Git: an explicit Starship override, then the no-untracked
        // optimization, otherwise `diff.ignoreSubmodules` via gitoxide's configured mode.
        let check_dirty = true;
        let status = gix_repo
            .status(gix::progress::Discard)
            .ok()?
            .index_worktree_submodules(if config.ignore_submodules {
                Submodule::Given {
                    ignore: gix::submodule::config::Ignore::Dirty,
                    check_dirty,
                }
            } else if !has_untracked {
                Submodule::Given {
                    ignore: gix::submodule::config::Ignore::Untracked,
                    check_dirty,
                }
            } else {
                Submodule::AsConfigured { check_dirty }
            })
            .index_worktree_options_mut(|opts| {
                opts.thread_limit = if cfg!(target_os = "macos") {
                    num_configured_starship_threads()
                } else {
                    Some(num_rayon_threads())
                };
                if config.untracked.is_empty() {
                    // Skip the directory walk when untracked paths are not displayed.
                    opts.dirwalk_options.take();
                } else if let Some(opts) = opts.dirwalk_options.as_mut() {
                    // Collapse pure untracked directories the way `git status` does.
                    // A directory that also contains tracked changes is left expanded, so each
                    // untracked path stays visible next to those other statuses.
                    opts.set_emit_untracked(gix::dir::walk::EmissionMode::CollapseDirectory)
                        .set_emit_ignored(None)
                        .set_emit_pruned(false)
                        .set_emit_empty_directories(false);
                }
            })
            .tree_index_track_renames(if config.renamed.is_empty() {
                gix::status::tree_index::TrackRenames::Disabled
            } else {
                gix::status::tree_index::TrackRenames::Given(sanitize_rename_tracking(
                    // Get configured diff-rename configuration, or use default settings.
                    gix::diff::new_rewrites(&git_config, true)
                        .unwrap_or_default()
                        .0
                        .unwrap_or_default(),
                ))
            })
            .should_interrupt_owned(is_interrupted.clone());

        // This will start the status machinery, collecting status items in the background.
        // Thus, we can do some work in this thread without blocking, before starting to count status items.
        let status = status.into_iter(None).ok()?;

        if has_branch_status && let Some((ahead, behind)) = ahead_behind(&gix_repo) {
            repo_status.ahead = Some(ahead);
            repo_status.behind = Some(behind);
        }

        let changes = status.collect::<Result<Vec<_>, _>>();
        // An interrupted walk is partial, and publishing it could look like a clean repository.
        if is_interrupted.load(std::sync::atomic::Ordering::Relaxed) {
            log::warn!("Executing command \"gitoxide\" timed out.");
            log::warn!(
                "You can set command_timeout in your config to a higher value to allow longer-running commands to keep executing."
            );
            return None;
        }

        // Keep them for potential reuse by `git_metrics`
        repo_status.changes = changes.ok()?;
        for change in &repo_status.changes {
            use gix::status;
            match change {
                status::Item::TreeIndex(change) => {
                    use gix::diff::index::Change;
                    match change {
                        Change::Addition { .. } => {
                            repo_status.staged += 1;
                            repo_status.index_added += 1;
                        }
                        Change::Deletion { .. } => {
                            repo_status.deleted += 1;
                            repo_status.index_deleted += 1;
                        }
                        Change::Modification {
                            previous_entry_mode,
                            entry_mode,
                            ..
                        } => {
                            repo_status.staged += 1;
                            if previous_entry_mode == entry_mode {
                                repo_status.index_modified += 1;
                            } else {
                                repo_status.index_typechanged += 1;
                            }
                        }
                        Change::Rewrite { .. } => {
                            repo_status.renamed += 1;
                        }
                    }
                }
                status::Item::IndexWorktree(change) => {
                    use gix::status::index_worktree::Item;
                    use gix::status::plumbing::index_as_worktree::{Change, EntryStatus};
                    match change {
                        Item::Modification {
                            status: EntryStatus::Conflict { .. },
                            ..
                        } => {
                            repo_status.conflicted += 1;
                        }
                        Item::Modification {
                            status: EntryStatus::Change(Change::Removed),
                            ..
                        } => {
                            repo_status.deleted += 1;
                            repo_status.worktree_deleted += 1
                        }
                        Item::Modification {
                            status: EntryStatus::IntentToAdd,
                            ..
                        } => {
                            repo_status.modified += 1;
                            repo_status.worktree_added += 1
                        }
                        Item::Modification {
                            status:
                                EntryStatus::Change(
                                    Change::Modification { .. } | Change::SubmoduleModification(_),
                                ),
                            ..
                        } => {
                            repo_status.modified += 1;
                            repo_status.worktree_modified += 1
                        }
                        Item::Modification {
                            status: EntryStatus::Change(Change::Type { .. }),
                            ..
                        } => {
                            repo_status.typechanged += 1;
                            repo_status.worktree_typechanged += 1
                        }
                        Item::DirectoryContents {
                            entry:
                                gix::dir::Entry {
                                    status: gix::dir::entry::Status::Untracked,
                                    ..
                                },
                            ..
                        } => {
                            repo_status.untracked += 1;
                        }
                        Item::Rewrite { .. } => {
                            unreachable!(
                                "this kind of rename tracking isn't enabled by default and specific to gitoxide"
                            )
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    Some(repo_status)
}

fn ahead_behind_from_git(context: &Context, repo: &context::GitRepo) -> Option<(usize, usize)> {
    // This ref query does not run worktree filters or hooks.
    let output = repo.exec_git_with_required_trust(
        context,
        gix::sec::Trust::Reduced,
        [
            "rev-list",
            "--left-right",
            "--count",
            "HEAD...@{upstream}",
            "--",
        ],
    )?;
    let (ahead, behind) = output.stdout.trim().split_once('\t')?;
    Some((ahead.parse().ok()?, behind.parse().ok()?))
}

/// Returns `(ahead, behind)` for the checked-out branch using only local refs and objects.
/// Each count is the number of commits reachable from one tip but not from the other.
///
/// The first `branch.<name>.merge` ref is used directly when `branch.<name>.remote` is `.`.
/// Otherwise, `remote.<name>.fetch` refspecs map it to a local tracking ref without fetching.
///
/// Read these keys directly because [`gix::Repository::branch_remote_tracking_ref_name`]
/// filters out reduced-trust repository config, doesn't special-case `.`, and constructs
/// a `Remote` that can fail on unrelated settings such as an invalid push URL. The keys
/// read here only select local refs; no remote connection or command is needed.
///
/// Returns `None` if HEAD is detached or unborn, the upstream cannot be resolved, or the
/// commit counts cannot be computed. For reftable repositories, use [`ahead_behind_from_git`].
// TODO(gix): replace this with nicer APIs in next release
fn ahead_behind(repo: &gix::Repository) -> Option<(usize, usize)> {
    use gix::refspec::{MatchGroup, match_group::Item, parse, parse::Operation};

    let mut branch = repo.head_ref().ok()??;
    let config = repo.config_snapshot();
    let config = config.plumbing();
    let branch_name = branch.name().shorten();
    let remote = config.string_by("branch", branch_name, "remote")?;
    let merge = config.strings_by("branch", branch_name, "merge")?;
    let upstream = if remote == "." {
        merge.into_iter().next()?
    } else {
        let fetch_specs = config.strings_by("remote", remote, "fetch")?;
        MatchGroup {
            specs: fetch_specs
                .iter()
                .map(|spec| parse(spec.as_bstr(), Operation::Fetch))
                .collect::<Result<Vec<_>, _>>()
                .ok()?
                .into_iter()
                .filter(|spec| spec.source().is_some() && spec.destination().is_some())
                .collect(),
        }
        .match_lhs(std::iter::once(Item {
            full_ref_name: merge.first()?.as_bstr(),
            target: None,
            object: None,
        }))
        .mappings
        .into_iter()
        .filter(|mapping| mapping.item_index.is_some())
        .find_map(|mapping| mapping.rhs)?
        .into_owned()
    };
    let mut upstream = repo.try_find_reference(upstream.as_bstr()).ok()??;
    let counts = repo
        .ahead_behind_counts(branch.peel_to_id().ok()?, upstream.peel_to_id().ok()?)
        .ok()?;
    Some((counts.ahead, counts.behind))
}

const fn sanitize_rename_tracking(mut config: gix::diff::Rewrites) -> gix::diff::Rewrites {
    config.limit = 100;
    config
}

fn get_stashed_count(repo: &context::GitRepo) -> Option<usize> {
    let repo = repo.open();
    let reference = match repo.try_find_reference("refs/stash") {
        // Only proceed if the found reference has the expected name (not tags/refs/stash etc.)
        Ok(Some(reference)) if reference.name().as_bstr() == b"refs/stash".as_slice() => reference,
        // No stash reference found
        Ok(_) => return Some(0),
        Err(err) => {
            log::debug!("Error finding stash reference: {err}");
            return None;
        }
    };

    match reference.log_iter().all() {
        Ok(Some(log)) => Some(log.count()),
        Ok(None) => {
            log::debug!("No reflog found for stash");
            Some(0)
        }
        Err(err) => {
            log::debug!("Error getting stash log: {err}");
            None
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct RepoStatus {
    ahead: Option<usize>,
    behind: Option<usize>,
    pub(crate) changes: Vec<gix::status::Item>,
    conflicted: usize,
    deleted: usize,
    renamed: usize,
    modified: usize,
    staged: usize,
    typechanged: usize,
    untracked: usize,
    worktree_added: usize,
    worktree_deleted: usize,
    worktree_modified: usize,
    worktree_typechanged: usize,
    index_added: usize,
    index_deleted: usize,
    index_modified: usize,
    index_typechanged: usize,
}

impl RepoStatus {
    fn is_index_typechanged(short_status: &str) -> bool {
        short_status.starts_with('T')
    }

    fn is_worktree_typechanged(short_status: &str) -> bool {
        short_status.ends_with('T')
    }

    fn is_index_deleted(short_status: &str) -> bool {
        short_status.starts_with('D')
    }

    fn is_worktree_deleted(short_status: &str) -> bool {
        short_status.ends_with('D')
    }

    fn is_index_added(short_status: &str) -> bool {
        short_status.starts_with('A')
    }

    fn is_worktree_added(short_status: &str) -> bool {
        short_status.ends_with('A')
    }

    fn is_index_modified(short_status: &str) -> bool {
        short_status.starts_with('M')
    }

    fn is_worktree_modified(short_status: &str) -> bool {
        short_status.ends_with('M')
    }

    fn parse_normal_status(&mut self, short_status: &str) {
        if Self::is_worktree_added(short_status) {
            self.worktree_added += 1;
        }

        if Self::is_worktree_deleted(short_status) {
            self.worktree_deleted += 1;
        }

        if Self::is_worktree_modified(short_status) {
            self.worktree_modified += 1;
        }

        if Self::is_worktree_typechanged(short_status) {
            self.worktree_typechanged += 1;
        }

        if Self::is_index_added(short_status) {
            self.index_added += 1;
        }

        if Self::is_index_deleted(short_status) {
            self.index_deleted += 1;
        }

        if Self::is_index_modified(short_status) {
            self.index_modified += 1;
        }

        if Self::is_index_typechanged(short_status) {
            self.index_typechanged += 1;
        }

        self.deleted = self.worktree_deleted + self.index_deleted;
        self.modified = self.worktree_modified + self.worktree_added;
        self.staged = self.index_modified + self.index_added + self.index_typechanged;
        self.typechanged = self.worktree_typechanged;
    }

    fn add(&mut self, s: &str) {
        match s.chars().next() {
            Some('1') => self.parse_normal_status(&s[2..4]),
            Some('2') => {
                self.renamed += 1;
                self.parse_normal_status(&s[2..4]);
            }
            Some('u') => self.conflicted += 1,
            Some('?') => self.untracked += 1,
            Some('!') => (),
            Some(_) => log::error!("Unknown line type in git status output"),
            None => log::error!("Missing line type in git status output"),
        }
    }

    fn set_ahead_behind(&mut self, s: &str) {
        let re = Regex::new(r"branch\.ab \+([0-9]+) \-([0-9]+)").unwrap();

        if let Some(caps) = re.captures(s) {
            self.ahead = caps.get(1).unwrap().as_str().parse::<usize>().ok();
            self.behind = caps.get(2).unwrap().as_str().parse::<usize>().ok();
        }
    }
}

#[cfg(target_os = "linux")]
fn git_status_wsl(context: &Context, conf: &GitStatusConfig) -> Option<String> {
    use crate::utils::create_command;
    use nix::sys::utsname::uname;
    use std::env;
    use std::ffi::OsString;
    use std::io::ErrorKind;

    let starship_exe = conf.windows_starship?;

    // Ensure this is WSL
    // This is lowercase in WSL1 and uppercase in WSL2, just skip the first letter
    if !uname()
        .ok()?
        .release()
        .to_string_lossy()
        .contains("icrosoft")
    {
        return None;
    }

    log::trace!("Using WSL mode");

    // Get Windows path
    let wslpath = create_command("wslpath")
        .map(|mut c| {
            c.arg("-w").arg(&context.current_dir);
            c
        })
        .and_then(|mut c| c.output());
    let winpath = match wslpath {
        Ok(r) => r,
        Err(e) => {
            // Not found might means this might not be WSL after all
            let level = if e.kind() == ErrorKind::NotFound {
                log::Level::Debug
            } else {
                log::Level::Error
            };

            log::log!(level, "Failed to get Windows path:\n{e:?}");

            return None;
        }
    };

    let winpath = match std::str::from_utf8(&winpath.stdout) {
        Ok(r) => r.trim_end(),
        Err(e) => {
            log::error!("Failed to parse Windows path:\n{e:?}");

            return None;
        }
    };

    log::trace!("Windows path: {winpath}");

    // In Windows or Linux dir?
    if winpath.starts_with(r"\\wsl") {
        log::trace!("Not a Windows path");
        return None;
    }

    // Get foreign starship to use WSL config
    // and to escape for this shell, which takes its output verbatim
    // https://devblogs.microsoft.com/commandline/share-environment-vars-between-wsl-and-windows/
    let wslenv = env::var("WSLENV").map_or_else(
        |_| "STARSHIP_CONFIG/wp:STARSHIP_SHELL/w".to_string(),
        |e| e + ":STARSHIP_CONFIG/wp:STARSHIP_SHELL/w",
    );

    let exe = create_command(starship_exe)
        .map(|mut c| {
            c.env(
                "STARSHIP_CONFIG",
                context
                    .get_config_path_os()
                    .unwrap_or_else(|| OsString::from("/dev/null")),
            )
            .env("WSLENV", wslenv)
            .args(["module", "git_status", "--path", winpath]);
            c
        })
        .and_then(|mut c| c.output());

    let out = match exe {
        Ok(r) => r,
        Err(e) => {
            log::error!("Failed to run Git Status module on Windows:\n{e}");

            return None;
        }
    };

    match String::from_utf8(out.stdout) {
        Ok(r) => Some(r),
        Err(e) => {
            log::error!("Failed to parse Windows Git Status module status output:\n{e}");

            None
        }
    }
}

#[cfg(not(target_os = "linux"))]
const fn git_status_wsl(_context: &Context, _conf: &GitStatusConfig) -> Option<String> {
    None
}

#[cfg(test)]
pub mod tests {
    use crate::test::{
        BARE_GIT_PROVIDERS, COMMON_GIT_PROVIDERS, FixtureProvider, ModuleRenderer, fixture_repo,
    };
    use crate::utils::create_command;
    use nu_ansi_term::{AnsiStrings, Color};
    use std::ffi::OsStr;
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, prelude::*};
    use std::path::Path;

    #[allow(clippy::unnecessary_wraps)]
    fn format_output(symbols: &str) -> Option<String> {
        Some(format!(
            "{} ",
            Color::Red.bold().paint(format!("[{symbols}]"))
        ))
    }

    #[test]
    fn show_nothing_on_empty_dir() -> io::Result<()> {
        let repo_dir = tempfile::tempdir()?;

        let actual = ModuleRenderer::new("git_status")
            .path(repo_dir.path())
            .collect();
        let expected = None;

        assert_eq!(expected, actual);
        repo_dir.close()
    }

    #[test]
    fn reduced_trust_falls_back_to_gix_with_upstream_tracking() -> io::Result<()> {
        for use_git_executable in [false, true] {
            // The shared status cache is keyed by path, so each config needs its own repo.
            let repo_dir = fixture_repo(COMMON_GIT_PROVIDERS[0])?;
            behind(repo_dir.path())?;
            fs::write(repo_dir.path().join("untracked-file"), "untracked\n")?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$ahead_behind$untracked"
                    behind = "behind:$count "
                    untracked = "untracked:$count"
                    use_git_executable = use_git_executable
                })
                .path(repo_dir.path())
                .git_trust(gix::sec::Trust::Reduced)
                .collect();

            assert_eq!(actual.as_deref(), Some("behind:1 untracked:1"));
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn reduced_trust_uses_git_for_reftable_refs() -> io::Result<()> {
        let repo_dir = fixture_repo(FixtureProvider::Git {
            reftable: true,
            bare: false,
        })?;
        diverge(repo_dir.path())?;
        assert!(
            create_command("git")?
                .args([
                    "commit",
                    "--allow-empty",
                    "--no-gpg-sign",
                    "-m",
                    "Another commit"
                ])
                .current_dir(repo_dir.path())
                .status()?
                .success()
        );
        fs::write(repo_dir.path().join("untracked-file"), "untracked\n")?;

        let actual = ModuleRenderer::new("git_status")
            .config(toml::toml! {
                [git_status]
                format = "$ahead_behind$untracked"
                diverged = "ahead:$ahead_count behind:$behind_count"
                untracked = " untracked:$count"
                use_git_executable = false
            })
            .path(repo_dir.path())
            .git_trust(gix::sec::Trust::Reduced)
            .collect();
        assert_eq!(actual.as_deref(), Some("ahead:2 behind:1"));
        repo_dir.close()
    }

    #[test]
    fn native_status_resolves_local_and_mapped_upstreams() -> io::Result<()> {
        for (remote, tracking_ref) in [(".", "refs/heads/topic"), ("origin", "refs/tracking/topic")]
        {
            let repo_dir = fixture_repo(COMMON_GIT_PROVIDERS[0])?;
            for args in [
                ["update-ref", tracking_ref, "HEAD"].as_slice(),
                &["config", "branch.master.remote", remote],
                &["config", "branch.master.merge", "refs/heads/topic"],
                &[
                    "config",
                    "remote.origin.fetch",
                    "+refs/heads/*:refs/tracking/*",
                ],
                &[
                    "config",
                    "--add",
                    "remote.origin.fetch",
                    "^refs/heads/topic",
                ],
            ] {
                assert!(
                    create_command("git")?
                        .args(args)
                        .current_dir(repo_dir.path())
                        .status()?
                        .success()
                );
            }
            behind(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .git_trust(gix::sec::Trust::Reduced)
                .collect();
            assert_eq!(actual, format_output("⇣"));
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_behind() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            behind(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("⇣");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_behind_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            behind(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    behind = "⇣$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("⇣1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_ahead() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            File::create(repo_dir.path().join("readme.md"))?.sync_all()?;
            ahead(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("⇡");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_ahead_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            File::create(repo_dir.path().join("readme.md"))?.sync_all()?;
            ahead(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    ahead="⇡$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("⇡1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_diverged() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            diverge(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("⇕");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_diverged_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            diverge(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    diverged=r"⇕⇡$ahead_count⇣$behind_count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("⇕⇡1⇣1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_up_to_date_with_upstream() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    up_to_date="✓"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("✓");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn hides_up_to_date_on_untracked_branch() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_branch(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    up_to_date="✓"
                })
                .path(repo_dir.path())
                .collect();
            let expected = None;

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn hides_up_to_date_on_gone_branch() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_branch_with_gone_upstream(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    up_to_date="✓"
                })
                .path(repo_dir.path())
                .collect();
            let expected = None;

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_conflicted() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_conflict(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("=");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_conflicted_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_conflict(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    conflicted = "=$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("=1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_untracked_file() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_untracked(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("?");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_untracked_file_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_untracked(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    untracked = "?$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("?1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn counts_untracked_directory_once() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;
            let untracked = repo_dir.path().join("untracked_dir").join("nested");
            fs::create_dir_all(&untracked)?;
            File::create(untracked.join("a"))?.sync_all()?;
            File::create(untracked.join("b"))?.sync_all()?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    untracked = "?$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("?1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn does_not_collapse_directory_with_mixed_status() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;
            let dir = repo_dir.path().join("mixed");
            fs::create_dir(&dir)?;
            File::create(dir.join("tracked"))?.sync_all()?;
            run_git(repo_dir.path(), &["add", "mixed"])?;
            run_git(
                repo_dir.path(),
                &["commit", "-qm", "add mixed", "--no-gpg-sign"],
            )?;

            fs::write(dir.join("tracked"), "changed\n")?;
            File::create(dir.join("u1"))?.sync_all()?;
            File::create(dir.join("u2"))?.sync_all()?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$modified$untracked"
                    modified = "!$count"
                    untracked = "?$count"
                })
                .path(repo_dir.path())
                .collect();

            assert_eq!(Some(String::from("!1?2")), actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn honors_diff_ignore_submodules_and_explicit_override() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let (repo_dir, origins) = prepare_submodule_status_repo(mode)?;
            run_git(
                repo_dir.path(),
                &["config", "diff.ignoreSubmodules", "none"],
            )?;
            assert_eq!(
                Some(String::from("!3")),
                render_modified_count(repo_dir.path(), false)
            );
            for origin in origins {
                origin.close()?;
            }
            repo_dir.close()?;

            let (repo_dir, origins) = prepare_submodule_status_repo(mode)?;
            run_git(
                repo_dir.path(),
                &["config", "diff.ignoreSubmodules", "dirty"],
            )?;
            assert_eq!(
                Some(String::from("!1")),
                render_modified_count(repo_dir.path(), false)
            );
            for origin in origins {
                origin.close()?;
            }
            repo_dir.close()?;

            let (repo_dir, origins) = prepare_submodule_status_repo(mode)?;
            run_git(
                repo_dir.path(),
                &["config", "diff.ignoreSubmodules", "none"],
            )?;
            assert_eq!(
                Some(String::from("!1")),
                render_modified_count(repo_dir.path(), true)
            );
            for origin in origins {
                origin.close()?;
            }
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn disabled_untracked_keeps_submodule_ignore_optimization() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let (repo_dir, origins) = prepare_submodule_status_repo(mode)?;
            // `none` would report the untracked-only submodule; the empty untracked format must
            // still ignore that content while keeping tracked submodule modifications.
            run_git(
                repo_dir.path(),
                &["config", "diff.ignoreSubmodules", "none"],
            )?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$modified$untracked"
                    modified = "!$count"
                    untracked = ""
                })
                .path(repo_dir.path())
                .collect();

            assert_eq!(Some(String::from("!2")), actual);
            for origin in origins {
                origin.close()?;
            }
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn gitoxide_timeout_does_not_report_clean_status() -> io::Result<()> {
        let repo_dir = fixture_repo(FixtureProvider::Git {
            reftable: false,
            bare: false,
        })?;
        let untracked = repo_dir.path().join("untracked_dir");
        fs::create_dir(&untracked)?;
        File::create(untracked.join("a"))?.sync_all()?;
        File::create(untracked.join("b"))?.sync_all()?;

        let actual = ModuleRenderer::new("git_status")
            .config(toml::toml! {
                command_timeout = 0
                [git_status]
                format = "$untracked"
                ahead = ""
                behind = ""
                up_to_date = ""
                diverged = ""
                untracked = "?$count"
            })
            .path(repo_dir.path())
            .collect();

        assert_eq!(None, actual);
        repo_dir.close()
    }

    #[test]
    fn doesnt_show_untracked_file_if_disabled() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_untracked(repo_dir.path())?;

            create_command("git")?
                .args(["config", "status.showUntrackedFiles", "no"])
                .current_dir(repo_dir.path())
                .output()?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = None;

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    #[cfg(unix)]
    fn doesnt_run_fsmonitor() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            use std::os::unix::fs::PermissionsExt;
            let repo_dir = fixture_repo(mode)?;

            let mut f = File::create(repo_dir.path().join("do_not_execute"))?;
            write!(f, "#!/bin/sh\necho executed > executed\nsync executed")?;
            let metadata = f.metadata()?;
            let mut permissions = metadata.permissions();
            permissions.set_mode(0o700);
            f.set_permissions(permissions)?;
            f.sync_all()?;

            create_command("git")?
                .args(["config", "core.fsmonitor"])
                .arg(repo_dir.path().join("do_not_execute"))
                .current_dir(repo_dir.path())
                .output()?;

            ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();

            let created_file = repo_dir.path().join("executed").exists();

            assert!(!created_file);

            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_stashed() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_stash(repo_dir.path())?;

            create_command("git")?
                .args(["reset", "--hard", "HEAD"])
                .current_dir(repo_dir.path())
                .output()?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$stashed"
                })
                .path(repo_dir.path())
                .collect();

            let expected = if matches!(
                mode,
                FixtureProvider::Git {
                    reftable: false,
                    ..
                }
            ) {
                Some(String::from("$"))
            } else {
                // This is a regression in the Git executable implementation,
                // and it fails with `GitReftable`.
                None
            };

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_no_stashed_after_undo() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_stash(repo_dir.path())?;
            undo_stash(repo_dir.path())?;

            create_command("git")?
                .args(["reset", "--hard", "HEAD"])
                .current_dir(repo_dir.path())
                .output()?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$stashed"
                })
                .path(repo_dir.path())
                .collect();
            let expected = None;

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_stashed_with_count_unless_reftable() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_stash(repo_dir.path())?;
            undo_stash(repo_dir.path())?;
            create_stash(repo_dir.path())?;
            create_stash(repo_dir.path())?;

            create_command("git")?
                .args(["reset", "--hard", "HEAD"])
                .current_dir(repo_dir.path())
                .output()?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    stashed = r"\$$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = if matches!(
                mode,
                FixtureProvider::Git {
                    reftable: false,
                    ..
                }
            ) {
                format_output("$2")
            } else {
                // This is a regression in the Git executable implementation,
                // and it fails with `GitReftable`.
                None
            };

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_typechanged() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_typechanged(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    typechanged = "⇢"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("⇢");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_typechanged_in_index() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_typechanged_in_index(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("+");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_worktree_typechanged_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_typechanged(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$worktree_typechanged"
                    worktree_typechanged = "$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(String::from("1"));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_modified() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_modified(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("!");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_modified_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_modified(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    modified = "!$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("!1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_modified_with_count_sparse() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            make_sparse(repo_dir.path())?;
            create_modified(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    modified = "!$count"
                    ahead = ""
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("!1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_worktree_modified_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_modified(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$worktree_modified"
                    worktree_modified = "$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(String::from("1"));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_index_modified_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_indexed_modified(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$index_modified"
                    index_modified = "$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(String::from("1"));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_added() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_added(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("!");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_worktree_added_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_added(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$worktree_added"
                    worktree_added = "$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(String::from("1"));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_file() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_staged(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("+");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_file_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_staged(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    staged = "+[$count](green)"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(format!(
                "{} ",
                AnsiStrings(&[
                    Color::Red.bold().paint("[+"),
                    Color::Green.paint("1"),
                    Color::Red.bold().paint("]"),
                ])
            ));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_index_added_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_staged(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$index_added"
                    index_added = "$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(String::from("1"));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_typechange_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_staged_typechange(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    staged = "+[$count](green)"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(format!(
                "{} ",
                AnsiStrings(&[
                    Color::Red.bold().paint("[+"),
                    Color::Green.paint("1"),
                    Color::Red.bold().paint("]"),
                ])
            ));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_index_typechanged_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_staged_typechange(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$index_typechanged"
                    index_typechanged = "$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(String::from("1"));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_and_modified_file() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_staged_and_modified(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("!+");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_renamed_file() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_renamed(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("»");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_renamed_file_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_renamed(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    renamed = "»$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("»1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_renamed_and_modified_file() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_renamed_and_modified(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("»!");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_deleted_file() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_deleted(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("✘");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_deleted_file_in_index() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_deleted_in_index(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("✘");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_deleted_file_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_deleted(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    deleted = "✘$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = format_output("✘1");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_worktree_deleted_file_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_deleted(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$worktree_deleted"
                    worktree_deleted = "$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(String::from("1"));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_index_deleted_file_with_count() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_indexed_deleted(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .config(toml::toml! {
                    [git_status]
                    format = "$index_deleted"
                    index_deleted = "$count"
                })
                .path(repo_dir.path())
                .collect();
            let expected = Some(String::from("1"));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn doesnt_show_ignored_file() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_staged_and_ignored(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("+");

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn worktree_in_different_dir() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let worktree_dir = tempfile::tempdir()?;
            let repo_dir = fixture_repo(mode)?;

            create_command("git")?
                .args([
                    OsStr::new("config"),
                    OsStr::new("core.worktree"),
                    worktree_dir.path().as_os_str(),
                ])
                .current_dir(repo_dir.path())
                .output()?;

            File::create(worktree_dir.path().join("test_file"))?.sync_all()?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();
            let expected = format_output("✘?");

            assert_eq!(expected, actual);
            worktree_dir.close()?;
            repo_dir.close()?;
        }
        Ok(())
    }

    // Whenever a file is manually renamed, git itself ('git status') does not treat such file as renamed,
    // but as untracked instead. The following test checks if manually deleted and manually renamed
    // files are tracked by git_status module in the same way 'git status' does.
    #[test]
    fn ignore_manually_renamed() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;
            File::create(repo_dir.path().join("a"))?.sync_all()?;
            File::create(repo_dir.path().join("b"))?.sync_all()?;
            create_command("git")?
                .args(["add", "--all"])
                .current_dir(repo_dir.path())
                .output()?;
            create_command("git")?
                .args(["commit", "-m", "add new files", "--no-gpg-sign"])
                .current_dir(repo_dir.path())
                .output()?;

            fs::remove_file(repo_dir.path().join("a"))?;
            fs::rename(repo_dir.path().join("b"), repo_dir.path().join("c"))?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .config(toml::toml! {
                    [git_status]
                    ahead = "A"
                    deleted = "D"
                    untracked = "U"
                    renamed = "R"
                })
                .collect();
            let expected = format_output("DUA");

            assert_eq!(actual, expected);

            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn doesnt_generate_git_status_for_bare_repo() -> io::Result<()> {
        for &mode in BARE_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            create_added(repo_dir.path())?;

            let actual = ModuleRenderer::new("git_status")
                .path(repo_dir.path())
                .collect();

            assert_eq!(None, actual);

            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn does_generate_git_status_for_worktree_backed_by_bare_repo() -> io::Result<()> {
        for &mode in BARE_GIT_PROVIDERS {
            let worktree_dir = tempfile::tempdir()?;
            let repo_dir = fixture_repo(mode)?;

            create_command("git")?
                .args([
                    OsStr::new("worktree"),
                    OsStr::new("add"),
                    worktree_dir.path().as_os_str(),
                    OsStr::new("HEAD"),
                ])
                .current_dir(repo_dir.path())
                .output()?;

            let mut the_file = std::fs::File::create(worktree_dir.path().join("test_file"))?;
            writeln!(the_file, "content")?;
            the_file.sync_all()?;

            let actual = ModuleRenderer::new("git_status")
                .path(worktree_dir.path())
                .collect();
            let expected = format_output("?");

            assert_eq!(expected, actual);
            worktree_dir.close()?;
            repo_dir.close()?;
        }
        Ok(())
    }

    fn ahead(repo_dir: &Path) -> io::Result<()> {
        File::create(repo_dir.join("readme.md"))?.sync_all()?;

        create_command("git")?
            .args(["commit", "-am", "Update readme", "--no-gpg-sign"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn behind(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["reset", "--hard", "HEAD^"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn diverge(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["reset", "--hard", "HEAD^"])
            .current_dir(repo_dir)
            .output()?;

        fs::write(repo_dir.join("Cargo.toml"), " ")?;

        create_command("git")?
            .args(["commit", "-am", "Update readme", "--no-gpg-sign"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_typechanged(repo_dir: &Path) -> io::Result<()> {
        fs::remove_file(repo_dir.join("readme.md"))?;

        #[cfg(not(target_os = "windows"))]
        std::os::unix::fs::symlink(repo_dir.join("Cargo.toml"), repo_dir.join("readme.md"))?;

        #[cfg(target_os = "windows")]
        std::os::windows::fs::symlink_file(
            repo_dir.join("Cargo.toml"),
            repo_dir.join("readme.md"),
        )?;

        Ok(())
    }

    fn create_typechanged_in_index(repo_dir: &Path) -> io::Result<()> {
        create_typechanged(repo_dir)?;

        create_command("git")?
            .args(["add", "readme.md"])
            .current_dir(repo_dir)
            .output()?;
        Ok(())
    }

    fn create_staged_typechange(repo_dir: &Path) -> io::Result<()> {
        create_typechanged(repo_dir)?;

        create_command("git")?
            .args(["add", "."])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_conflict(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["reset", "--hard", "HEAD^"])
            .current_dir(repo_dir)
            .output()?;

        fs::write(repo_dir.join("readme.md"), "# goodbye")?;

        create_command("git")?
            .args(["add", "."])
            .current_dir(repo_dir)
            .output()?;

        create_command("git")?
            .args(["commit", "-m", "Change readme", "--no-gpg-sign"])
            .current_dir(repo_dir)
            .output()?;

        create_command("git")?
            .args(["pull", "--rebase"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_stash(repo_dir: &Path) -> io::Result<()> {
        let (file, _path) = tempfile::NamedTempFile::new_in(repo_dir)?.keep()?;
        file.sync_all()?;

        create_command("git")?
            .args(["stash", "--all"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn undo_stash(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["stash", "pop"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_untracked(repo_dir: &Path) -> io::Result<()> {
        File::create(repo_dir.join("license"))?.sync_all()?;

        Ok(())
    }

    fn run_git(repo_dir: &Path, args: &[&str]) -> io::Result<()> {
        let output = create_command("git")?
            .args(args)
            .current_dir(repo_dir)
            .output()?;
        if output.status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "git {args:?} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )))
        }
    }

    fn render_modified_count(repo_dir: &Path, ignore_submodules: bool) -> Option<String> {
        ModuleRenderer::new("git_status")
            .config(toml::toml! {
                [git_status]
                format = "$modified"
                modified = "!$count"
                ignore_submodules = ignore_submodules
            })
            .path(repo_dir)
            .collect()
    }

    /// Parent modification plus one untracked-only submodule and one worktree-modified submodule.
    /// Returns the parent repo and the submodule origins that must stay alive for the gitlinks.
    fn prepare_submodule_status_repo(
        mode: FixtureProvider,
    ) -> io::Result<(tempfile::TempDir, Vec<tempfile::TempDir>)> {
        let repo_dir = fixture_repo(mode)?;
        let untracked_origin = add_dirty_submodule(repo_dir.path(), "sub_untracked", false)?;
        let modified_origin = add_dirty_submodule(repo_dir.path(), "sub_modified", true)?;
        create_modified(repo_dir.path())?;
        Ok((repo_dir, vec![untracked_origin, modified_origin]))
    }

    fn add_dirty_submodule(
        repo_dir: &Path,
        name: &str,
        modify_tracked: bool,
    ) -> io::Result<tempfile::TempDir> {
        let origin = tempfile::tempdir()?;
        let object_format = create_command("git")?
            .args(["rev-parse", "--show-object-format"])
            .current_dir(repo_dir)
            .output()?;
        let object_format = String::from_utf8_lossy(&object_format.stdout);
        let init_args: &[&str] = if object_format.trim() == "sha256" {
            &["init", "-q", "--object-format=sha256"]
        } else {
            &["init", "-q"]
        };
        run_git(origin.path(), init_args)?;
        run_git(
            origin.path(),
            &["config", "user.email", "starship@example.com"],
        )?;
        run_git(origin.path(), &["config", "user.name", "starship"])?;
        fs::write(origin.path().join("file"), "base\n")?;
        run_git(origin.path(), &["add", "file"])?;
        run_git(origin.path(), &["commit", "-qm", "init", "--no-gpg-sign"])?;

        let url = origin.path().to_str().expect("submodule path is utf-8");
        let output = create_command("git")?
            .args([
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                "-q",
                url,
                name,
            ])
            .current_dir(repo_dir)
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "git submodule add failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )));
        }
        run_git(
            repo_dir,
            &["commit", "-qm", "add submodule", "--no-gpg-sign"],
        )?;

        let worktree = repo_dir.join(name);
        if modify_tracked {
            fs::write(worktree.join("file"), "changed\n")?;
        } else {
            File::create(worktree.join("untracked"))?.sync_all()?;
        }
        Ok(origin)
    }

    fn create_added(repo_dir: &Path) -> io::Result<()> {
        File::create(repo_dir.join("license"))?.sync_all()?;

        create_command("git")?
            .args(["add", "-A", "-N"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_modified(repo_dir: &Path) -> io::Result<()> {
        File::create(repo_dir.join("readme.md"))?.sync_all()?;

        Ok(())
    }

    pub fn make_sparse(repo_dir: &Path) -> io::Result<()> {
        let sparse_dirname = "sparse-dir";
        let dir = repo_dir.join(sparse_dirname);
        std::fs::create_dir(&dir)?;
        File::create(dir.join("still-visible"))?.sync_all()?;
        let subdir = dir.join("not-checked-out");
        std::fs::create_dir(&subdir)?;
        File::create(subdir.join("invisible"))?.sync_all()?;

        create_command("git")?
            .args(["add", "sparse-dir"])
            .current_dir(repo_dir)
            .output()?;

        create_command("git")?
            .args(["commit", "-m", "add new directory", "--no-gpg-sign"])
            .current_dir(repo_dir)
            .output()?;

        create_command("git")?
            .args(["sparse-checkout", "set", sparse_dirname, "--sparse-index"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_indexed_modified(repo_dir: &Path) -> io::Result<()> {
        create_modified(repo_dir)?;

        create_command("git")?
            .args(["add", "."])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_staged(repo_dir: &Path) -> io::Result<()> {
        File::create(repo_dir.join("license"))?.sync_all()?;

        create_command("git")?
            .args(["add", "."])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_staged_and_modified(repo_dir: &Path) -> io::Result<()> {
        let mut file = File::create(repo_dir.join("readme.md"))?;
        file.sync_all()?;

        create_command("git")?
            .args(["add", "."])
            .current_dir(repo_dir)
            .output()?;

        writeln!(&mut file, "modified")?;
        file.sync_all()?;

        Ok(())
    }

    fn create_renamed(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["mv", "readme.md", "readme.md.bak"])
            .current_dir(repo_dir)
            .output()?;

        create_command("git")?
            .args(["add", "-A"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_renamed_and_modified(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["mv", "readme.md", "readme.md.bak"])
            .current_dir(repo_dir)
            .output()?;

        create_command("git")?
            .args(["add", "-A"])
            .current_dir(repo_dir)
            .output()?;

        let mut file = File::create(repo_dir.join("readme.md.bak"))?;
        writeln!(&mut file, "modified")?;
        file.sync_all()?;

        Ok(())
    }

    fn create_deleted(repo_dir: &Path) -> io::Result<()> {
        fs::remove_file(repo_dir.join("readme.md"))?;

        Ok(())
    }

    fn create_deleted_in_index(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["rm", "readme.md"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_indexed_deleted(repo_dir: &Path) -> io::Result<()> {
        create_deleted(repo_dir)?;

        create_command("git")?
            .args(["add", "."])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_staged_and_ignored(repo_dir: &Path) -> io::Result<()> {
        let mut file = File::create(repo_dir.join(".gitignore"))?;
        writeln!(&mut file, "ignored.txt")?;
        file.sync_all()?;

        create_command("git")?
            .args(["add", ".gitignore"])
            .current_dir(repo_dir)
            .output()?;

        let mut file = File::create(repo_dir.join("ignored.txt"))?;
        writeln!(&mut file, "modified")?;
        file.sync_all()?;

        Ok(())
    }

    fn create_branch(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["switch", "-c", "new-branch"])
            .current_dir(repo_dir)
            .output()?;

        Ok(())
    }

    fn create_branch_with_gone_upstream(repo_dir: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["switch", "-c", "gone-branch"])
            .current_dir(repo_dir)
            .output()?;

        let config_path = repo_dir.join(".git").join("config");
        let mut config_file = OpenOptions::new().append(true).open(&config_path)?;
        writeln!(
            config_file,
            "\n[branch \"gone-branch\"]\n\tremote = origin\n\tmerge = refs/heads/gone-upstream\n"
        )?;

        Ok(())
    }
}
