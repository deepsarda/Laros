//! Project-module member typing, narrowing-ended diagnostics, and special stdlib member checks
//! (`List.sum()`, `List.join()`, `List.sorted()`/`min()`/`max()`).

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T013, T014, T016};
use laros_hir::{ExprId, ProjectMember, StdId};

use crate::decl::{DeclDb, ItemSignatureKind};
use crate::fits::implements_comparable;
use crate::stdlib::SpecialMember;
use crate::ty::{Prim, Ty, TypeDefId};

use super::super::InferCtx;
use super::super::narrow::{NarrowEnv, PlaceRoot};

impl InferCtx<'_> {
    pub(in crate::infer) fn type_project_member(&self, member: &ProjectMember) -> Ty {
        match member {
            ProjectMember::DbFunction(key) | ProjectMember::Shared(key) => {
                match &self.db.signature(key).kind {
                    ItemSignatureKind::Function(fn_sig) => {
                        let params: Box<[Ty]> =
                            fn_sig.params.iter().map(|p| p.ty.clone()).collect();
                        Ty::func(params, fn_sig.return_ty.clone())
                    }
                    ItemSignatureKind::Constant { ty } => ty.clone(),
                    ItemSignatureKind::Component(_)
                    | ItemSignatureKind::Page(_)
                    | ItemSignatureKind::Layout(_)
                    | ItemSignatureKind::Record { .. }
                    | ItemSignatureKind::Union { .. }
                    | ItemSignatureKind::Newtype
                    | ItemSignatureKind::Interface
                    | ItemSignatureKind::Collection
                    | ItemSignatureKind::Tag { .. }
                    | ItemSignatureKind::Impl { .. }
                    | ItemSignatureKind::Cookie { .. }
                    | ItemSignatureKind::Metric { .. }
                    | ItemSignatureKind::Session { .. }
                    | ItemSignatureKind::Store
                    | ItemSignatureKind::Config
                    | ItemSignatureKind::Tokens
                    | ItemSignatureKind::Theme
                    | ItemSignatureKind::Test
                    | ItemSignatureKind::Setup
                    | ItemSignatureKind::Missing => Ty::Unknown,
                }
            }
            ProjectMember::Collection(key) => Ty::adt(TypeDefId::Item(key.clone()), []),
            ProjectMember::EnvVar(_) => Ty::Prim(Prim::String),
            ProjectMember::DbFile(_) | ProjectMember::Unknown => Ty::Unknown,
        }
    }

    /// Emits `T016::NarrowingEndedByLoop` or `T016::NarrowingEndedByHandler` when `base` is rooted
    /// at a local whose narrowing ended. Call ONLY on member-lookup failure paths so valid wide
    /// accesses (`s?.length`, `shape.area()`) never trigger a false error.
    pub(in crate::infer) fn check_narrowing_ended_diagnostic(
        &mut self,
        expr_id: ExprId,
        base: ExprId,
    ) -> bool {
        if let Some(place) = NarrowEnv::expr_place(self.body, self.res, base)
            && let PlaceRoot::Local(local) = place.root
        {
            let name = self.body.locals[local].name.clone();
            if self.narrow.was_ended_by_loop(local) {
                self.emit_expr(expr_id, T016::NarrowingEndedByLoop { name });
                return true;
            }
            if self.narrow.was_ended_by_handler(local) {
                self.emit_expr(expr_id, T016::NarrowingEndedByHandler { name });
                return true;
            }
        }
        false
    }

    pub(in crate::infer) fn check_special_member_call(
        &mut self,
        expr_id: ExprId,
        special: SpecialMember,
        owner_args: &[Ty],
        ret_ty: Ty,
    ) -> Ty {
        match special {
            SpecialMember::ListSum => {
                let elem = owner_args
                    .first()
                    .map(|t| self.unifier.resolve_deep(t))
                    .unwrap_or(Ty::Unknown);
                if elem.contains_unknown() {
                    return Ty::Unknown;
                }
                match &elem {
                    Ty::Prim(Prim::Number) => Ty::Prim(Prim::Number),
                    Ty::Adt(adt) if adt.def.is_std(StdId::MONEY) && adt.args.len() == 1 => {
                        if matches!(&adt.args[0], Ty::Adt(c) if c.def.is_std_named("Currency")) {
                            self.emit_expr(expr_id, T014::ListSumCurrency {});
                            Ty::Unknown
                        } else {
                            elem
                        }
                    }
                    Ty::Adt(adt)
                        if matches!(
                            adt.def,
                            TypeDefId::Std(id) if matches!(id.name(), "Duration" | "Percent" | "Size")
                        ) =>
                    {
                        elem
                    }
                    Ty::Prim(Prim::String | Prim::Boolean)
                    | Ty::Void
                    | Ty::Never
                    | Ty::Unknown
                    | Ty::JsValue
                    | Ty::SelfTy
                    | Ty::Param(_)
                    | Ty::Var(_)
                    | Ty::Package(_)
                    | Ty::CatchErr(_)
                    | Ty::Nullable(_)
                    | Ty::Adt(_)
                    | Ty::Fn(_)
                    | Ty::Pii(_)
                    | Ty::Owned(_) => {
                        self.emit_expr(
                            expr_id,
                            T014::ListSumType {
                                elem: Arg::Ty(self.print_ty(&elem)),
                            },
                        );
                        Ty::Unknown
                    }
                }
            }
            SpecialMember::ListJoin => {
                let elem = owner_args
                    .first()
                    .map(|t| self.unifier.resolve_deep(t))
                    .unwrap_or(Ty::Unknown);
                if !elem.contains_unknown()
                    && !matches!(elem, Ty::Prim(Prim::String | Prim::Number))
                {
                    self.emit_expr(
                        expr_id,
                        T014::ListJoinType {
                            elem: Arg::Ty(self.print_ty(&elem)),
                        },
                    );
                }
                Ty::Prim(Prim::String)
            }
            SpecialMember::RequiresComparable => {
                let elem = owner_args
                    .first()
                    .map(|t| self.unifier.resolve_deep(t))
                    .unwrap_or(Ty::Unknown);
                if !elem.contains_unknown() && !implements_comparable(self.db, &elem) {
                    self.emit_expr(
                        expr_id,
                        T013::ConstraintNotMet {
                            ty: Arg::Ty(self.print_ty(&elem)),
                            interface: Arg::Ty("Comparable".into()),
                        },
                    );
                }
                ret_ty
            }
            SpecialMember::RecordWith | SpecialMember::NewtypeValue => ret_ty,
        }
    }
}
