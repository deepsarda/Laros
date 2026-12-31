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
mod keys;
mod keys_in_source;
mod library;
pub mod match_check;
mod packages;
pub mod ty;

pub use cases::CasePath;
pub use decl::{
    CallableSig, CaseFieldDecl, ConstraintSig, DeclDb, FieldDecl, FnSig, ForAGuest, ImplBlockInfo,
    ImplMethodInfo, ImplsOf, InhabitedFn, InterfaceMethodDecl, ItemSignature, ItemSignatureKind,
    OncePerApp, ParamSig, Provided, SignedIn, StoreFunctionDecl, StoreValueDecl, TypeDecl,
    TypeDeclKind, TypeParamSig, UnionMemberDecl, UnionMemberKind, compute_decl_checks,
    compute_impls_of, compute_inhabited, compute_signature, compute_store_decl, compute_type_decl,
    lower_body_type_ref,
};
pub use fits::{
    FitResult, FitSite, ImplOf, apply_pii, as_async_ty, as_list_ty, as_result_ty, fit_each_other,
    fits, has_text_form, impl_of, is_money_covariant_container, is_question, is_result_ty, is_std,
    is_std_named, is_text_value, join_types, label_in, peel_pii, std_adt_named,
};
pub use infer::{
    BodyTypes, CasesLeft, CatchBlockInfo, Conversion, FieldStands, InferDb, InferenceResult,
    Instantiation, MemberRef, Narrowed, Narrowing, Place, PlaceRoot, PlainTrySite, ReadBody,
    component_of, infer_body, places_of, takes_an_address, takes_one_address,
};
/// What the text of a binding file holds, for the query that keeps it.
pub use keys_in_source::keys_in_source;
pub use laros_oxc::{Broken, TsFile, read_typescript};
pub use match_check::{MatchReport, check_matches};
pub use packages::{
    PackageBuild, PackageExport, PackageExports, PackagePlaces, PackageTypes, error_of_import,
    has_foreign_types, is_binding_file, package_of, package_saved_in, saved_file_of,
    type_declared_in,
};
pub use ty::{
    AdtTy, CatchId, FnOf, FnTy, InferVar, Prim, Ty, TypeDefId, TypeParamId, as_written, print_ty,
    print_ty_with,
};
