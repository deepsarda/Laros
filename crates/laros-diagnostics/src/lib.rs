//! Laros diagnostic model, code table, BOM-aware line/column mapping,
//! nearest-name matching, and terminal (`miette`) / JSON renderers.
//!
//! Per `docs/design.md` (Compiler -> 12. Diagnostics):
//! - Diagnostics store no rendered prose and no line/column numbers; positions
//!   are resolved only at collection/rendering time.
//! - Severity is settled by the invoking command (`ErrorInBuild` is a warning
//!   in `check`/`dev`/`lsp`/`test`, and an error in `build`).
//! - One diagnostic value renders consistently to terminal, `--json`, and LSP.

mod code;
mod line_map;
mod model;
mod nearest;
mod render;

pub use code::{Code, CodeRow, CommandKind, SettledSeverity, Severity};
pub use line_map::{JsonRange, LineMap, LspPosition, LspRange};
pub use model::{Anchor, Arg, Change, Diagnostic, Edit, ItemPart, Link, Place};
pub use nearest::{nearest_name, osa_distance};
pub use render::{
    PlacedDiagnostic, PlacedLink, merge_and_sort, render_json, render_terminal, render_text,
};
