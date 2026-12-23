//! A busy machine, for the tests of what's measured on one.

use std::hint::black_box;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

/// Runs `f` beside twice as many busy threads as there are processors.
pub(super) fn beside_busy_threads<T>(f: impl FnOnce() -> T) -> T {
    /// Ends the busy threads even if `f` panics.
    struct EndOnDrop<'a>(&'a AtomicBool);
    impl Drop for EndOnDrop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    let is_over = AtomicBool::new(false);
    let count = thread::available_parallelism().map_or(8, |cores| cores.get() * 2);
    thread::scope(|scope| {
        let _end = EndOnDrop(&is_over);
        for _ in 0..count {
            scope.spawn(|| {
                while !is_over.load(Ordering::Relaxed) {
                    black_box((0..10_000_u64).sum::<u64>());
                }
            });
        }
        f()
    })
}
