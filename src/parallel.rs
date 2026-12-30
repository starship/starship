//! The caller always works. A nested operation can borrow unused capacity,
//! but never waits for it, even if its caller holds a lock another module needs.
//! Helpers exist only as long as their work and return capacity on unwind.

use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex};
use std::thread::{self, Scope, ScopedJoinHandle};

pub(crate) static WORKERS: LazyLock<Workers> = LazyLock::new(|| Workers::new(crate::num_threads()));

pub(crate) struct Workers {
    limit: usize,
    free: AtomicIsize,
}

struct Permit<'a>(&'a AtomicIsize);

/// Return the caller's slot while it waits for scoped helpers. If another
/// worker borrowed it, defer the next spawn until capacity is available again.
struct Waiting<'a>(&'a AtomicIsize);

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Relaxed);
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        self.0.fetch_add(1, Relaxed);
    }
}

impl Workers {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            free: AtomicIsize::new(isize::try_from(limit).unwrap_or(isize::MAX)),
        }
    }

    /// Account for a top-level caller alongside the helpers. An existing
    /// caller can always run inline, even when there is no room for helpers.
    #[must_use = "keep the reservation alive while rendering"]
    pub(crate) fn enter_render(&self) -> impl Drop + '_ {
        self.free.fetch_sub(1, Relaxed);
        Permit(&self.free)
    }

    /// Reserve capacity before spawning. The counter only tracks capacity.
    /// The scope and the work queue synchronize the actual data.
    fn spawn<'s, T: Send + 's>(
        &'s self,
        scope: &'s Scope<'s, '_>,
        work: impl FnOnce() -> T + Send + 's,
    ) -> Option<ScopedJoinHandle<'s, T>> {
        self.free
            .try_update(Relaxed, Relaxed, |n| (n > 0).then(|| n - 1))
            .ok()?;
        let permit = Permit(&self.free);
        thread::Builder::new()
            .spawn_scoped(scope, move || {
                let _permit = permit;
                work()
            })
            .inspect_err(|err| log::debug!("Rendering on fewer threads: {err}"))
            .ok()
    }

    /// Each worker takes the next input together with its unique output slot.
    /// Never hold the queue lock across a module call.
    pub(crate) fn map<T: Sync, U: Send>(&self, items: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
        if items.len() < 2 || self.free.load(Relaxed) <= 0 {
            return items.iter().map(f).collect();
        }
        let mut output: Vec<_> = items.iter().map(|_| None).collect();
        let queue = Mutex::new(items.iter().zip(&mut output));
        let work = |back| loop {
            // Adjacent modules often wait on the same repository or directory.
            let next = if back {
                queue.lock().unwrap().next_back()
            } else {
                queue.lock().unwrap().next()
            };
            let Some((item, slot)) = next else { break };
            *slot = Some(f(item));
        };
        drop(thread::scope(|scope| {
            for i in 1..items.len().min(self.limit) {
                if self.spawn(scope, move || work(i % 2 == 1)).is_none()
                    || queue.lock().unwrap().len() < 2
                {
                    break;
                }
            }
            work(false);
            self.free.fetch_add(1, Relaxed);
            Waiting(&self.free)
        }));
        output.into_iter().map(Option::unwrap).collect()
    }

    /// Each batch owns its diff caches. A second batch per worker lets fast
    /// workers pick up more files without cloning the caches for every file.
    pub(crate) fn sum<T: Sync, U: Send + std::iter::Sum>(
        &self,
        items: &[T],
        batch: impl Fn(&[T]) -> U + Sync,
    ) -> U {
        if items.is_empty() {
            return std::iter::empty::<U>().sum();
        }
        if items.len() == 1 || self.limit == 1 {
            return batch(items);
        }
        let size = items.len().div_ceil(self.limit.saturating_mul(2));
        let mut chunks = items.chunks(size);
        // Other modules may finish during the first few diffs. Recheck
        // capacity at batch boundaries instead of committing to a serial scan.
        let mut results = Vec::new();
        while self.free.load(Relaxed) <= 0 {
            let Some(chunk) = chunks.next() else {
                return results.into_iter().sum();
            };
            results.push(batch(chunk));
        }
        let chunks: Vec<_> = chunks.collect();
        results
            .into_iter()
            .chain(self.map(&chunks, |chunk| batch(chunk)))
            .sum()
    }

    /// Borrow the second lookup so the caller can still run it if spawning fails.
    pub(crate) fn join<A, B: Send>(
        &self,
        (need_left, left): (bool, impl FnOnce() -> Option<A>),
        (need_right, right): (bool, impl Fn() -> Option<B> + Sync),
    ) -> (Option<A>, Option<B>) {
        if !need_left || !need_right || self.free.load(Relaxed) <= 0 {
            return (
                need_left.then(left).flatten(),
                need_right.then(right).flatten(),
            );
        }
        thread::scope(|scope| {
            let helper = self.spawn(scope, &right);
            let a = left();
            let b = match helper {
                Some(handle) => handle
                    .join()
                    .unwrap_or_else(|e| std::panic::resume_unwind(e)),
                None => right(),
            };
            (a, b)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::sync_channel;
    use std::time::Duration;

    #[test]
    fn trivial_work_stays_on_the_caller() {
        let here = thread::current().id();
        let workers = Workers::new(8);
        let _caller = workers.enter_render();
        assert!(workers.map::<u8, ()>(&[], |_| unreachable!()).is_empty());
        assert_eq!(workers.map(&[1], |_| thread::current().id()), [here]);
        assert_eq!(workers.sum::<u8, usize>(&[], |_| unreachable!()), 0);
        let serial = Workers::new(1);
        let _caller = serial.enter_render();
        assert_eq!(serial.map(&[1, 2], |_| thread::current().id()), [here; 2]);
    }

    #[test]
    fn simultaneous_callers_share_the_worker_budget() {
        let workers = Workers::new(2);
        let _caller = workers.enter_render();
        thread::scope(|scope| {
            scope
                .spawn(|| {
                    let _caller = workers.enter_render();
                    assert!(workers.spawn(scope, || ()).is_none());
                })
                .join()
                .unwrap();
            assert!(workers.spawn(scope, || ()).is_some());
        });
    }

    #[test]
    fn a_nested_join_uses_the_last_permit() {
        let workers = Workers::new(3);
        let caller = workers.enter_render();
        let (send, recv) = sync_channel(0);
        thread::scope(|scope| {
            let helper = workers.spawn(scope, || {
                let (left, right) = workers.join(
                    (true, move || recv.recv_timeout(Duration::from_secs(5)).ok()),
                    (true, || send.send(thread::current().id()).ok()),
                );
                assert_eq!(right, Some(()));
                assert_ne!(left.unwrap(), thread::current().id());
            });
            helper.unwrap().join().unwrap();
        });
        drop(caller);
        assert_eq!(workers.free.load(Relaxed), 3);
    }

    #[test]
    fn a_busy_diff_picks_up_capacity_after_the_outer_queue_drains() {
        let workers = Workers::new(2);
        let caller = workers.enter_render();
        let (started, receiver) = std::sync::mpsc::channel();
        let receiver = Mutex::new(receiver);
        let (done, finished) = std::sync::mpsc::channel();
        let finished = Mutex::new(finished);
        let timeout = Duration::from_secs(5);
        let results = workers.map(&[0, 1], |item| {
            if *item == 0 {
                receiver.lock().unwrap().recv_timeout(timeout).unwrap();
                return 0;
            }
            let owner = thread::current().id();
            workers.sum::<_, usize>(&[0, 1, 2, 3], |batch| {
                if batch[0] == 0 {
                    // Both workers are busy until the first diff starts.
                    assert_eq!(workers.free.load(Relaxed), 0);
                    started.send(()).unwrap();
                    let start = std::time::Instant::now();
                    while workers.free.load(Relaxed) == 0 {
                        assert!(
                            start.elapsed() < timeout,
                            "caller kept its slot while joining"
                        );
                        thread::yield_now();
                    }
                } else if batch[0] == 1 {
                    let helper = finished.lock().unwrap().recv_timeout(timeout).unwrap();
                    assert_ne!(helper, owner);
                } else if batch[0] == 3 {
                    done.send(thread::current().id()).unwrap();
                }
                batch.len()
            })
        });
        assert_eq!(results, [0, 4]);
        drop(caller);
        assert_eq!(workers.free.load(Relaxed), 2);
    }

    #[test]
    fn saturated_work_runs_inline_and_unwinding_returns_capacity() {
        let workers = Workers::new(2);
        let caught = std::panic::catch_unwind(|| {
            let _caller = workers.enter_render();
            workers.join(
                (true, || Some(())),
                (true, || -> Option<()> {
                    let here = thread::current().id();
                    assert_eq!(workers.map(&[1, 2], |_| thread::current().id()), [here; 2]);
                    std::panic::resume_unwind(Box::new("worker"));
                }),
            )
        });
        assert_eq!(caught.unwrap_err().downcast_ref(), Some(&"worker"));
        assert_eq!(workers.free.load(Relaxed), 2);
    }

    #[test]
    fn nested_batches_visit_every_item_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let workers = Workers::new(4);
        let _caller = workers.enter_render();
        let visits = [const { AtomicUsize::new(0) }; 257];
        let counts = workers.map(&[0..129, 129..257], |range| {
            workers.sum::<_, usize>(&visits[range.clone()], |batch| {
                for item in batch {
                    assert_eq!(item.fetch_add(1, Ordering::Relaxed), 0);
                }
                batch.len()
            })
        });
        assert_eq!(counts, [129, 128]);
        assert!(visits.into_iter().all(|item| item.into_inner() == 1));
    }
}
