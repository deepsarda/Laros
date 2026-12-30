//! What the walk through a body found out, once every type is known. Giving an error its place, and checking that a
//! value fits, are in files of their own.

mod emit;
mod fit;

use laros_base::ArenaMap;
use laros_diagnostics::Diagnostic;
use laros_diagnostics::messages::T045;

use crate::decl::is_told;

use super::InferCtx;
use super::narrow::{Narrowed, Narrowing};
use super::result::{BodyTypes, CatchBlockInfo, PlainTrySite};

impl InferCtx<'_> {
    /// What the walk through one body found out: finalizes every type-bearing field in `InferCtx`, so zero
    /// [`Ty::Var`](crate::ty::Ty::Var) ever escapes [`BodyTypes`].
    pub(in crate::infer) fn into_result(
        mut self,
    ) -> (BodyTypes, Vec<CatchBlockInfo>, Vec<Diagnostic>) {
        let instantiations = self.instantiate();
        let mut final_expr_ty = ArenaMap::new();
        for (id, ty) in self.expr_ty.iter() {
            final_expr_ty.insert(id, self.unifier.finalize_ty(ty));
        }
        let too_large = final_expr_ty.iter().find(|(_, ty)| ty.is_too_large());
        if let Some((id, _)) = too_large
            && !is_told(&self.diagnostics)
        {
            self.emit_expr(id, T045 {});
        }
        let Self {
            db: _,
            item: _,
            body_ref: _,
            body: _,
            res: _,
            body_kinds: _,
            around: _,
            inner_functions: _,
            local_ty,
            local_mut: _,
            nulls_of_chain: _,
            tested_for_null: _,
            target_steps: _,
            local_lifetime: _,
            named_functions: _,
            expr_ty: _,
            read_alone: _,
            unknown_exprs: _,
            pat_ty,
            cases,
            pat_cases,
            members,
            conversions,
            error_conversions,
            read_out_of,
            crossings,
            narrowings,
            generic_uses: _,
            tag_type_args,
            catch_blocks,
            plain_try_sites,
            unifier,
            narrow: _,
            assigned: _,
            failing_calls: _,
            field_reads,
            may_throw: _,
            joined: _,
            sent: _,
            passed_on: _,
            handlers: _,
            scope: _,
            choice: _,
            unused: _,
            self_ty: _,
            diagnostics,
        } = self;

        let mut final_pat_ty = ArenaMap::new();
        for (id, ty) in pat_ty.iter() {
            final_pat_ty.insert(id, unifier.finalize_ty(ty));
        }
        let mut final_local_ty = ArenaMap::new();
        for (id, ty) in local_ty.iter() {
            final_local_ty.insert(id, unifier.finalize_ty(ty));
        }
        let crossings = crossings.into_iter();
        let final_crossings = crossings
            .map(|(id, ty)| (id, unifier.finalize_ty(&ty)))
            .collect();
        let final_narrowings = narrowings
            .into_iter()
            .map(|(id, n)| {
                (
                    id,
                    Narrowing {
                        if_true: n
                            .if_true
                            .into_iter()
                            .map(|(p, nr)| {
                                (
                                    p,
                                    Narrowed {
                                        ty: unifier.finalize_ty(&nr.ty),
                                        case: nr.case,
                                    },
                                )
                            })
                            .collect(),
                        if_false: n
                            .if_false
                            .into_iter()
                            .map(|(p, nr)| {
                                (
                                    p,
                                    Narrowed {
                                        ty: unifier.finalize_ty(&nr.ty),
                                        case: nr.case,
                                    },
                                )
                            })
                            .collect(),
                    },
                )
            })
            .collect();
        let final_tag_type_args = tag_type_args
            .into_iter()
            .map(|(id, tys)| (id, tys.iter().map(|ty| unifier.finalize_ty(ty)).collect()))
            .collect();
        let final_plain_try_sites = plain_try_sites
            .into_iter()
            .map(|site| PlainTrySite {
                try_expr: site.try_expr,
                operand_expr: site.operand_expr,
                value_ty: unifier.finalize_ty(&site.value_ty),
            })
            .collect();

        let types = BodyTypes {
            expr_ty: final_expr_ty,
            pat_ty: final_pat_ty,
            local_ty: final_local_ty,
            cases,
            pat_cases,
            members,
            conversions,
            error_conversions,
            read_out_of,
            crossings: final_crossings,
            narrowings: final_narrowings,
            instantiations,
            tag_type_args: final_tag_type_args,
            plain_try_sites: final_plain_try_sites,
            field_reads,
        };
        (types, catch_blocks, diagnostics)
    }
}
