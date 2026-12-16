//! Maps positions at once on a pool of threads that one map has at a time.
//!
//! A Paralight pool runs a pipeline only while mutably borrowed, so rather than
//! sit behind a lock, the pool sits in a slot: a map takes it out and puts it
//! back with an atomic swap each way. A map that finds the slot empty, as one
//! within another always does, maps on its own thread, the pool's threads all
//! busy with the map it is part of anyway.

use paralight::prelude::*;
use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};
use std::panic::{self, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::thread;

/// Runs `job` for each position below `count` on the pool, built with
/// `threads` threads if no map has built it, returning once all have: each
/// hands on what it makes as it does, rather than waiting for the rest.
pub fn for_each(threads: usize, count: usize, job: impl Fn(usize) + Sync) {
    match Lent::take(threads) {
        Some(mut pool) => {
            map_on(&mut pool, count, |_: &mut Option<()>, position| {
                job(position)
            });
        }
        None => (0..count).for_each(job),
    }
}

/// `f` of each position below `count`, in order.
pub fn map<U: Send>(count: usize, f: impl Fn(usize) -> U + Sync) -> Vec<U> {
    map_init(count, || (), |(), position| f(position))
}

/// `f` of each position below `count`, in order, each given the state of the
/// thread it maps on, which `init` makes once the thread has a position.
pub fn map_init<S, U: Send>(
    count: usize,
    init: impl Fn() -> S + Sync,
    f: impl Fn(&mut S, usize) -> U + Sync,
) -> Vec<U> {
    let map = |state: &mut Option<S>, position| f(state.get_or_insert_with(&init), position);
    // A pool of one thread maps no faster than this one does.
    if count > 1
        && crate::num_threads() != 1
        && let Some(mut pool) = Lent::take(crate::num_threads())
    {
        return map_on(&mut pool, count, map);
    }
    let mut state = None;
    (0..count)
        .map(|position| map(&mut state, position))
        .collect()
}

/// `map` of each position below `count` on `pool`, in order, a panic
/// unwinding here: a pool never gets back a thread a panic unwinds.
fn map_on<S, U: Send>(
    pool: &mut ThreadPool,
    count: usize,
    map: impl Fn(&mut Option<S>, usize) -> U + Sync,
) -> Vec<U> {
    let mapped: Vec<thread::Result<U>> = (0..count)
        .into_par_iter()
        .map_init(
            || None,
            |state, position| panic::catch_unwind(AssertUnwindSafe(|| map(state, position))),
        )
        .with_thread_pool(pool)
        .collect();
    mapped
        .into_iter()
        .map(|mapped| mapped.unwrap_or_else(|panic| panic::resume_unwind(panic)))
        .collect()
}

/// `f` of each position below `count`, in order, at once: each but the first
/// on a thread of its own rather than the pool's, for lookups that wait more
/// than they compute, which so overlap however busy the pool is.
pub fn overlap<U: Send>(count: usize, f: impl Fn(usize) -> U + Sync) -> Vec<U> {
    thread::scope(|scope| {
        let f = &f;
        let rest: Vec<_> = (1..count)
            .map(|position| {
                let spawned = thread::Builder::new().spawn_scoped(scope, move || f(position));
                (position, spawned)
            })
            .collect();
        let first = (count > 0).then(|| f(0));
        first
            .into_iter()
            .chain(rest.into_iter().map(|(position, spawned)| {
                match spawned {
                    Ok(thread) => thread
                        .join()
                        .unwrap_or_else(|panic| panic::resume_unwind(panic)),
                    Err(_) => f(position),
                }
            }))
            .collect()
    })
}

/// The pool between maps: none before the first, then the one it built.
static POOL: AtomicPtr<ThreadPool> = AtomicPtr::new(ptr::null_mut());

/// The slot while a map has the pool: an address no pool has.
const LENT: *mut ThreadPool = ptr::without_provenance_mut(1);

// The slot hands the pool from one thread to another.
const _: () = {
    const fn send<T: Send>() {}
    send::<ThreadPool>();
};

/// The pool, which no map but the one holding it has.
struct Lent(ManuallyDrop<Box<ThreadPool>>);

impl Lent {
    /// Takes the pool out of its slot, built with `threads` threads the first
    /// time, unless another map has it.
    fn take(threads: usize) -> Option<Self> {
        let pool = POOL.swap(LENT, Ordering::Acquire);
        let pool = if pool == LENT {
            return None;
        } else if pool.is_null() {
            Box::new(
                ThreadPoolBuilder {
                    // Zero threads, as elsewhere in Starship, are one per core.
                    num_threads: ThreadCount::try_from(threads)
                        .unwrap_or(ThreadCount::AvailableParallelism),
                    range_strategy: RangeStrategy::WorkStealing,
                    cpu_pinning: CpuPinningPolicy::No,
                }
                .build(),
            )
        } else {
            // SAFETY: Any other address in the slot is that of a pool a `Lent`
            // leaked there, which swapping `LENT` in gave this thread alone.
            unsafe { Box::from_raw(pool) }
        };
        Some(Self(ManuallyDrop::new(pool)))
    }
}

impl Deref for Lent {
    type Target = ThreadPool;

    fn deref(&self) -> &ThreadPool {
        &self.0
    }
}

impl DerefMut for Lent {
    fn deref_mut(&mut self) -> &mut ThreadPool {
        &mut self.0
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        // SAFETY: Nothing uses `self.0` after this.
        let pool = unsafe { ManuallyDrop::take(&mut self.0) };
        POOL.store(Box::into_raw(pool), Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::time::{Duration, Instant};

    fn pool_of_two() -> ThreadPool {
        ThreadPoolBuilder {
            num_threads: ThreadCount::try_from(2).unwrap(),
            range_strategy: RangeStrategy::WorkStealing,
            cpu_pinning: CpuPinningPolicy::No,
        }
        .build()
    }

    /// Whether `count` threads all reached this within a second.
    fn met(arrived: &AtomicUsize, count: usize) -> bool {
        arrived.fetch_add(1, Ordering::SeqCst);
        let deadline = Instant::now() + Duration::from_secs(1);
        while arrived.load(Ordering::SeqCst) < count && Instant::now() < deadline {
            thread::yield_now();
        }
        arrived.load(Ordering::SeqCst) == count
    }

    #[test]
    fn maps_in_order_making_a_state_per_thread() {
        for count in [0, 1, 2, 100] {
            let made = AtomicUsize::new(0);
            let mapped = map_init(
                count,
                || made.fetch_add(1, Ordering::SeqCst),
                |_, position| position * 2,
            );
            assert_eq!(
                (0..count).map(|position| position * 2).collect::<Vec<_>>(),
                mapped
            );
            assert!(made.into_inner() <= count.min(crate::num_threads().max(1)));
        }
    }

    #[test]
    fn maps_at_once_on_a_pool() {
        let arrived = AtomicUsize::new(0);
        let met = map_on(&mut pool_of_two(), 2, |_: &mut Option<()>, _| {
            met(&arrived, 2)
        });
        assert_eq!([true, true], met.as_slice());
    }

    #[test]
    fn a_map_while_another_has_the_pool_maps_on_its_own_thread() {
        let take = || Lent::take(crate::num_threads());
        let held = std::iter::repeat_with(take).find_map(|pool| pool);
        assert!(take().is_none(), "the pool is lent once at a time");
        let threads = map_init(2, || (), |(), _| thread::current().id());
        assert_eq!([thread::current().id(); 2], threads.as_slice());
        drop(held);
    }

    #[test]
    fn a_panic_unwinds_where_mapped_from() {
        let mut pool = pool_of_two();
        let panicked = panic::catch_unwind(AssertUnwindSafe(|| {
            map_on(&mut pool, 3, |_: &mut Option<()>, position| {
                assert_ne!(1, position, "mapping 1");
            })
        }));
        let panic = panicked.expect_err("mapping 1 panics");
        assert!(
            panic
                .downcast_ref::<String>()
                .unwrap()
                .contains("mapping 1")
        );

        let mapped = map_on(&mut pool, 3, |_: &mut Option<()>, position| position);
        assert_eq!([0, 1, 2], mapped.as_slice(), "the pool keeps its threads");
    }

    #[test]
    fn overlaps_every_position_at_once_in_order() {
        let arrived = AtomicUsize::new(0);
        assert_eq!([true; 3], overlap(3, |_| met(&arrived, 3)).as_slice());
        assert_eq!([0, 2, 4], overlap(3, |position| position * 2).as_slice());

        let panicked = panic::catch_unwind(|| overlap(2, |position| assert_ne!(1, position)));
        assert!(panicked.is_err(), "a panic unwinds where overlapped from");
    }
}
