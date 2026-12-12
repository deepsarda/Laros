//! Position-free High-Level IR (`ItemTree`, `Body`, `FileExports`, `FileScope`,
//! `ProjectModules`, `BodyResolution`, `BodyKinds`, `StyleCss`, `docs`) for Laros.
//!
//! Invariant: No byte offset, span, or `SyntaxNodePtr` is ever stored inside
//! `ItemTree`, `Body`, `FileExports`, `FileScope`, `BodyResolution`, or `BodyKinds`.
//! Source mappings live strictly in `ItemSourceMap`, `BodySourceMap`, and `StyleCss`.

mod body;
mod exports;
mod file_kind;
mod item_tree;
mod literal;
mod resolve;
mod scope;
mod std_lib;
mod style_css;

pub use body::{
    AssignOp, Attr, AttrPart, AttrPrefix, AttrValue, BinaryOp, Block, BlockId, BlockRole, Body,
    BodyDiagnostic, BodySourceMap, CallArg, Element, ElementId, ElseBranch, Expr, ExprId,
    HeadEntry, InnerBody, InnerBodyId, InnerBodyOrigin, Local, LocalId, LocalOrigin, MarkupChild,
    MatchArm, MatchArmBody, Pat, PatId, Path, SignatureEntries, Stmt, StmtId, StrPart, StyleId,
    StyleRef, TimerKind, TypeRef, TypeRefId, UnaryOp, ValueKind, lower_body, lower_signature_body,
};
pub use exports::{
    ExportEntry, ExportVisibility, FileExports, compute_file_exports, is_visible_to,
};
pub use file_kind::{FileKind, FileKindResult, classify_file_kind};
pub use item_tree::{
    EnvDeclSummary, ImplKey, Import, ImportKind, ImportSource, ImportSpec, Item, ItemKey, ItemKind,
    ItemSourceMap, ItemTree, Shared, SignatureText, docs_for_item, lower_item_tree,
};
pub use literal::{
    DurationUnit, Literal, MultilineStringError, NumberBits, RawStrPart, SizeUnit,
    decode_duration_token, decode_escape, decode_number_token, decode_percent_token,
    decode_size_token, dedent_multiline_parts, normalize_markup_text,
};
pub use resolve::{
    BodyKind, BodyKinds, BodyResolution, Resolution, ResolveAnchor, ResolveDiagnostic,
    compute_body_kinds, resolve_body, resolve_signature_body,
};
pub use scope::{
    AssetKind, DbLookup, DbModuleInfo, EnvVarInfo, FileBinding, FileScope, ImportTarget,
    ProjectModules, ScopeDiagAnchor, ScopeDiagnostic, resolve_file_scope,
    resolve_file_scope_with_lookup,
};
pub use std_lib::{
    StdId, StdKind, all_std_names, is_std_module_name, lookup_replaced_js_builtin, lookup_std,
};
pub use style_css::{OffsetSegment, StyleCss};
