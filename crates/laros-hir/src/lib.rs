//! Position-free High-Level IR (`ItemTree`, `Body`, `FileExports`, `FileScope`,
//! `ProjectModules`, `BodyResolution`, `BodyKinds`, `StyleCss`, `docs`) for Laros.
//!
//! Invariant: No byte offset, span, or `SyntaxNodePtr` is ever stored inside
//! `ItemTree`, `Body`, `FileExports`, `FileScope`, `BodyResolution`, or `BodyKinds`.
//! Source mappings live strictly in `ItemSourceMap`, `BodySourceMap`, and `StyleCss`.

mod body;
mod body_kinds;
mod database_name;
mod declared;
mod declared_names;
mod exports;
mod file_kind;
mod item_tree;
mod literal;
mod misplaced;
mod new_import;
mod resolve;
mod scope;
mod settings;
mod std_lib;
mod style_css;

/// An exhaustive, stack-safe visitor over a [`Body`]: override the hooks you need and call the
/// matching `walk_*` function for the default recursion.
pub mod visit {
    pub use crate::body::visit::{
        BodyVisitor, walk_block, walk_body, walk_element, walk_expr, walk_inner_body, walk_pat,
        walk_signature_entries, walk_stmt, walk_type_ref,
    };
}

pub use body::{
    AssignOp, Attr, AttrArgs, AttrPart, AttrPrefix, AttrValue, BinaryOp, Block, BlockId, BlockRole,
    Body, BodyDiagnostic, BodyOwner, BodySourceMap, CallArg, ClauseTypes, ConstraintTypes, Element,
    ElementId, ElseBranch, EnvAttrArgs, Expr, ExprId, HeadEntry, InnerBody, InnerBodyId,
    InnerBodyOrigin, Local, LocalId, LocalOrigin, MarkupChild, MatchArm, MatchArmBody,
    MemberAttrArgs, MemberTypes, Pat, PatId, Path, SignatureEntries, SignatureTypes, Stmt, StmtId,
    StrPart, StyleId, StyleRef, TimerKind, TypeRef, TypeRefId, UnaryOp, UnionAttrArgs, ValueKind,
    lower_body, lower_body_in, lower_signature_body, lower_signature_body_in,
};
pub use body_kinds::{BodyKind, BodyKinds, compute_body_kinds};
pub use declared_names::{DeclaredName, DeclaredNames, Sharing};
pub use exports::{ExportEntry, ExportVisibility, FileExports, compute_file_exports};
pub use file_kind::{FileKind, FileKindResult, classify_file_kind};
pub use item_tree::{
    CallableSig, Clause, CollectionSig, ConfigItem, Constraint, Container, EnvEntry, Field,
    FunctionSig, ImplKey, Import, ImportKind, ImportSource, ImportSpec, Item, ItemKey, ItemKind,
    ItemName, ItemSourceMap, ItemTree, Member, Param, PartRanges, RecordSig, Setting, SettingKey,
    Shared, Signature, SpecSource, TokenEntry, TokenGroup, UnionSig, WrittenType, docs_for_item,
    lower_item_tree,
};
pub use literal::{
    DurationUnit, Literal, NumberBits, SizeUnit, decode_percent_token, normalize_markup_text,
};
pub use misplaced::misplaced_items;
pub use new_import::ImportingFile;
pub use resolve::{
    BodyResolution, FileOfUse, MissingName, NamesToOffer, ProjectMember, Resolution, ResolveAnchor,
    UsedAs, provided_names, resolve_body, resolve_body_in_project, resolve_signature_body,
    resolve_signature_body_in_project, told_of_other_files,
};
pub use scope::{
    AssetKind, DbLookup, DbModuleInfo, EnvVarInfo, FileBinding, FileScope, ImportTarget, LostNames,
    ProjectModules, ProjectNames, ProjectView, collections_named_elsewhere, resolve_file_scope,
    resolve_file_scope_in,
};
pub use settings::{
    ConfigCheck, Default as SettingDefault, SETTINGS, SettingRow, Status as SettingStatus, Takes,
    check_config,
};
pub use std_lib::{CurrencyId, StdId, StdKind, StdSource, StdStatus, StdVisibility};
pub use style_css::{PatchedStyleCss, Segment, SegmentMap, StyleCss};
