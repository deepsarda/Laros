//! Room for a parser that calls itself for each level of a text and never checks how deep it is.

use std::thread;

/// How much of the stack Oxc takes for one byte of a text, at most. In a debug build it was 5.1 kB, for 4,000 `(`:
/// the most among more than 80 texts, each with another construct in itself.
const ROOM_PER_BYTE: usize = 16 * 1024;

/// What reading a text needs that nests nothing.
const ROOM: usize = 1024 * 1024;

/// Runs `read` on a stack that's large enough for any `text`. Only the part that's used takes memory. `None` where
/// the system doesn't give a stack that large.
pub(crate) fn with_room_for<T: Send>(text: &str, read: impl FnOnce() -> T + Send) -> Option<T> {
    let room = text
        .len()
        .saturating_mul(ROOM_PER_BYTE)
        .saturating_add(ROOM);
    thread::scope(|scope| {
        let started = thread::Builder::new().stack_size(room);
        let reader = started.spawn_scoped(scope, read).ok()?;
        match reader.join() {
            Ok(value) => Some(value),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}
