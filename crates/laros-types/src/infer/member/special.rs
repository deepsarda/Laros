//! Project-module member typing, and the errors for a narrowing that ended.

use laros_diagnostics::messages::T016;
use laros_hir::{ExprId, ProjectMember};

use crate::decl::{DeclDb, ItemSignatureKind};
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
}
