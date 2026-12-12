//! Foundational types shared across all Laros compiler stages.
//!
//! Keep this crate lean and dependency-light: only primitives that are
//! universally needed (`TextSize`, `TextRange`, `FilePath`, `Name`).

mod arena;
mod file_path;
mod name;

pub use arena::{Arena, Idx};
pub use file_path::{FilePath, FilePathError};
pub use name::Name;
pub use text_size::{TextLen, TextRange, TextSize};

/// Ensures at least 64 KiB of remaining stack space before calling `f`,
/// growing onto a 1 MiB heap segment if needed.
///
/// Isolates `stacker` in `laros-base` (Rule 2) so both `laros-syntax` and
/// `laros-hir` guard deep recursion uniformly without depending on `stacker` directly.
#[inline]
pub fn maybe_grow<R>(f: impl FnOnce() -> R) -> R {
    stacker::maybe_grow(64 * 1024, 1024 * 1024, f)
}

/// Executes `f` on a fresh stack segment of at least `stack_size` bytes.
#[inline]
pub fn grow<R>(stack_size: usize, f: impl FnOnce() -> R) -> R {
    stacker::grow(stack_size, f)
}
