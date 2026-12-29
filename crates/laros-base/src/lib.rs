//! Foundational types shared across all Laros compiler stages.
//!
//! Keep this crate lean and dependency-light: only primitives that are
//! universally needed (`TextSize`, `TextRange`, `FilePath`, `Name`, the identity of a
//! declaration, `ItemKey`, which source characters are invisible, and how a file's bytes read
//! as text).

// Only for the features it turns on: see its `Cargo.toml`. Without this, Cargo calls it unused.
use laros_workspace_features as _;

mod arena;
mod arena_map;
mod file_path;
mod item;
mod name;
mod source_char;
mod source_text;

pub use arena::{Arena, Idx};
pub use arena_map::ArenaMap;
pub use file_path::{FilePath, FilePathError};
pub use item::{Container, ImplKey, ImportKey, ItemKey, ItemKind, ItemName};
pub use name::{Name, looks_like_a_secret};
pub use source_char::is_invisible_char;
pub use source_text::{BadUtf8, SourceText, decode_source};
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
