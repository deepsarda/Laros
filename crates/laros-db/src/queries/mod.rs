//! Tracked front-end Salsa queries (Compiler → 10. The front end → Queries, and what an edit rebuilds).

mod diagnostics;
mod files;
pub mod graph;
mod hir;
mod markup;
mod names_elsewhere;
mod project;
mod renames;
mod syntax;
mod types;
mod types_of_params;

// The queries that read a file as Laros are keyed by its `SourceFile`, as salsa needs, and are
// reached from outside the crate only through `crate::laros_file`, whose functions take a
// `LarosFile`.
pub use diagnostics::{
    as_shown, placed_diagnostics, project_and_route_diagnostics, shown_diagnostics,
    shown_in_project, suppress_allowed_diagnostics as suppress_allowed,
};
pub(crate) use diagnostics::{file_diagnostics, front_end_diagnostics};
pub(crate) use files::line_map;
pub use files::{content_files, file_at, files_in};
pub use hir::{
    body, body_kinds, body_resolution, body_source_map, docs, item, signature_body,
    signature_body_source_map, signature_resolution, style_css,
};
pub(crate) use hir::{
    file_exports, file_item_source_map, file_items, file_scope, file_scope_errors,
};
pub use markup::{fit_checks, markup_shape, parse_back, unfit_in, written_markup};
pub use names_elsewhere::{declared_names, diagnostics_in_project, files_with_name};
pub use project::{destination_names, env_names, project_modules};
pub use syntax::file_kind;
pub(crate) use syntax::{parse, token_list, validate};
pub use types::{
    decl_checks, impls_of, infer, inhabited, match_report, package_exports, provided, signature,
    signed_in, type_decl,
};
