//! Declaration-level type queries (Salsa-free core driven by [`DeclDb`]).
//!
//! Architectural invariant: NONE of these functions ever read a declaration's block `body` or
//! `body_resolution`. Only `ItemTree`, `signature_body`, and `signature_resolution` are consulted. The one
//! exception is [`compute_store_decl`], which is handed the block of the store itself.

mod attributes;
mod callers;
mod checks;
mod circles;
mod db;
mod exposed;
mod implements;
mod impls;
mod inhabited;
mod lower_signature;
mod lower_ty;
mod members;
mod once_per_app;
mod overlap;
mod owners;
mod page_params;
mod provided;
mod runs;
mod signature;
mod store_decl;
mod type_args;
mod type_decl;
mod written;

pub(crate) use attributes::marks_of;
pub(crate) use callers::is_reached_by_a_request;
pub use checks::compute_decl_checks;
pub use db::DeclDb;
pub use impls::{ImplBlockInfo, ImplMethodInfo, ImplsOf, compute_impls_of};
pub(crate) use inhabited::can_have_a_value;
pub use inhabited::{InhabitedFn, compute_inhabited};
pub use lower_signature::{compute_signature, signature_of_inner};
pub use lower_ty::lower_body_type_ref;
pub(crate) use lower_ty::{is_told, item_kind_label, join_segments};
pub use once_per_app::OncePerApp;
pub(crate) use overlap::overlap_in_generic;
pub use owners::{OwnValue, OwnerSlot, own_value};
pub(crate) use provided::shown_as;
pub use provided::{
    ForAGuest, Provided, SignedIn, clause_with, is_marked, may_use, without_failure,
};
pub use runs::Runs;
pub use signature::{
    CallableSig, ConstraintSig, FnSig, ItemSignature, ItemSignatureKind, ParamSig, TypeParamSig,
};
pub use store_decl::compute_store_decl;
pub(crate) use type_args::generic_object_of_literal;
pub use type_args::generic_record_of_literal;
pub use type_decl::{
    CaseFieldDecl, FieldDecl, InterfaceMethodDecl, StoreFunctionDecl, StoreValueDecl, TypeDecl,
    TypeDeclKind, UnionMemberDecl, UnionMemberKind, compute_type_decl,
};
