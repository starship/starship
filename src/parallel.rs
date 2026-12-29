//! Module rendering, independent lookups and file diffs share one work queue.
//! A private pool leaves the embedding application's Rayon configuration alone.
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::LazyLock;

/// Skip pool initialization for trivial work. A failed spawn leaves the caller
/// responsible for the same work, in order, on its own thread.
pub(crate) fn pool(items: usize) -> Option<&'static ThreadPool> {
    static POOL: LazyLock<Option<ThreadPool>> = LazyLock::new(|| {
        let threads = crate::num_rayon_threads();
        if threads == 1 {
            return None;
        }
        ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .inspect_err(|err| log::debug!("Rendering sequentially: {err}"))
            .ok()
    });
    if items < 2 { None } else { POOL.as_ref() }
}

/// Collect in input order regardless of which worker finishes first.
pub(crate) fn map<T: Sync, U: Send>(items: &[T], f: impl Fn(&T) -> U + Sync + Send) -> Vec<U> {
    use rayon::prelude::*;
    match pool(items.len()) {
        Some(pool) => pool.install(|| items.par_iter().map(f).collect()),
        None => items.iter().map(f).collect(),
    }
}
