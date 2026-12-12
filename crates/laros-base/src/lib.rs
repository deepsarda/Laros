//! Foundational types shared across all Laros compiler stages.
//!
//! Keep this crate lean and dependency-light: only primitives that are
//! universally needed (`TextSize`, `TextRange`, `FilePath`, `Name`).

mod file_path;
mod name;

pub use file_path::{FilePath, FilePathError};
pub use name::Name;
pub use text_size::{TextLen, TextRange, TextSize};
