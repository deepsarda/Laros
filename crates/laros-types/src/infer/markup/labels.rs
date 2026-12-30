//! Whether markup that's written right there has personal data passed into it (Language specification → Types →
//! Labels, rule 2).

use laros_hir::visit::{BodyVisitor, walk_element, walk_expr};
use laros_hir::{AttrValue, Body, CallArg, ElementId, ExprId, MarkupChild, StrPart};

use crate::fits::{holds_label, is_std_named};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;

/// Looks at each value that a tag passes or shows. A list that a `@for` goes through, and the condition of an `@if`,
/// only decide what's shown.
struct PassedIn<'a, 'b> {
    ctx: &'a InferCtx<'b>,
    has_label: bool,
    /// Whether a value's type isn't known, so that nobody can say if it has the label.
    has_unknown: bool,
}

impl PassedIn<'_, '_> {
    fn is_markup(&self, expr: ExprId) -> bool {
        let ty = self.ctx.types.expr_ty.get(expr);
        ty.is_some_and(|ty| ty.any_node(&|part| is_std_named(part, "Markup")))
    }

    fn look_at(&mut self, value: ExprId) {
        // No label follows a branch, so what a comparison says has none that counts (rule 6 there).
        let answer = Ty::pii(Ty::Prim(Prim::Boolean));
        if let Some(ty) = self
            .ctx
            .types
            .expr_ty
            .get(value)
            .filter(|ty| **ty != answer)
            && !self.is_markup(value)
        {
            self.has_label |= holds_label(self.ctx.db, ty);
            self.has_unknown |= ty.contains_unknown();
        }
    }
}

impl BodyVisitor for PassedIn<'_, '_> {
    /// Goes on to the tags inside an expression that gives some, like `if (isNew) <New /> else <Known />`.
    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        if self.is_markup(expr) {
            walk_expr(self, body, expr);
        }
    }

    fn visit_element(&mut self, body: &Body, element: ElementId) {
        let tag = &body.elements[element];
        for attr in &tag.attrs {
            match &attr.value {
                AttrValue::Value(value) => self.look_at(*value),
                AttrValue::TextWithHoles(parts) => {
                    for part in parts {
                        if let StrPart::Interp(value) = part {
                            self.look_at(*value);
                        }
                    }
                }
                AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
            }
        }
        for child in &tag.children {
            if let MarkupChild::Insertion(value) = child {
                self.look_at(*value);
            }
        }
        walk_element(self, body, element);
    }
}

impl InferCtx<'_> {
    /// Whether a text that the library builds from values of the types `tys` and from the arguments `args` has the
    /// label. One of the values has it then, or holds one that has it, like an `Order` with a `Pii<string> email` in
    /// `json.stringify(order)`, or in the markup of `html.render(<Receipt order=@{order} />)`. `None` where the type
    /// of a value isn't known.
    pub(in crate::infer) fn is_text_labeled(&self, tys: &[Ty], args: &[CallArg]) -> Option<bool> {
        let tys = tys.iter().map(|ty| self.unifier.resolve_deep(ty));
        let tys: Vec<Ty> = tys.collect();
        let mut passed_in = PassedIn {
            ctx: self,
            has_label: tys.iter().any(|ty| holds_label(self.db, ty)),
            has_unknown: tys.iter().any(Ty::contains_unknown),
        };
        for arg in args {
            passed_in.visit_expr(self.body, arg.value);
        }
        let is_known = passed_in.has_label || !passed_in.has_unknown;
        is_known.then_some(passed_in.has_label)
    }
}
