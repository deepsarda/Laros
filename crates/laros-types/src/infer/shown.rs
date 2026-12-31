//! What markup shows: the value of a `@{ }`, and what stands on a line of its own (Language specification →
//! Markup → Inserting values, Markup statements).

use laros_base::Name;
use laros_diagnostics::messages::T028;
use laros_diagnostics::{Arg, Message};
use laros_hir::{Expr, ExprId, StdId};

use crate::cases::Union;
use crate::fits::{
    FitSite, as_list_ty, fits, is_std_named, is_text_value, peel_pii, std_adt_named, without_label,
};
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::cases_left::CasesLeft;
use super::scope::SeveralIn;

impl InferCtx<'_> {
    /// Types the value that a `@{ }` inserts, and says so where markup can't show it.
    pub(super) fn check_inserted(&mut self, value: ExprId) {
        let _ = self.check_texts(value, None, SeveralIn::Page, Self::mistake_of_shown);
    }

    /// Why markup can't show `value`, which is a `ty`, if it can't.
    fn mistake_of_shown(&self, value: ExprId, ty: &Ty) -> Option<Message> {
        if self.is_null(value) {
            let instead = Arg::Text("nothing".into());
            return Some(T028::NullShown { instead }.into());
        }
        if ty.contains_unknown() || ty.contains_var() || self.can_show(ty) {
            return None;
        }
        let closed = self.still_closed(ty, |_, _| true);
        Some(closed.unwrap_or_else(|| self.why_not_shown(value, ty)))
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
            T028::MaybeNull { shown, ty: found }.into()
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
        } else if !is_nullable && self.has_member(value, &CasesLeft::All, &Name::new("text")) {
            let shown = self.quote(expr);
            T028::HasText { found, shown }.into()
        } else {
            T028::NotShown { found }.into()
        }
    }

    /// A type as a message names it where a label on it makes no difference.
    pub(super) fn print_without_label(&self, ty: &Ty) -> Arg {
        Arg::Ty(self.print_ty(&without_label(ty).0))
    }

    /// Whether `ty` is a union of cases that hold nothing, so that a text for each says it all.
    pub(super) fn is_only_names(&self, ty: &Ty) -> bool {
        let union = Union::of(self.db, ty);
        union.is_some_and(|union| union.cases().all(|case| case.holds_nothing(self.db)))
    }

    /// Types a line of a block that produces markup. A text and markup are shown there, and a call may do something
    /// besides. A number isn't, since it's more often a line left over.
    pub(super) fn type_line_of_markup(&mut self, line: ExprId) -> Ty {
        let (ty, value) = self.read_for(Some(SeveralIn::Page), |this| this.type_alone(line));
        let Some(value) = value else {
            if self.is_call_for_a_value(line, &ty)
                && let Some(message) = self.mistake_of_line(line, &self.unifier.resolve_deep(&ty))
            {
                self.types.idle_calls.insert(line, message);
            }
            return ty;
        };
        if let Some(mistake) = self.mistake_of_line(line, &value) {
            self.emit_expr(line, mistake);
        } else if !matches!(self.body.exprs[line], Expr::Match { .. }) {
            // Each arm of a `match` is a line of its own, and checked already.
            self.check_each_value(line, &value, |this, value, ty| {
                (this.mistake_of_shown(value, ty)).or_else(|| this.mistake_of_line(line, ty))
            });
        }
        ty
    }

    /// What's wrong with a value of `ty` that stands on the line `line` of markup, which shows only a text and markup.
    fn mistake_of_line(&self, line: ExprId, ty: &Ty) -> Option<Message> {
        let (plain, _) = peel_pii(ty.behind_null());
        let is_text = fits(self.db, plain, &Ty::STRING, FitSite::Normal).is_ok();
        // The line itself is no example of what a tag can show, if `@{ }` can't show it either.
        let example = self.can_show(ty).then(|| self.quote(line));
        let shown = example.unwrap_or_else(|| Arg::Text("count".into()));
        let found = Arg::Ty(self.print_ty(ty));
        let is_shown = is_text || is_std_named(plain, "Markup");
        (!is_shown).then(|| T028::NotOnItsOwn { found, shown }.into())
    }
}
