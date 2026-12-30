//! What markup shows: the value of a `@{ }`, and what stands on a line of its own (Language specification →
//! Markup → Inserting values, Markup statements).

use laros_base::Name;
use laros_diagnostics::messages::T028;
use laros_diagnostics::{Arg, Message};
use laros_hir::{Expr, ExprId, StdId};

use crate::cases::Union;
use crate::fits::{
    FitSite, as_list_ty, fits, is_std_named, is_text_value, join_types, peel_pii, std_adt_named,
};
use crate::ty::{Prim, Ty};

use super::InferCtx;

impl InferCtx<'_> {
    /// Types the value that a `@{ }` inserts, and says so where markup can't show it.
    pub(super) fn check_inserted(&mut self, expr: ExprId) {
        let ty = self.type_expr(expr, None);
        let found = self.unifier.resolve_deep(&ty);
        let is_known = !found.contains_unknown() && !found.contains_var();
        if !is_known || self.can_show(&found) {
            return;
        }
        let mut value = expr;
        if let Expr::Block(block) = self.body.exprs[expr] {
            match self.last_stmt_expr(block) {
                Some(last_line) => value = last_line,
                // It ends in no value, and has its error from the tree.
                None if found == Ty::Void => return,
                None => {}
            }
        }
        let closed = self.still_closed(&found, |_, _| true);
        let message = closed.unwrap_or_else(|| self.why_not_shown(value, &found));
        self.emit_expr(value, message);
    }

    fn can_show(&self, ty: &Ty) -> bool {
        let (value, _) = peel_pii(ty);
        is_text_value(self.db, value)
            || is_std_named(ty, "SafeHtml")
            || fits(self.db, ty, &std_adt_named("Markup", []), FitSite::Normal).is_ok()
    }

    /// Why markup can't show `expr`, which is a `ty`.
    fn why_not_shown(&self, expr: ExprId, ty: &Ty) -> Message {
        let (value, _) = peel_pii(ty.behind_null());
        let is_nullable = matches!(ty, Ty::Nullable(_));
        let found = self.print_without_label(ty);
        if is_nullable && self.can_show(ty.behind_null()) {
            let shown = self.quote(expr);
            match self.nothing_beside(ty.behind_null()) {
                Some(instead) => T028::MaybeNull {
                    shown,
                    ty: found,
                    instead,
                }
                .into(),
                None => T028::MaybeNullToTest { shown, ty: found }.into(),
            }
        } else if matches!(value, Ty::Prim(Prim::Boolean)) {
            T028::BooleanShown {}.into()
        } else if matches!(value, Ty::Fn(_)) {
            T028::FunctionShown {}.into()
        } else if as_list_ty(value).is_some_and(|item| is_std_named(item, "Markup")) {
            T028::ListOfTags {}.into()
        } else if let Some(function) = self.library_function_for(StdId::FORMAT, value) {
            T028::NeedsFormat { found, function }.into()
        } else if self.is_only_names(value) {
            T028::CaseShown { found }.into()
        } else if !is_nullable && self.has_member(value, None, &Name::new("text")) {
            let shown = self.quote(expr);
            T028::HasText { found, shown }.into()
        } else {
            T028::NotShown { found }.into()
        }
    }

    /// What shows nothing and can stand behind the `??` of a value that's a `ty` otherwise. Both sides need one type
    /// (Language specification → Types → The expected type, rule 3), and a private number has it with neither.
    fn nothing_beside(&self, ty: &Ty) -> Option<Arg> {
        let empty = [
            ("nothing", std_adt_named("Markup", [])),
            ("\"\"", Ty::STRING),
        ];
        let mut both = empty.into_iter();
        let (code, _) = both.find(|(_, empty)| {
            join_types(self.db, &[ty.clone(), empty.clone()], FitSite::Normal).is_ok()
        })?;
        Some(Arg::Text(code.into()))
    }

    /// A type as a message names it where a label on it makes no difference.
    pub(super) fn print_without_label(&self, ty: &Ty) -> Arg {
        let (value, _) = peel_pii(ty.behind_null());
        Arg::Ty(if matches!(ty, Ty::Nullable(_)) {
            self.print_ty(&Ty::nullable(value.clone()))
        } else {
            self.print_ty(value)
        })
    }

    /// Whether `ty` is a union of cases that hold nothing, so that a text for each says it all.
    pub(super) fn is_only_names(&self, ty: &Ty) -> bool {
        let union = Union::of(self.db, ty);
        union.is_some_and(|union| union.cases().all(|case| case.holds_nothing(self.db)))
    }

    /// Types a line of a block that produces markup. A text and markup are shown there, and a call may do something
    /// besides. A number isn't, since it's more often a line left over.
    pub(super) fn type_line_of_markup(&mut self, expr: ExprId) -> Ty {
        let (ty, value) = self.type_alone(expr);
        let Some(value) = value else {
            return ty;
        };
        let (plain, _) = peel_pii(value.behind_null());
        let is_text = fits(self.db, plain, &Ty::Prim(Prim::String), FitSite::Normal).is_ok();
        if is_text || is_std_named(plain, "Markup") {
            if matches!(value, Ty::Nullable(_)) {
                let message = self.why_not_shown(expr, &value);
                self.emit_expr(expr, message);
            }
        } else {
            let found = Arg::Ty(self.print_ty(&value));
            self.emit_expr(expr, T028::NotOnItsOwn { found });
        }
        ty
    }
}
