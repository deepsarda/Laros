//! Declaration-level type queries (Salsa-free core driven by [`DeclDb`]).
//!
//! Architectural invariant: NONE of these functions ever read a declaration's block `body` or
//! `body_resolution`. Only `ItemTree`, `signature_body`, and `signature_resolution` are consulted.

mod checks;
mod db;
mod impls;
mod inhabited;
mod lower_ty;
mod runs;
mod signature;
mod type_decl;

pub use checks::compute_decl_checks;
pub use db::DeclDb;
pub use impls::{ImplBlockInfo, ImplMethodInfo, ImplsOf, compute_impls_of};
pub use inhabited::{InhabitedFn, compute_inhabited};
pub use lower_ty::{generic_record_of_literal, lower_body_type_ref};
pub use runs::Runs;
pub use signature::{
    CallableSig, ConstraintSig, FnSig, ItemSignature, ItemSignatureKind, ParamSig, TypeParamSig,
    compute_signature,
};
pub use type_decl::{
    CaseFieldDecl, FieldDecl, InterfaceMethodDecl, TypeDecl, TypeDeclKind, UnionMemberDecl,
    UnionMemberKind, compute_type_decl,
};
