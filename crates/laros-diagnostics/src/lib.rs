//! Laros diagnostics: the one diagnostic value every stage makes, the tables of the codes, the messages
//! and the notes that hold their words, placing anchors through the source maps, BOM-aware
//! line/column mapping, nearest-name matching, and the terminal / JSON renderers.
//!
//! Per Compiler → 12. Diagnostics:
//! - A diagnostic holds no words and no position except a syntax or text anchor's range; its
//!   words come from its message's table, and its place from [`Locate`], when it's printed.
//! - Severity is settled by the invoking command (`ErrorInBuild` is a warning
//!   in `check`/`dev`/`lsp`/`test`, and an error in `build`).
//! - One diagnostic value renders consistently to terminal, `--json`, and LSP.

mod anchor;
mod code;
mod help;
mod line_map;
mod locate;
mod message;
pub mod messages;
mod model;
mod nearest;
mod note;
mod one_per_line;
mod render;
mod shown;
mod sorted_names;
mod source_line;
mod text;
pub mod words;

pub use anchor::{Anchor, BodyNode, BodyPart, BodyRef, ImportPart, ItemPart};
pub use code::{Code, CodeRow, CommandKind, SettledSeverity, Severity};
pub use line_map::{JsonRange, LineMap, LspPosition, LspRange};
pub use locate::{Locate, line_number, merge, place_all, place_text};
pub use message::{Message, MessageRow, QuickFixOf};
pub use model::{Arg, Change, Diagnostic, Edit, Link, Place};
pub use nearest::{NearestName, nearest_name, osa_distance};
pub use note::NoteId;
pub use one_per_line::one_per_line;
pub use render::{PlacedDiagnostic, PlacedLink, render_json, render_terminal, sort_placed};
pub use shown::{MessageLine, ShownCode, enough_to_show};
pub use sorted_names::SortedNames;
pub use source_line::SourceLine;
pub use text::{NoSource, Source};
