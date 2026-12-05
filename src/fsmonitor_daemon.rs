use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;
use std::{io, thread};

use gix::error::{OptionExt, ResultExt, bail, message};
use gix::fsmonitor::{daemon, server, server::ipc};
use process_control::{ChildExt, Control};

pub(super) fn refresh(journal_max_age: u64) -> gix::Result<()> {
    let Some(repo) = open_refresh_repo(Path::new("."))? else {
        return Ok(());
    };
    let context = repo.fsmonitor_server_context()?;
    let endpoint = context.endpoint.clone();
    if !ipc::is_running(&endpoint)? {
        let options = repo.fsmonitor_daemon_options()?;
        let git_dir = repo.current_dir().join(repo.git_dir());
        drop(repo);
        daemon::execute(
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
        )?;
    }
    daemon::request_status_refresh(&endpoint, Duration::from_secs(1))?;
    Ok(())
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
                    if let Err(err) = refresh_index(&worktree) {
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
    Ok((repo.git_dir_trust() == gix::sec::Trust::Full
        && matches!(fsmonitor, Ok(None | Some(true)))
        && repo.index_path() == repo.current_dir().join(repo.git_dir()).join("index")
        && optional_locks.is_ok_and(|value| value.unwrap_or(true)))
    .then_some(repo))
}

fn refresh_index(worktree: &Path) -> gix::Result<()> {
    let Some(repo) = open_refresh_repo(worktree)? else {
        return Ok(());
    };
    let executable = std::env::current_exe().or_error()?;
    let executable = dunce::simplified(&executable)
        .to_str()
        .ok_or_raise(|| message("the monitor hook executable path must be UTF-8"))?;
    // Hook v2 lets Git refresh both index extensions on platforms without its native daemon.
    let hook = format!(
        "core.fsmonitor={} fsmonitor-query",
        shell_words::quote(executable)
    );
    let git =
        which::which("git").or_raise(|| message("finding Git to refresh the status cache"))?;
    let mut command = Command::try_from(
        gix::command::prepare(git)
            .with_context(repo.command_context()?)
            .args([
                "-c",
                &hook,
                "-c",
                "core.fsmonitorHookVersion=2",
                "status",
                "--porcelain=2",
                "--ignore-submodules=all",
            ]),
    )?;
    let result = command
        .current_dir(worktree)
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
        bail!(message("Git could not complete the status refresh"));
    }
    Ok(())
}

pub(super) fn report_error(result: gix::Result<()>) {
    if let Err(err) = result {
        eprintln!("Filesystem monitor failed: {err}");
        std::process::exit(1);
    }
}
