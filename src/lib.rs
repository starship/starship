#![warn(clippy::disallowed_methods)]

#[macro_use]
extern crate shadow_rs;

use std::thread::available_parallelism;

shadow!(shadow);

// Lib is present to allow for benchmarking
pub mod bug_report;
pub mod config;
pub mod configs;
pub mod configure;
pub mod context;
pub mod formatter;
pub mod init;
pub mod logger;
pub mod module;
mod modules;
mod painted;
mod parallel;
pub mod print;
mod segment;
pub mod stream;
mod utils;

#[cfg(test)]
mod test;

/// Return the number of threads starship should use, if configured.
pub fn num_configured_starship_threads() -> Option<usize> {
    std::env::var("STARSHIP_NUM_THREADS")
        .ok()
        .and_then(|s| s.parse().ok())
}

/// Return the render thread limit. Kept for users of the library API.
pub fn num_rayon_threads() -> usize {
    num_threads()
}

pub(crate) fn num_threads() -> usize {
    thread_count(num_configured_starship_threads(), || {
        available_parallelism().map_or(1, usize::from)
    })
}

fn thread_count(configured: Option<usize>, cores: impl FnOnce() -> usize) -> usize {
    match configured {
        Some(0) => cores(),
        Some(n) => n,
        None => cores().min(8),
    }
}

#[test]
fn explicit_thread_counts_override_the_default_cap() {
    for (configured, expected) in [(None, 8), (Some(0), 16), (Some(1), 1), (Some(12), 12)] {
        assert_eq!(thread_count(configured, || 16), expected);
    }
    assert_eq!(thread_count(None, || 2), 2);
}

/// Prevent child processes on Windows from inheriting Starship's standard handles.
pub fn disable_stdio_handle_inheritance() {
    utils::process::disable_stdio_handle_inheritance();
}
