//! Tracked front-end Salsa queries (`docs/design.md:28957-28974`).

mod diagnostics;
mod hir;
mod syntax;

pub use diagnostics::front_end_diagnostics;
pub use hir::{
    body, body_kinds, body_resolution, body_source_map, docs, file_exports, file_item_source_map,
    file_items, file_scope, project_modules, signature_body, signature_body_source_map,
    signature_resolution, style_css,
};
pub use syntax::{file_at, file_kind, parse, validate};
