//! Values that are written as text: in a string, in an attribute and on the page. Each value of a choice is asked by
//! itself there (Language specification → Types → The expected type, rule 3).

use laros_diagnostics::messages::{T011, T028, T039};
use laros_diagnostics::{Arg, Message};
use laros_hir::{Expr, ExprId, StrPart};

use crate::fits::{has_text_form, is_text_value, peel_pii};
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::scope::SeveralIn;
use super::text::type_of_text;

impl InferCtx<'_> {
    /// Types `value`, which `goes_to` a place that takes values of several types, and checks each value it may turn out
    /// to be. `mistake` says what's wrong with one of a type. Gives the type of the whole.
    pub(super) fn check_texts(
        &mut self,
        value: ExprId,
        expected: Option<&Ty>,
        goes_to: SeveralIn,
        mistake: impl Fn(&Self, ExprId, &Ty) -> Option<Message>,
    ) -> Ty {
        // Whether `null` may stand there is for the place to say.
        let expected = expected.or(self.is_null(value).then_some(&Ty::Unknown));
        let ty = self.read_for(Some(goes_to), |this| this.type_expr(value, expected));
        let ty = self.unifier.resolve_deep(&ty);
        self.check_each_value(value, &ty, mistake);
        ty
    }

    /// Asks each value that `whole` may turn out to be for its `mistake`, as if it stood there alone. `ty` is the type
    /// of the whole, which is asked itself if it gives none.
    pub(super) fn check_each_value(
        &mut self,
        whole: ExprId,
        ty: &Ty,
        mistake: impl Fn(&Self, ExprId, &Ty) -> Option<Message>,
    ) {
        let body = self.body;
        let or_null = body.values_or_null(whole);
        let mut has_value = false;
        for value in body.values_of(whole) {
            let found = self.types.expr_ty.get(value).unwrap_or(&Ty::Unknown);
            let mut found = &self.unifier.resolve_deep(found);
            if !or_null.contains(&value) {
                if self.is_null(value) {
                    continue;
                }
                found = found.behind_null();
            }
            if matches!(found, Ty::Never | Ty::Void) {
                continue;
            }
            has_value = true;
            if let Some(mistake) = mistake(self, value, found) {
                self.emit_expr(value, mistake);
            }
        }
        if !has_value && let Some(mistake) = mistake(self, whole, ty) {
            self.emit_expr(whole, mistake);
        }
    }

    /// Whether it's a `null` that's written there.
    pub(super) fn is_null(&self, value: ExprId) -> bool {
        matches!(self.body.exprs[value], Expr::Null)
    }

    /// The type of a text with `@{ }` in it. A label on what's in one is on the whole text (Language specification →
    /// Types → Labels).
    pub(super) fn type_text(&mut self, parts: &[StrPart], expected: Option<&Ty>) -> Ty {
        let wanted = type_of_text(expected, true);
        // What's put into an address is encoded, so there it may be anything that has one text.
        let is_address = !matches!(wanted, Ty::Prim(_));
        let is_for_everyone = is_address && !matches!(wanted.behind_null(), Ty::Pii(_));
        let mut has_label = false;
        for part in parts {
            if let StrPart::Interp(value) = *part {
                let ty = self.check_texts(value, None, SeveralIn::Text, |this, value, ty| {
                    if is_for_everyone && peel_pii(ty.behind_null()).1 {
                        return Some(T039::PersonalData {}.into());
                    }
                    this.mistake_of_inserted(value, ty, is_address)
                });
                has_label |= peel_pii(&ty).1;
            }
        }
        if has_label && !is_address {
            return Ty::pii(Ty::Prim(Prim::String));
        }
        wanted
    }

    /// Why no text can hold `value`, which is a `ty`. An address holds more than others.
    fn mistake_of_inserted(&self, value: ExprId, ty: &Ty, is_address: bool) -> Option<Message> {
        if self.is_null(value) {
            let instead = Arg::Text("\"\"".into());
            return Some(T028::NullShown { instead }.into());
        }
        // No text holds `null`, not even an address, where `has_text_form` would let it through.
        let is_right = |ty: &Ty| {
            let (value, _) = peel_pii(ty);
            !matches!(value, Ty::Nullable(_))
                && (is_text_value(self.db, value) || (is_address && has_text_form(self.db, value)))
        };
        if ty.contains_unknown() || is_right(ty) {
            return None;
        }
        if is_right(ty.behind_null()) {
            let (shown, ty) = (self.quote(value), self.print_without_label(ty));
            return Some(T011::MaybeNullInText { shown, ty }.into());
        }
        let inside = self.held_inside(ty, |_, value| is_right(value));
        let inside = inside.or_else(|| self.call_forgotten(value, ty, is_right));
        inside.or_else(|| {
            let found = Arg::Ty(self.print_ty(ty));
            Some(if self.is_only_names(peel_pii(ty).0) {
                T011::CaseInText { found }.into()
            } else {
                T011::NotTextInterp { found }.into()
            })
        })
    }
}
