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

/// Give each batch its own scratch space. A few batches per worker allow
/// work stealing when individual files have very different diff costs.
pub(crate) fn sum<T: Sync, U: Send + std::iter::Sum>(
    items: &[T],
    batch: impl Fn(&[T]) -> U + Sync + Send,
) -> U {
    use rayon::prelude::*;
    if items.is_empty() {
        return std::iter::empty::<U>().sum();
    }
    let Some(pool) = pool(items.len()) else {
        return batch(items);
    };
    let size = items.len().div_ceil(4 * pool.current_num_threads());
    pool.install(|| items.par_chunks(size).map(batch).sum())
}

/// Run both lookups only when requested, sharing idle render workers.
pub(crate) fn join<A: Send, B: Send>(
    (need_left, left): (bool, impl FnOnce() -> Option<A> + Send),
    (need_right, right): (bool, impl FnOnce() -> Option<B> + Send),
) -> (Option<A>, Option<B>) {
    if need_left
        && need_right
        && let Some(pool) = pool(2)
    {
        return pool.join(left, right);
    }
    (
        need_left.then(left).flatten(),
        need_right.then(right).flatten(),
    )
}
