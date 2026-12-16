use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{io, thread};

use gix::error::{OptionExt, ResultExt, bail, message};
use gix::fsmonitor::{daemon, server, server::ipc};
use gix::submodule::config::Ignore;
use process_control::{ChildExt, Control};

pub(super) fn refresh(journal_max_age: u64, submodules: bool) -> gix::Result<()> {
    let Some(repo) = open_refresh_repo(Path::new("."))? else {
        return Ok(());
    };
    let context = repo.fsmonitor_server_context()?;
    refresh_repository(&repo, context, journal_max_age, submodules)
}

fn refresh_repository(
    repo: &gix::Repository,
    context: server::Context,
    journal_max_age: u64,
    submodules: bool,
) -> gix::Result<()> {
    let worktree = context.worktree.clone();
    let result = start_or_refresh(repo, context, journal_max_age);
    if submodules && let Some(modules) = repo.submodules()? {
        let config = repo.config_snapshot();
        let key = &gix::config::tree::Diff::IGNORE_SUBMODULES;
        let global_ignore = config
            .plumbing()
            .string_filter(key, gix::config::section::is_trusted)
            .and_then(|value| key.try_into_ignore(value).ok());
        for module in modules {
            let refresh = || -> gix::Result<()> {
                let ignore = match global_ignore {
                    Some(ignore) => ignore,
                    None => module.ignore()?.unwrap_or_default(),
                };
                if !matches!(ignore, Ignore::All | Ignore::Dirty)
                    && module.index_id()?.is_some()
                    && module.state()?.worktree_checkout
                    && let Some(nested) = module.open()?
                    && refresh_allowed(&nested)
                {
                    let context = nested.fsmonitor_server_context()?;
                    // Restrict recursion to real descendants of the current checkout.
                    if context.worktree != worktree && context.worktree.starts_with(&worktree) {
                        refresh_repository(&nested, context, journal_max_age, true)?;
                    }
                }
                Ok(())
            };
            if let Err(err) = refresh() {
                eprintln!(
                    "Filesystem monitor refresh for submodule {} failed: {err}",
                    module.name()
                );
            }
        }
    }
    result
}

fn start_or_refresh(
    repo: &gix::Repository,
    context: server::Context,
    journal_max_age: u64,
) -> gix::Result<()> {
    let endpoint = context.endpoint.clone();
    if !ipc::is_running(&endpoint)? {
        let options = repo.fsmonitor_daemon_options()?;
        let git_dir = repo.current_dir().join(repo.git_dir());
        let result = daemon::execute(
            context,
            &git_dir,
            daemon::Command::Start {
                idle_timeout: 20 * 60,
            },
            options,
            io::sink(),
            || false,
            |_| {
                Ok(vec![
                    "fsmonitor-daemon".into(),
                    "--journal-max-age".into(),
                    journal_max_age.to_string().into(),
                ])
            },
        );
        if let Err(err) = result
            && !ipc::is_running(&endpoint)?
        {
            return Err(err);
        }
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match daemon::request_status_refresh(&endpoint, remaining) {
            Ok(true) => return Ok(()),
            // Git's daemon supplies checkpoints without handling Starship's refresh request.
            Ok(false) => return refresh_index(repo),
            Err(err) if Instant::now() >= deadline => return Err(err),
            Err(_) => thread::sleep(Duration::from_millis(10)),
        }
    }
}

pub(super) fn serve(
    idle_timeout: u64,
    journal_max_age: u64,
    ready_file: Option<&Path>,
) -> gix::Result<()> {
    let repo =
        gix::ThreadSafeRepository::discover_with_environment_overrides(".")?.to_thread_local();
    let daemon_options = repo.fsmonitor_daemon_options()?;
    let context = repo.fsmonitor_server_context()?;
    let worktree = context.worktree.clone();
    drop(repo);

    thread::scope(|scope| {
        let mut job = None::<thread::ScopedJoinHandle<'_, ()>>;
        let mut refresh = || {
            if job.as_ref().is_some_and(|job| !job.is_finished()) {
                return;
            }
            if let Some(finished) = job.take() {
                let _ = finished.join();
            }
            match thread::Builder::new()
                .name("starship git status refresh".into())
                .spawn_scoped(scope, || {
                    let result = open_refresh_repo(&worktree)
                        .and_then(|repo| repo.as_ref().map_or(Ok(()), refresh_index));
                    if let Err(err) = result {
                        eprintln!("Filesystem monitor status refresh failed: {err}");
                    }
                }) {
                Ok(started) => job = Some(started),
                Err(err) => eprintln!("Unable to start filesystem monitor status refresh: {err}"),
            }
        };
        let options = server::Options {
            allow_remote: daemon_options.allow_remote,
            idle_timeout: (idle_timeout != 0).then(|| Duration::from_secs(idle_timeout)),
            journal_max_age: (journal_max_age != 0).then(|| Duration::from_secs(journal_max_age)),
            ..Default::default()
        };
        daemon::serve(context, options, ready_file, || false, Some(&mut refresh))
    })
}

pub(super) fn query(version: u8, token: &OsStr) -> gix::Result<()> {
    if version != 2 {
        bail!(message("expected filesystem monitor hook protocol 2"));
    }
    gix::ThreadSafeRepository::discover_with_environment_overrides(".")?
        .to_thread_local()
        .fsmonitor_daemon_execute(
            daemon::Command::Query {
                token: token.as_encoded_bytes().into(),
            },
            io::stdout().lock(),
            || false,
            |_| unreachable!("querying a running daemon does not start a child"),
        )
}

fn open_refresh_repo(worktree: &Path) -> gix::Result<Option<gix::Repository>> {
    let repo =
        gix::ThreadSafeRepository::discover_with_environment_overrides(worktree)?.to_thread_local();
    Ok(refresh_allowed(&repo).then_some(repo))
}

fn refresh_allowed(repo: &gix::Repository) -> bool {
    let config = repo.config_snapshot();
    let config = config.plumbing();
    let fsmonitor = config.boolean_filter(
        gix::config::tree::Core::FS_MONITOR,
        gix::config::section::is_trusted,
    );
    let optional_locks = config.boolean_filter(
        gix::config::tree::gitoxide::Core::OPTIONAL_LOCKS,
        gix::config::section::is_trusted,
    );
    repo.git_dir_trust() == gix::sec::Trust::Full
        && matches!(fsmonitor, Ok(None | Some(true)))
        && repo.index_path() == repo.current_dir().join(repo.git_dir()).join("index")
        && optional_locks.is_ok_and(|value| value.unwrap_or(true))
}

fn refresh_index(repo: &gix::Repository) -> gix::Result<()> {
    let worktree = repo
        .workdir()
        .ok_or_raise(|| message("a worktree is required to refresh status"))?;
    // A child lets us bound refreshes even when a worktree filter blocks.
    let mut command = Command::try_from(
        gix::command::prepare(std::env::current_exe().or_error()?)
            .with_context(repo.command_context()?)
            .arg("fsmonitor-update-index"),
    )?;
    let result = command
        .current_dir(repo.current_dir().join(worktree))
        .env("GIT_COMMON_DIR", repo.current_dir().join(repo.common_dir()))
        .env("GIT_OPTIONAL_LOCKS", "1")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_ALLOW_PROTOCOL", "")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .or_error()?
        .controlled()
        .time_limit(Duration::from_secs(60))
        .terminate_for_timeout()
        .wait()
        .or_error()?;
    if !result.is_some_and(|status| status.success()) {
        bail!(message("Gitoxide could not complete the status refresh"));
    }
    Ok(())
}

pub(super) fn update_index() -> gix::Result<()> {
    let Some(mut repo) = open_refresh_repo(Path::new("."))? else {
        return Ok(());
    };
    let enable_untracked = matches!(
        repo.config_snapshot().plumbing().boolean_filter(
            gix::config::tree::Core::UNTRACKED_CACHE,
            gix::config::section::is_trusted,
        ),
        Ok(None)
    );
    let mut config = repo.config_snapshot_mut();
    config.append_config(
        [
            "gitoxide.fsmonitor.allowExternalCommands=false",
            "core.fsmonitor=true",
        ]
        .into_iter()
        .chain(enable_untracked.then_some("core.untrackedCache=true")),
        gix::config::Source::Api,
    )?;
    config.commit()?;

    let index = starship::context::index_for_status(repo.clone())?;
    let tree_id = if index.tree().is_none() && !index.is_sparse() {
        repo.head_tree_id().ok().map(gix::Id::detach)
    } else {
        None
    };
    let status = repo
        .status(gix::progress::Discard)?
        .index(index.into())
        .index_worktree_submodules(None)
        .dirwalk_options(|options| options.allow_untyped_untracked(true));
    // Populate a missing cache-tree once. Ordinary refreshes only compare the worktree.
    let outcome = if let Some(tree_id) = tree_id {
        let mut iter = status
            .head_tree(tree_id)
            .skip_tree_index_if_unchanged(true)
            .tree_index_track_renames(gix::status::tree_index::TrackRenames::Disabled)
            .into_iter(None)?;
        iter.try_for_each(|item| item.map(drop))?;
        iter.into_outcome()
    } else {
        let mut iter = status.into_index_worktree_iter(None)?;
        iter.try_for_each(|item| item.map(drop))?;
        iter.into_outcome()
    };
    outcome
        .ok_or_raise(|| message("Gitoxide status did not complete"))?
        .write_changes()
        .transpose()?;
    Ok(())
}

pub(super) fn report_error(result: gix::Result<()>) {
    if let Err(err) = result {
        eprintln!("Filesystem monitor failed: {err}");
        // A failed index commit can keep the lock alive inside its error.
        drop(err);
        std::process::exit(1);
    }
}
