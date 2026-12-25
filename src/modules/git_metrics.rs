use std::num::Saturating;

use gix::bstr::{BStr, ByteSlice};
use gix::diff::blob::ResourceKind;
use gix::diff::blob::pipeline::WorktreeRoots;
use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};
use regex::Regex;

use super::Context;
use crate::configs::git_status::GitStatusConfig;
use crate::{
    config::ModuleConfig,
    configs::git_metrics::{GitMetricsConfig, GitMetricsMode},
    formatter::StringFormatter,
    formatter::string_formatter::StringFormatterError,
    module::Module,
};

/// Well-known empty tree object id for SHA1 repos.
/// SHA256 cannot be discovered via gix, so cannot be handled yet.
const EMPTY_TREE_SHA1: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const EMPTY_TREE_SHA256: &str = "6ef19b41225c5369f1c104d45d8d85efa9b057b53b14b4b9b939dd74decc5321";

/// Creates a module with the current added/deleted lines in the git repository at the
/// current directory
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("git_metrics");
    let config: GitMetricsConfig = GitMetricsConfig::try_load(module.config);

    // As we default to disabled=true, we have to check here after loading our config module,
    // before it was only checking against whatever is in the config starship.toml
    if config.disabled {
        return None;
    }

    let repo = context.get_git_repo().ok()?;
    let gix_repo = repo.open();
    gix_repo.workdir()?;
    let repo_size = config
        .show_repo_size
        .then(|| repo_dir_size(gix_repo.common_dir()))
        .flatten()
        .map(format_repo_size);
    let status_module = context.new_module("git_status");
    let status_config = GitStatusConfig::try_load(status_module.config);
    let stats = if repo.use_git_executable(status_config.use_git_executable)? {
        let mut git_args = vec!["diff", "--shortstat"];
        if config.ignore_submodules {
            git_args.push("--ignore-submodules");
        }
        // `git diff --shortstat HEAD` fails on an unborn HEAD
        // Fall back to a well-known empty tree SHA1 if HEAD is unborn.
        if matches!(config.mode, GitMetricsMode::All) {
            if gix_repo.head().is_ok_and(|h| h.is_unborn()) {
                let object_hash = gix_repo.object_hash();
                match object_hash {
                    gix::hash::Kind::Sha1 => git_args.push(EMPTY_TREE_SHA1),
                    gix::hash::Kind::Sha256 => git_args.push(EMPTY_TREE_SHA256),
                    _ => {
                        log::warn!("Unsupported object hash kind: {:?}", object_hash);
                        return None;
                    }
                }
            } else {
                git_args.push("HEAD");
            }
        }

        let diff = repo.exec_git(context, &git_args)?.stdout;

        GitDiff::parse(&diff)
    } else {
        #[derive(Default)]
        struct Diff {
            added: Saturating<u32>,
            deleted: Saturating<u32>,
        }
        impl Diff {
            fn add(&mut self, c: Option<gix::diff::blob::DiffLineStats>) {
                let Some(c) = c else { return };
                self.added += c.insertions;
                self.deleted += c.removals;
            }
        }
        let status = super::git_status::get_static_repo_status(context, repo, &status_config)?;
        let tree_index_cache = prevent_external_diff(
            gix_repo
                .diff_resource_cache(
                    gix::diff::blob::pipeline::Mode::ToGit,
                    WorktreeRoots::default(),
                )
                .ok()?,
        );
        let index_worktree_cache = prevent_external_diff(
            gix_repo
                .diff_resource_cache(
                    gix::diff::blob::pipeline::Mode::ToGit,
                    WorktreeRoots {
                        old_root: None,
                        new_root: gix_repo.workdir().map(ToOwned::to_owned),
                    },
                )
                .ok()?,
        );
        let diff = status
            .changes
            .par_iter()
            .map_init(
                || {
                    (
                        repo.open(),
                        tree_index_cache.clone(),
                        index_worktree_cache.clone(),
                    )
                },
                |(repo, tree_index_cache, index_worktree_cache), change| {
                    use gix::status;
                    let mut diff = Diff::default();
                    match change {
                        status::Item::TreeIndex(_) if config.mode == GitMetricsMode::Unstaged => {}
                        status::Item::TreeIndex(change) => {
                            use gix::diff::index::Change;
                            match change {
                                Change::Addition {
                                    entry_mode,
                                    location,
                                    id,
                                    ..
                                } => {
                                    diff.added += count_lines(
                                        location,
                                        Some(id.as_ref().into()),
                                        *entry_mode,
                                        tree_index_cache,
                                        repo,
                                    );
                                }
                                Change::Deletion {
                                    entry_mode,
                                    location,
                                    id,
                                    ..
                                } => {
                                    diff.deleted += count_lines(
                                        location,
                                        Some(id.as_ref().into()),
                                        *entry_mode,
                                        tree_index_cache,
                                        repo,
                                    );
                                }
                                Change::Modification {
                                    location,
                                    previous_entry_mode,
                                    previous_id,
                                    entry_mode,
                                    id,
                                    ..
                                } => {
                                    let location = location.as_ref();
                                    diff.add(diff_two_opt(
                                        location,
                                        Some(previous_id.as_ref().to_owned()),
                                        *previous_entry_mode,
                                        location,
                                        Some(id.as_ref().to_owned()),
                                        *entry_mode,
                                        tree_index_cache,
                                        repo,
                                    ));
                                }
                                Change::Rewrite {
                                    source_location,
                                    source_entry_mode,
                                    source_id,
                                    location,
                                    entry_mode,
                                    id,
                                    copy,
                                    ..
                                } => {
                                    if *copy {
                                        diff.added += count_lines(
                                            location.as_ref(),
                                            Some(id.as_ref().into()),
                                            *entry_mode,
                                            tree_index_cache,
                                            repo,
                                        );
                                    } else {
                                        diff.add(diff_two_opt(
                                            source_location.as_ref(),
                                            Some(source_id.as_ref().to_owned()),
                                            *source_entry_mode,
                                            location,
                                            Some(id.as_ref().to_owned()),
                                            *entry_mode,
                                            tree_index_cache,
                                            repo,
                                        ));
                                    }
                                }
                            }
                        }
                        status::Item::IndexWorktree(change) => {
                            use gix::status::index_worktree::Item;
                            use gix::status::plumbing::index_as_worktree::{Change, EntryStatus};
                            match change {
                                Item::Modification {
                                    rela_path,
                                    entry,
                                    status: EntryStatus::Change(Change::Removed),
                                    ..
                                } => {
                                    diff.deleted += count_lines(
                                        rela_path.as_bstr(),
                                        Some(entry.id),
                                        entry.mode,
                                        tree_index_cache,
                                        repo,
                                    );
                                }
                                Item::Modification {
                                    rela_path,
                                    entry,
                                    status:
                                        EntryStatus::Change(Change::Modification {
                                            content_change: Some(()),
                                            ..
                                        }),
                                    ..
                                } => {
                                    let location = rela_path.as_bstr();
                                    diff.add(diff_two_opt(
                                        location,
                                        Some(entry.id),
                                        entry.mode,
                                        location,
                                        None,
                                        entry.mode,
                                        index_worktree_cache,
                                        repo,
                                    ));
                                }
                                Item::Modification {
                                    rela_path,
                                    entry,
                                    status: EntryStatus::IntentToAdd,
                                    ..
                                } => {
                                    diff.added += count_lines(
                                        rela_path.as_bstr(),
                                        None,
                                        entry.mode,
                                        index_worktree_cache,
                                        repo,
                                    );
                                }
                                Item::Rewrite { .. } => {
                                    unreachable!("not activated")
                                }
                                _ => {}
                            }
                        }
                    }
                    diff
                },
            )
            .reduce(Diff::default, |a, b| Diff {
                added: a.added + b.added,
                deleted: a.deleted + b.deleted,
            });

        GitDiff {
            added: diff.added.to_string(),
            deleted: diff.deleted.to_string(),
        }
    };

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_style(|variable| match variable {
                "added_style" => Some(Ok(config.added_style)),
                "deleted_style" => Some(Ok(config.deleted_style)),
                _ => None,
            })
            .map(|variable| match variable {
                "added" => GitDiff::get_variable(config.only_nonzero_diffs, &stats.added),
                "deleted" => GitDiff::get_variable(config.only_nonzero_diffs, &stats.deleted),
                "repo_size" => repo_size.as_deref().map(Ok),
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `git_metrics`:\n{error}");
            return None;
        }
    });

    Some(module)
}

fn repo_dir_size(path: &std::path::Path) -> Option<u64> {
    let mut size: u64 = 0;
    let entries = std::fs::read_dir(path).ok()?;
    for entry in entries.flatten() {
        let metadata = std::fs::symlink_metadata(entry.path()).ok()?;
        if metadata.is_dir() {
            size = size.checked_add(metadata_size(&metadata)?)?;
            size = size.checked_add(repo_dir_size(&entry.path())?)?;
        } else if metadata.is_file() {
            size = size.checked_add(metadata_size(&metadata)?)?;
        }
    }
    Some(size)
}

fn metadata_size(metadata: &std::fs::Metadata) -> Option<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;

        metadata.blocks().checked_mul(512)
    }

    #[cfg(not(unix))]
    {
        Some(metadata.len())
    }
}

fn format_repo_size(size: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = size as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{size}{}", UNITS[unit])
    } else if value < 10.0 {
        format!("{value:.1}{}", UNITS[unit])
    } else {
        format!("{value:.0}{}", UNITS[unit])
    }
}

const fn prevent_external_diff(mut cache: gix::diff::blob::Platform) -> gix::diff::blob::Platform {
    cache.options.skip_internal_diff_if_external_is_configured = false;
    cache
}

#[allow(clippy::too_many_arguments)]
fn diff_two_opt(
    lhs_location: &BStr,
    lhs_id: Option<gix::ObjectId>,
    lhs_kind: gix::index::entry::Mode,
    rhs_location: &BStr,
    rhs_id: Option<gix::ObjectId>,
    rhs_kind: gix::index::entry::Mode,
    cache: &mut gix::diff::blob::Platform,
    find: &impl gix::objs::FindObjectOrHeader,
) -> Option<gix::diff::blob::DiffLineStats> {
    cache
        .set_resource(
            lhs_id,
            lhs_kind.to_tree_entry_mode()?.kind(),
            lhs_location,
            ResourceKind::OldOrSource,
            find,
        )
        .ok()?;
    cache
        .set_resource(
            rhs_id,
            rhs_kind.to_tree_entry_mode()?.kind(),
            rhs_location,
            ResourceKind::NewOrDestination,
            find,
        )
        .ok()?;
    let mut diff_platform = gix::object::blob::diff::Platform {
        resource_cache: cache,
    };
    diff_platform.line_counts().ok().flatten()
}

fn count_lines(
    location: &BStr,
    id: Option<gix::ObjectId>,
    kind: gix::index::entry::Mode,
    cache: &mut gix::diff::blob::Platform,
    find: &impl gix::objs::FindObjectOrHeader,
) -> u32 {
    diff_two_opt(location, None, kind, location, id, kind, cache, find)
        .map_or(0, |diff| diff.insertions)
}

/// Represents the parsed output from a git diff.
#[derive(Default)]
struct GitDiff {
    added: String,
    deleted: String,
}

impl GitDiff {
    /// Returns the first capture group given a regular expression and a string.
    /// If it fails to get the capture group it will return "0".
    fn get_matched_str<'a>(diff: &'a str, re: &Regex) -> &'a str {
        match re.captures(diff) {
            Some(caps) => caps.get(1).unwrap().as_str(),
            _ => "0",
        }
    }

    /// Parses the result of 'git diff --shortstat' as a `GitDiff` struct.
    pub fn parse(diff: &str) -> Self {
        let added_re = Regex::new(r"(\d+) \w+\(\+\)").unwrap();
        let deleted_re = Regex::new(r"(\d+) \w+\(\-\)").unwrap();

        Self {
            added: Self::get_matched_str(diff, &added_re).to_owned(),
            deleted: Self::get_matched_str(diff, &deleted_re).to_owned(),
        }
    }

    pub fn get_variable(
        only_nonzero_diffs: bool,
        changed: &str,
    ) -> Option<Result<&str, StringFormatterError>> {
        if only_nonzero_diffs {
            match changed {
                "0" => None,
                _ => Some(Ok(changed)),
            }
        } else {
            Some(Ok(changed))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{format_repo_size, repo_dir_size};
    use crate::utils::{create_command, write_file};
    use std::ffi::OsStr;
    use std::fs::OpenOptions;
    use std::io::{self, Error, ErrorKind, Write};
    use std::path::Path;
    use std::process::Stdio;

    use crate::modules::git_status::tests::make_sparse;
    use crate::test::{
        BARE_GIT_PROVIDERS, COMMON_GIT_PROVIDERS, FixtureProvider, ModuleRenderer,
        config_git_repo_for_tests, fixture_repo,
    };
    use nu_ansi_term::Color;

    #[test]
    fn shows_nothing_on_empty_dir() -> io::Result<()> {
        let repo_dir = tempfile::tempdir()?;
        let path = repo_dir.path();

        let actual = render_metrics(path);

        let expected = None;

        assert_eq!(expected, actual);
        repo_dir.close()
    }

    #[test]
    fn reduced_trust_falls_back_to_gix_for_metrics() -> io::Result<()> {
        for use_git_executable in [false, true] {
            let repo_dir = create_repo_with_commit(COMMON_GIT_PROVIDERS[0])?;
            write_file(
                repo_dir.path().join("the_file"),
                "First Line\nSecond Line\nThird Line\nAdded line\n",
            )?;

            let actual = ModuleRenderer::new("git_metrics")
                .config(toml::toml! {
                    [git_metrics]
                    disabled = false
                    format = "+$added/-$deleted"
                    only_nonzero_diffs = false
                    [git_status]
                    use_git_executable = use_git_executable
                })
                .path(repo_dir.path())
                .git_trust(gix::sec::Trust::Reduced)
                .collect();

            assert_eq!(actual.as_deref(), Some("+1/-0"));
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_added_lines() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let the_file = path.join("the_file");
            let mut the_file = OpenOptions::new().append(true).open(the_file)?;
            writeln!(the_file, "Added line")?;
            the_file.sync_all()?;

            let actual = render_metrics(path);

            let expected = Some(format!("{} ", Color::Green.bold().paint("+1")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_addition() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            std::fs::write(path.join("new-file"), "new line")?;
            run_git_cmd(["add", "new-file"], Some(path), true)?;

            let actual = render_metrics(path);
            let expected = Some(format!("{} ", Color::Green.bold().paint("+1")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_rename_modification() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let the_file = path.join("the_file");
            let mut the_file = OpenOptions::new().append(true).open(the_file)?;
            writeln!(the_file, "Added line")?;
            the_file.sync_all()?;
            run_git_cmd(["add", "the_file"], Some(path), true)?;
            run_git_cmd(["mv", "the_file", "that_file"], Some(path), true)?;

            let actual = render_metrics(path);

            let expected = Some(format!("{} ", Color::Green.bold().paint("+1")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_addition_intended() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            std::fs::write(path.join("new-file"), "new line")?;
            run_git_cmd(["add", "-N", "new-file"], Some(path), true)?;

            let actual = render_metrics(path);

            let expected = Some(format!("{} ", Color::Green.bold().paint("+1")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_modification() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            std::fs::write(path.join("the_file"), "modify all")?;
            run_git_cmd(["add", "the_file"], Some(path), true)?;

            let actual = render_metrics(path);

            let expected = Some(format!(
                "{} {} ",
                Color::Green.bold().paint("+1"),
                Color::Red.bold().paint("-3")
            ));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_deleted_lines() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let file_path = path.join("the_file");
            write_file(file_path, "First Line\nSecond Line\n")?;

            let actual = render_metrics(path);

            let expected = Some(format!("{} ", Color::Red.bold().paint("-1")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_deleted_lines_of_entire_file() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            std::fs::remove_file(path.join("the_file"))?;

            let actual = render_metrics(path);

            let expected = Some(format!("{} ", Color::Red.bold().paint("-3")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_deletion() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            run_git_cmd(["rm", "the_file"], Some(path), true)?;

            let actual = render_metrics(path);
            let expected = Some(format!("{} ", Color::Red.bold().paint("-3")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_all_changes() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let file_path = path.join("the_file");
            write_file(file_path, "\nSecond Line\n\nModified\nAdded\n")?;

            let actual = render_metrics(path);

            let expected = Some(format!(
                "{} {} ",
                Color::Green.bold().paint("+4"),
                Color::Red.bold().paint("-2")
            ));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_all_changes_by_default_mode() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let file_path = path.join("the_file");
            write_file(file_path, "\nSecond Line\n\nModified\nAdded\n")?;

            let file_staged = path.join("the_file_staged");
            write_file(&file_staged, "Alpha\nBeta\nGamma\nDelta\n")?;
            run_git_cmd(["add", "the_file_staged"], Some(path), true)?;

            let actual = render_metrics(path);

            let expected = Some(format!(
                "{} {} ",
                Color::Green.bold().paint("+8"),
                Color::Red.bold().paint("-2")
            ));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_unstaged_changes_only_in_unstaged_mode() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let file_path = path.join("the_file");
            write_file(file_path, "\nSecond Line\n\nModified\nAdded\n")?;

            let file_staged = path.join("the_file_staged");
            write_file(&file_staged, "Alpha\nBeta\nGamma\nDelta\n")?;
            run_git_cmd(["add", "the_file_staged"], Some(path), true)?;

            let actual = render_metrics_unstaged(path);

            let expected = Some(format!(
                "{} {} ",
                Color::Green.bold().paint("+4"),
                Color::Red.bold().paint("-2")
            ));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_nothing_if_no_changes() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let actual = render_metrics(path);

            let expected = None;
            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn formats_repository_size_with_binary_units() {
        assert_eq!(format_repo_size(0), "0B");
        assert_eq!(format_repo_size(1024), "1.0KB");
        assert_eq!(format_repo_size(12 * 1024 * 1024), "12MB");
    }

    #[test]
    fn calculates_repository_directory_size_without_following_symlinks() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        std::fs::write(directory.path().join("object"), [0_u8; 1024])?;
        let nested = directory.path().join("nested");
        std::fs::create_dir(&nested)?;
        std::fs::write(nested.join("index"), [0_u8; 2048])?;
        let link = directory.path().join("link");
        std::fs::File::create(&link)?;
        let expected_size =
            repo_dir_size(directory.path()).expect("directory size should be available");
        std::fs::remove_file(&link)?;

        #[cfg(unix)]
        std::os::unix::fs::symlink(&nested, &link)?;
        #[cfg(windows)]
        if let Err(error) = std::os::windows::fs::symlink_dir(&nested, &link) {
            if error.kind() == io::ErrorKind::PermissionDenied {
                return Ok(());
            }
            return Err(error);
        }

        let size = repo_dir_size(directory.path()).expect("directory size should be available");
        assert_eq!(size, expected_size, "symlinks must not be followed");
        assert!(size >= 3072, "directory size should include both files");
        assert_ne!(format_repo_size(size), "0B");
        Ok(())
    }

    #[test]
    fn uses_the_common_directory_for_linked_worktrees() -> io::Result<()> {
        let repository = create_repo_with_commit(FixtureProvider::Git {
            bare: false,
            reftable: false,
        })?;
        let linked_worktree = repository.path().join("linked");

        run_git_cmd(
            [
                "worktree",
                "add",
                "--detach",
                linked_worktree.to_str().expect("path should be UTF-8"),
            ],
            Some(repository.path()),
            true,
        )?;

        let linked_repository = gix::open(&linked_worktree).expect("linked worktree should open");
        assert_ne!(linked_repository.git_dir(), linked_repository.common_dir());
        assert_eq!(
            linked_repository
                .common_dir()
                .canonicalize()
                .expect("common directory should exist"),
            repository
                .path()
                .join(".git")
                .canonicalize()
                .expect("repository git directory should exist")
        );
        assert!(
            repo_dir_size(linked_repository.git_dir())
                < repo_dir_size(linked_repository.common_dir()),
            "linked worktree metadata must be smaller than shared repository data"
        );
        Ok(())
    }

    #[test]
    fn renders_repository_size_only_when_enabled() -> io::Result<()> {
        let repo_dir = create_repo_with_commit(FixtureProvider::Git {
            bare: false,
            reftable: false,
        })?;
        let path = repo_dir.path();

        let actual = ModuleRenderer::new("git_metrics")
            .config(toml::toml! {
                [git_metrics]
                disabled = false
                show_repo_size = true
                format = "$repo_size"
            })
            .path(path)
            .collect();

        assert!(actual.is_some_and(|size| size.ends_with('B') && size != "0B"));
        repo_dir.close()?;
        Ok(())
    }

    #[test]
    fn shows_nothing_on_untracked() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();
            std::fs::write(path.join("untracked"), "a line")?;

            let actual = render_metrics(path);

            let expected = None;
            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_nothing_if_no_changes_sparse() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            make_sparse(path)?;
            let actual = render_metrics(path);

            let expected = None;
            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_all_if_only_nonzero_diffs_is_false() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let the_file = path.join("the_file");
            let mut the_file = OpenOptions::new().append(true).open(the_file)?;
            writeln!(the_file, "Added line")?;
            the_file.sync_all()?;

            let actual = ModuleRenderer::new("git_metrics")
                .config(toml::toml! {
                    [git_metrics]
                    disabled = false
                    only_nonzero_diffs = true
                })
                .path(path)
                .collect();

            let expected = Some(format!("{} ", Color::Green.bold().paint("+1")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn doesnt_generate_git_metrics_for_bare_repo() -> io::Result<()> {
        for &mode in BARE_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;

            let actual = render_metrics(repo_dir.path());
            assert_eq!(None, actual);

            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn does_generate_git_metrics_for_worktree_backed_by_bare_repo() -> io::Result<()> {
        for &mode in BARE_GIT_PROVIDERS {
            let repo_dir = fixture_repo(mode)?;
            let worktree_dir = tempfile::tempdir()?;

            create_command("git")?
                .args(["worktree", "add"])
                .arg(worktree_dir.path())
                .args(["-b", "metrics-worktree"])
                .current_dir(repo_dir.path())
                .output()?;

            let file_path = worktree_dir.path().join("readme.md");
            let mut the_file = OpenOptions::new().append(true).open(&file_path)?;
            writeln!(the_file, "Added line")?;
            the_file.sync_all()?;

            let actual = render_metrics(worktree_dir.path());
            let expected = Some(format!("{} ", Color::Green.bold().paint("+1")));

            assert_eq!(expected, actual);
            worktree_dir.close()?;
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_all_changes_with_ignored_submodules() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let file_path = path.join("the_file");
            write_file(file_path, "\nSecond Line\n\nModified\nAdded\n")?;

            let actual = ModuleRenderer::new("git_metrics")
                .config(toml::toml! {
                        [git_metrics]
                        disabled = false
                        ignore_submodules = true
                })
                .path(path)
                .collect();

            let expected = Some(format!(
                "{} {} ",
                Color::Green.bold().paint("+4"),
                Color::Red.bold().paint("-2")
            ));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn works_if_git_executable_is_used() -> io::Result<()> {
        for &mode in COMMON_GIT_PROVIDERS {
            let repo_dir = create_repo_with_commit(mode)?;
            let path = repo_dir.path();

            let file_path = path.join("the_file");
            write_file(file_path, "\nSecond Line\n\nModified\nAdded\n")?;

            let actual = ModuleRenderer::new("git_metrics")
                .config(toml::toml! {
                    [git_status]
                    use_git_executable = true
                    [git_metrics]
                    disabled = false
                })
                .path(path)
                .collect();

            let expected = Some(format!(
                "{} {} ",
                Color::Green.bold().paint("+4"),
                Color::Red.bold().paint("-2")
            ));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    fn render_metrics(path: &Path) -> Option<String> {
        ModuleRenderer::new("git_metrics")
            .config(toml::toml! {
                [git_metrics]
                disabled = false
            })
            .path(path)
            .collect()
    }

    fn render_metrics_unstaged(path: &Path) -> Option<String> {
        ModuleRenderer::new("git_metrics")
            .config(toml::toml! {
                [git_metrics]
                disabled = false
                mode = "unstaged"
            })
            .path(path)
            .collect()
    }

    fn run_git_cmd<A, S>(args: A, dir: Option<&Path>, should_succeed: bool) -> io::Result<()>
    where
        A: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = create_command("git")?;
        command
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .stdin(Stdio::null());

        if let Some(dir) = dir {
            command.current_dir(dir);
        }

        let status = command.status()?;

        if should_succeed && !status.success() {
            Err(Error::from(ErrorKind::Other))
        } else {
            Ok(())
        }
    }

    fn create_unborn_repo(sha256: bool) -> io::Result<tempfile::TempDir> {
        let repo_dir = tempfile::tempdir()?;
        let path = repo_dir.path();
        let mut git_args = vec![
            "init",
            "--quiet",
            path.to_str().expect("Path was not UTF-8"),
        ];
        if sha256 {
            git_args.push("--object-format=sha256");
        } else {
            git_args.push("--object-format=sha1");
        }

        run_git_cmd(git_args, None, true)?;
        config_git_repo_for_tests(path)?;
        run_git_cmd(["checkout", "-b", "master"], Some(path), false)?;
        Ok(repo_dir)
    }

    #[test]
    fn shows_staged_addition_on_unborn_head() -> io::Result<()> {
        for sha256 in [false, true] {
            let repo_dir = create_unborn_repo(sha256)?;
            let path = repo_dir.path();

            std::fs::write(path.join("new-file"), "new line\n")?;
            run_git_cmd(["add", "new-file"], Some(path), true)?;

            let actual = render_metrics(path);
            let expected = Some(format!("{} ", Color::Green.bold().paint("+1")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    #[test]
    fn shows_staged_addition_on_unborn_head_with_git_executable() -> io::Result<()> {
        for sha256 in [false, true] {
            let repo_dir = create_unborn_repo(sha256)?;
            let path = repo_dir.path();

            std::fs::write(path.join("new-file"), "new line\n")?;
            run_git_cmd(["add", "new-file"], Some(path), true)?;

            let actual = ModuleRenderer::new("git_metrics")
                .config(toml::toml! {
                    [git_status]
                    use_git_executable = true
                    [git_metrics]
                    disabled = false
                    mode = "all"
                })
                .path(path)
                .collect();
            let expected = Some(format!("{} ", Color::Green.bold().paint("+1")));

            assert_eq!(expected, actual);
            repo_dir.close()?;
        }
        Ok(())
    }

    fn create_repo_with_commit(provider: FixtureProvider) -> io::Result<tempfile::TempDir> {
        let repo_dir = tempfile::tempdir()?;
        let path = repo_dir.path();
        let file = repo_dir.path().join("the_file");

        // Initialize a new git repo
        run_git_cmd(
            ["init", "--quiet"]
                .into_iter()
                .chain(
                    matches!(provider, FixtureProvider::Git { reftable: true, .. })
                        .then_some("--ref-format=reftable"),
                )
                .chain(rand::random::<bool>().then_some("--object-format=sha256"))
                .chain(Some(path.to_str().expect("Path was not UTF-8"))),
            None,
            true,
        )?;

        // Set local author and repo info
        config_git_repo_for_tests(path)?;

        // Ensure on the expected branch.
        // If build environment has `init.defaultBranch` global set
        // it will default to an unknown branch, so need to make & change branch
        run_git_cmd(
            ["checkout", "-b", "master"],
            Some(path),
            // command expected to fail if already on the expected branch
            false,
        )?;

        // Write a file on master and commit it
        write_file(file, "First Line\nSecond Line\nThird Line\n")?;
        run_git_cmd(["add", "the_file"], Some(path), true)?;
        run_git_cmd(
            ["commit", "--message", "Commit A", "--no-gpg-sign"],
            Some(path),
            true,
        )?;

        Ok(repo_dir)
    }
}
