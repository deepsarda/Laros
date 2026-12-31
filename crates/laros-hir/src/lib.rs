//! Position-free High-Level IR (`ItemTree`, `Body`, `FileExports`, `FileScope`,
//! `ProjectModules`, `BodyResolution`, `BodyKinds`, `StyleCss`, `docs`) for Laros.
//!
//! Invariant: No byte offset, span, or `SyntaxNodePtr` is ever stored inside
//! `ItemTree`, `Body`, `FileExports`, `FileScope`, `BodyResolution`, or `BodyKinds`.
//! Source mappings live strictly in `ItemSourceMap`, `BodySourceMap`, and `StyleCss`.

mod attributes;
mod body;
mod body_kinds;
mod browser_names;
mod database_name;
mod declared;
mod declared_names;
mod exports;
mod file_kind;
mod filled_text;
mod item_tree;
mod literal;
mod misplaced;
mod new_import;
mod resolve;
mod route_segment;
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

pub use attributes::{
    AttributeParam, METHODS, check_attributes, is_attribute, params_of_attribute, types_beside,
};
pub use body::{
    AssignOp, Attr, AttrArgs, AttrPrefix, AttrValue, BinaryOp, Block, BlockId, BlockRole, Body,
    BodyDiagnostic, BodyOwner, BodySourceMap, CallArg, ClauseTypes, ConstraintTypes, Element,
    ElementId, ElseBranch, EnvAttrArgs, Expr, ExprId, HeadEntry, InnerBody, InnerBodyId,
    InnerBodyOrigin, Local, LocalId, LocalOrigin, MapKey, MarkupChild, MatchArm, MatchArmBody,
    MemberAttrArgs, MemberTypes, Pat, PatId, Path, SignatureEntries, SignatureTypes, Stmt, StmtId,
    StrPart, StyleId, StyleRef, TimerKind, TypeRef, TypeRefId, UnaryOp, UnionAttrArgs, ValueKind,
    lower_body, lower_signature_body,
};
pub use body_kinds::{BodyKind, BodyKinds, compute_body_kinds};
pub use declared_names::{DeclaredName, DeclaredNames, Sharing};
pub use exports::{ExportEntry, ExportVisibility, FileExports, compute_file_exports};
pub use file_kind::{FileKind, FileKindResult, classify_file_kind};
pub use item_tree::{
    CallableSig, CollectionSig, ConfigItem, Container, EnvEntry, Field, FunctionSig, ImplKey,
    Import, ImportKind, ImportSource, ImportSpec, Item, ItemKey, ItemKind, ItemName, ItemSourceMap,
    ItemTree, Member, Param, PartRanges, RecordSig, Setting, SettingKey, Shared, Signature,
    SpecSource, TokenEntry, TokenGroup, UnionSig, docs_for_item, lower_item_tree, mark_lost_parts,
};
pub use literal::{DurationUnit, Literal, NumberBits, SizeUnit, normalize_markup_text};
pub use misplaced::misplaced_items;
pub use new_import::ImportingFile;
pub use resolve::{
    BodyResolution, FileOfUse, MissingName, NamesToOffer, ProjectMember, Resolution, ResolveAnchor,
    UsedAs, resolve_body, resolve_signature_body, told_of_other_files,
};
pub use route_segment::RouteSegment;
pub use scope::{
    AssetKind, DbLookup, DbModuleInfo, EnvVarInfo, FileBinding, FileScope, ImportTarget, LostNames,
    ProjectModules, ProjectNames, ProjectView, collections_named_elsewhere, is_local_path,
    path_in_project, resolve_file_scope,
};
pub use settings::{
    ConfigCheck, Default as SettingDefault, SETTINGS, SettingRow, Status as SettingStatus, Takes,
    check_config, explain_setting,
};
pub use std_lib::{
    Ambient, ContextOp, CurrencyId, DataForm, KeptAs, LibraryFile, LibraryFunction, LibraryMarks,
    LibraryOp, LibraryOwner, Place, PlaceSet, Runs, StatusPart, StdId, StdKind, StdSource,
    StdStatus, StdVisibility,
};
pub use style_css::{PatchedStyleCss, Segment, SegmentMap, StyleCss};

pub use browser_names::{
    comes_with_a_click, is_browser_event, is_handler_attribute, is_html_element, is_svg_element,
};

// For the crates that read bodies and may not name the syntax crate.
pub use laros_syntax::ast::gets_a_clause;
pub use laros_syntax::is_void_element;
