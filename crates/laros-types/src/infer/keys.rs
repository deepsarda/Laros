//! The keys of the maps, and the items of the sets, that a body names or makes (Language specification → Types →
//! Collections, rule 4).

use laros_hir::ExprId;

use crate::decl::{DeclDb, FnSig, ItemSignatureKind};
use crate::keys::KeyParams;
use crate::ty::Ty;

use crate::decl::overlap_in_generic;

use super::InferCtx;

impl InferCtx<'_> {
    /// Checks every type that's written in the body.
    pub(super) fn check_written_keys(&mut self) {
        let mut mistakes = Vec::new();
        self.with_key_params(|this, params| {
            params.check_written(this.db, &this.body_ref, this.body, this.res, &mut mistakes);
        });
        self.diagnostics.extend(mistakes);
    }

    /// Checks the maps and sets in the type `made` of the value that `expr` makes `from` other values. One of them
    /// that has such a key, or the type that's `expected` here, has its error already.
    pub(in crate::infer) fn check_made_keys(
        &mut self,
        expr: ExprId,
        made: &Ty,
        from: impl IntoIterator<Item = ExprId>,
        expected: Option<&Ty>,
    ) {
        let error = self.with_key_params(|this, params| {
            let error_in = |ty: &Ty| params.error_inside(this.db, &this.unifier.resolve_deep(ty));
            let error = error_in(made)?;
            let from = from.into_iter().filter_map(|it| this.types.expr_ty.get(it));
            let is_said = expected
                .into_iter()
                .chain(from)
                .any(|ty| error_in(ty).is_some());
            (!is_said).then_some(error)
        });
        if let Some(error) = error {
            self.emit_expr(expr, error);
        }
    }

    fn with_key_params<R>(&self, check: impl FnOnce(&Self, &KeyParams<'_>) -> R) -> R {
        let signature = self.db.signature(self.item);
        let mut around: Vec<&FnSig> = Vec::new();
        if let ItemSignatureKind::Function(sig) = &signature.kind {
            around.push(sig);
        }
        around.extend(self.around.functions.iter().map(|inner| &inner.sig));
        check(self, &KeyParams::in_body(&self.around.type_params, &around))
    }

    /// Checks the generic unions that a call makes of the types `declared` in the called signature, with `targs` for
    /// its type parameters. One that's written without them has its error where it's written.
    pub(in crate::infer) fn check_made_unions<'t>(
        &mut self,
        expr: ExprId,
        declared: impl Iterator<Item = &'t Ty>,
        targs: &[Ty],
    ) {
        let found = std::cell::OnceCell::new();
        for ty in declared {
            ty.any_node(&|part| {
                if !part.contains_param() {
                    return false;
                }
                let made = self.unifier.resolve_deep(&part.subst_params(targs));
                overlap_in_generic(self.db, &made).is_some_and(|it| found.set(it).is_ok())
            });
        }
        if let Some(error) = found.into_inner() {
            self.emit_expr(expr, error);
        }
    }
}
