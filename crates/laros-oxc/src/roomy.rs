//! Room for a parser that calls itself for each level of a text and never checks how deep it is.

use std::thread;

/// What reading a text needs that nests nothing.
const ROOM: usize = 1024 * 1024;

/// Runs `read` on a stack that's large enough for a text of `levels`, each of which takes `per_level` bytes of it at
/// most. Only the part that's used takes memory. `None` where the system doesn't give a stack that large.
pub(crate) fn with_room_for<T: Send>(
    levels: usize,
    per_level: usize,
    read: impl FnOnce() -> T + Send,
) -> Option<T> {
    let room = levels.saturating_mul(per_level).saturating_add(ROOM);
    thread::scope(|scope| {
        let started = thread::Builder::new().stack_size(room);
        let reader = started.spawn_scoped(scope, read).ok()?;
        match reader.join() {
            Ok(value) => Some(value),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}
