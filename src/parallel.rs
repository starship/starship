//! The caller always works. A nested operation can borrow unused capacity,
//! but never waits for it, even if its caller holds a lock another module needs.
//! Helpers exist only as long as their work and return capacity on unwind.

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex};
use std::thread::{self, Scope, ScopedJoinHandle};

pub(crate) static WORKERS: LazyLock<Workers> =
    LazyLock::new(|| Workers::new(crate::num_rayon_threads()));

pub(crate) struct Workers {
    limit: usize,
    free: AtomicUsize,
}

struct Permit<'a>(&'a AtomicUsize);

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        self.0.fetch_add(1, Relaxed);
    }
}

impl Workers {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            free: AtomicUsize::new(limit - 1),
        }
    }

    /// Reserve capacity before spawning. The counter only tracks capacity.
    /// The scope and the work queue synchronize the actual data.
    fn spawn<'s, T: Send + 's>(
        &'s self,
        scope: &'s Scope<'s, '_>,
        work: impl FnOnce() -> T + Send + 's,
    ) -> Option<ScopedJoinHandle<'s, T>> {
        self.free
            .try_update(Relaxed, Relaxed, |n| n.checked_sub(1))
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
        if items.len() < 2 || self.free.load(Relaxed) == 0 {
            return items.iter().map(f).collect();
        }
        let mut output: Vec<_> = items.iter().map(|_| None).collect();
        let queue = Mutex::new(items.iter().zip(&mut output));
        let work = || loop {
            let next = queue.lock().unwrap().next();
            let Some((item, slot)) = next else { break };
            *slot = Some(f(item));
        };
        thread::scope(|scope| {
            for _ in 1..items.len().min(self.limit) {
                if self.spawn(scope, work).is_none() || queue.lock().unwrap().len() < 2 {
                    break;
                }
            }
            work();
        });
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
        if items.len() == 1 || self.free.load(Relaxed) == 0 {
            return batch(items);
        }
        let size = items.len().div_ceil(self.limit.saturating_mul(2));
        let chunks: Vec<_> = items.chunks(size).collect();
        self.map(&chunks, |chunk| batch(chunk)).into_iter().sum()
    }

    /// Borrow the second lookup so the caller can still run it if spawning fails.
    pub(crate) fn join<A, B: Send>(
        &self,
        (need_left, left): (bool, impl FnOnce() -> Option<A>),
        (need_right, right): (bool, impl Fn() -> Option<B> + Sync),
    ) -> (Option<A>, Option<B>) {
        if !need_left || !need_right || self.free.load(Relaxed) == 0 {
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
        assert!(workers.map::<u8, ()>(&[], |_| unreachable!()).is_empty());
        assert_eq!(workers.map(&[1], |_| thread::current().id()), [here]);
        assert_eq!(workers.sum::<u8, usize>(&[], |_| unreachable!()), 0);
        assert_eq!(
            Workers::new(1).map(&[1, 2], |_| thread::current().id()),
            [here; 2]
        );
    }

    #[test]
    fn a_nested_join_uses_the_last_permit() {
        let workers = Workers::new(3);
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
        assert_eq!(workers.free.load(Relaxed), 2);
    }

    #[test]
    fn saturated_work_runs_inline_and_unwinding_returns_capacity() {
        let workers = Workers::new(2);
        let caught = std::panic::catch_unwind(|| {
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
        assert_eq!(workers.free.load(Relaxed), 1);
    }

    #[test]
    fn nested_batches_visit_every_item_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let workers = Workers::new(4);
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
