//! Salsa-free, position-free, deterministic type representation, standard library signatures,
//! and declaration-level type checking for Laros (Compiler → 11. Type checking).
//!
//! Architectural invariants:
//! - Never depends on `laros-syntax` (CST firewall) or `salsa` (Rule 2).
//! - Every type is `'static + Clone + Eq + Hash + Ord + Debug` with zero byte offsets/spans.
//! - Uses deterministic collections only (`BTreeMap`, `BTreeSet`, `SmallVec`, `Vec`).

pub mod decl;
pub mod stdlib;
pub mod ty;

pub use decl::{
    CallableSig, CaseFieldDecl, ConstraintSig, DeclDb, FieldDecl, FnSig, ImplBlockInfo,
    ImplMethodInfo, ImplsOf, InhabitedFn, InterfaceMethodDecl, ItemSignature, ItemSignatureKind,
    ParamSig, TypeDecl, TypeDeclKind, TypeParamSig, UnionMemberDecl, UnionMemberKind,
    compute_decl_checks, compute_impls_of, compute_inhabited, compute_signature, compute_type_decl,
};
pub use stdlib::{
    ForeignAlias, ForeignReplacement, MemberFlags, MemberKind, MemberSig, SpecialMember, StdLib,
    StdParam, StdTyExpr, StdTypeDef, StdTypeEntry,
};
pub use ty::{
    AdtTy, CatchId, FnTy, InferVar, PkgTypeId, Prim, Ty, TypeDefId, TypeParamId, print_ty,
    print_ty_with,
};
