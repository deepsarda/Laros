//! Salsa-free, position-free, deterministic type representation, standard library signatures,
//! and declaration-level type checking for Laros (Compiler → 11. Type checking).
//!
//! Architectural invariants:
//! - Never depends on `laros-syntax` (CST firewall) or `salsa` (Rule 2).
//! - Every type is `'static + Clone + Eq + Hash + Ord + Debug` with zero byte offsets/spans.
//! - Uses deterministic collections only (`BTreeMap`, `BTreeSet`, `SmallVec`, `Vec`).

mod cases;
pub mod decl;
pub mod fits;
pub mod infer;
mod library;
pub mod match_check;
pub mod ty;

pub use cases::CasePath;
pub use decl::{
    CallableSig, CaseFieldDecl, ConstraintSig, DeclDb, FieldDecl, FnSig, ImplBlockInfo,
    ImplMethodInfo, ImplsOf, InhabitedFn, InterfaceMethodDecl, ItemSignature, ItemSignatureKind,
    ParamSig, StoreFunctionDecl, StoreValueDecl, TypeDecl, TypeDeclKind, TypeParamSig,
    UnionMemberDecl, UnionMemberKind, compute_decl_checks, compute_impls_of, compute_inhabited,
    compute_signature, compute_store_decl, compute_type_decl, lower_body_type_ref,
};
pub use fits::{
    FitResult, FitSite, apply_pii, as_async_ty, as_list_ty, as_result_ty, fits,
    implements_comparable, implements_interface, is_money_covariant_container, is_result_ty,
    is_std, is_std_named, is_text_value, join_types, peel_pii, std_adt_named, supports_equality,
};
pub use infer::{
    BodyTypes, CatchBlockInfo, Conversion, Crossing, InferDb, InferenceResult, Instantiation,
    MemberRef, Narrowed, Narrowing, Obligation, Place, PlaceRoot, PlainTrySite, ReadBody,
    infer_body,
};
pub use match_check::{MatchReport, check_matches};
pub use ty::{
    AdtTy, CatchId, FnTy, InferVar, PkgTypeId, Prim, Ty, TypeDefId, TypeParamId, print_ty,
    print_ty_with,
};
