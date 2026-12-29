//! Reads `docs/design.md`: its Markdown blocks ([`scan_blocks`]), its Laros examples with the
//! messages that follow them ([`extract_from_markdown`]), and the parser entry each example is
//! written for ([`choose_entry`]).
//!
//! The rules for what an example is and what its marks mean are the document's own (Compiler →
//! 19. The tools built on the compiler → The compiler's own tests → The document, as tests;
//! Language specification → How to read this specification → Marks and examples). This crate
//! only reads: parsing the examples, taking their marks from the trees and comparing the errors
//! with them is the `doc_examples` test of `laros-syntax`.
//!
//! **No example leaves the check unnoticed.** A fence this crate can't read as one, and a tag
//! that isn't in its list, are errors of the whole document, never something it skips.
//!
//! **It depends on no crate of the compiler, and must not.** `xtask` reads the document through
//! it and also generates part of `laros-syntax`, so a dependency on `laros-syntax` here would
//! leave a syntax crate that doesn't compile with no tool to regenerate it.

// Only for the features it turns on: see its `Cargo.toml`. Without this, Cargo calls it unused.
use laros_workspace_features as _;

mod entry;
mod example;
mod extract;
mod markdown;
mod non_laros;
mod place;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

pub use entry::{Entry, choose_entry};
pub use example::{DocExample, ExtractionResult};
pub use extract::{FENCE_TAGS, extract_from_markdown};
pub use markdown::{BlockEvent, scan_blocks};
pub use non_laros::{NON_LAROS_FENCES, NonLarosEntry};
pub use place::{DESIGN_DOC_PATH, DocLine};

/// The text of the design document of the workspace at `workspace_root`.
///
/// # Errors
///
/// The file's path and why it can't be read.
pub fn read_design_doc(workspace_root: &Path) -> Result<String, String> {
    let path = workspace_root.join(DESIGN_DOC_PATH);
    fs::read_to_string(&path).map_err(|e| format!("failed to read `{}`: {e}", path.display()))
}

/// Every Laros example of the design document of the workspace at `workspace_root`, in the order
/// they're written, with the untagged fences of [`NON_LAROS_FENCES`] left out.
///
/// # Errors
///
/// The document can't be read, or holds a fence that can't be: see [`extract_from_markdown`].
pub fn design_doc_examples(workspace_root: &Path) -> Result<ExtractionResult, String> {
    extract_from_markdown(&read_design_doc(workspace_root)?, NON_LAROS_FENCES)
        .map_err(|e| format!("can't read `{DESIGN_DOC_PATH}`:\n{e}"))
}
