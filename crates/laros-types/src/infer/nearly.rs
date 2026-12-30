//! What's right but for one step: a value that may be `null`, one that's still in an `Async` or a `Result`, a text
//! where a number goes, a value that goes in `Ok( )`. The error says the step (Compiler → 12. Diagnostics).

use laros_diagnostics::messages::{T010, T011, T018, T019};
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, Edit, Message};
use laros_hir::{BinaryOp, Expr, ExprId, Literal};

use crate::cases::Union;
use crate::fits::{FitSite, as_async_ty, as_result_ty, fits, needed_of};
use crate::ty::Ty;

use super::InferCtx;

impl InferCtx<'_> {
    /// Gives `expr`, of the type `found`, the error `otherwise`, or a better one if what it holds is what's wanted.
    /// `does` says whether that would do there.
    pub(super) fn emit_unless_inside(
        &mut self,
        expr: ExprId,
        found: &Ty,
        does: impl FnOnce(&Self, &Ty) -> bool,
        otherwise: impl Into<Message>,
    ) {
        let message = self.held_inside(found, does);
        self.emit_expr(expr, message.unwrap_or_else(|| otherwise.into()));
    }

    /// The error for a value of the type `found` that may be `null`, or is an `Async` or a `Result`, where what it
    /// holds is wanted. `does` says whether that would do.
    pub(super) fn held_inside(
        &self,
        found: &Ty,
        does: impl FnOnce(&Self, &Ty) -> bool,
    ) -> Option<Message> {
        let Ty::Nullable(value) = found else {
            return self.still_closed(found, does);
        };
        let found = Arg::Ty(self.print_ty(found));
        does(self, value).then(|| T010::MaybeNull { found }.into())
    }

    /// The same for an `Async` or a `Result` only.
    pub(super) fn still_closed(
        &self,
        found: &Ty,
        does: impl FnOnce(&Self, &Ty) -> bool,
    ) -> Option<Message> {
        let waited_for = as_async_ty(found);
        let held = waited_for.or_else(|| as_result_ty(found).map(|(value, _)| value))?;
        if !does(self, held) {
            return None;
        }
        let value = Arg::Ty(self.print_ty(held));
        Some(if waited_for.is_some() {
            T018::NotHereYet { value }.into()
        } else {
            T019::StillInResult { value }.into()
        })
    }

    /// Gives `left`, which may be `null`, the error of `left || right`, which is `expr`: `??` gives another value.
    pub(super) fn emit_or_for_null(&mut self, expr: ExprId, left: ExprId, found: &Ty) {
        let found = Arg::Ty(self.print_ty(found));
        let [at, sign] = [
            BodyNode::Expr(left.into_raw()),
            BodyNode::ExprName {
                expr: expr.into_raw(),
                name: 0,
            },
        ]
        .map(|node| Anchor::Body {
            body: self.body_ref.clone(),
            node,
        });
        let error = Diagnostic::new(T011::OrForNull { found }, at);
        let error = error.with_edit(Edit::unsafe_replace(sign, "??"));
        self.diagnostics.push(error);
    }

    /// The error for a `null` where an `expected` goes.
    pub(super) fn null_for(&self, expected: &Ty) -> Message {
        let value = as_result_ty(expected).map(|(value, _)| value);
        let wanted = value.unwrap_or(expected);
        let print = |ty: &Ty| Arg::Ty(self.print_ty(ty));
        if matches!(wanted, Ty::Nullable(_)) {
            T010::MissingOk {}.into()
        } else if matches!(wanted, Ty::Void | Ty::Never) {
            let (found, expected) = (Arg::Ty("null".into()), print(expected));
            T010::Mismatch { found, expected }.into()
        } else {
            let expected = print(wanted);
            T010::NullNotTaken { expected }.into()
        }
    }

    /// Gives the text `expr` its error where an `expected` goes that a text can be made into. Gives whether it is
    /// one.
    pub(super) fn emit_text_for(&mut self, expr: ExprId, expected: &Ty) -> bool {
        if *expected.behind_null() == Ty::NUMBER {
            self.emit_expr(expr, T010::TextForNumber {});
            return true;
        }
        let Expr::Lit(literal) = &self.body.exprs[expr] else {
            return false;
        };
        let error = self.case_as_text(literal, expected, BodyNode::Expr(expr.into_raw()));
        let is_case = error.is_some();
        self.diagnostics.extend(error);
        is_case
    }

    /// The error of a `literal` at `node` that writes a case of `expected` as a text: `"Free"`.
    pub(super) fn case_as_text(
        &self,
        literal: &Literal,
        expected: &Ty,
        node: BodyNode,
    ) -> Option<Diagnostic> {
        let Literal::String(text) = literal else {
            return None;
        };
        let union = Union::of(self.db, expected.behind_null())?;
        let (_, case) = union.case_named(text).filter(|it| it.1.fields.is_empty())?;
        let at = Anchor::Body {
            body: self.body_ref.clone(),
            node,
        };
        let edit = Edit::unsafe_replace(at.clone(), case.name.as_str());
        let message = T010::CaseAsText {
            case: case.name,
            r#union: Arg::Ty(union.def().name().into()),
        };
        Some(Diagnostic::new(message, at).with_edit(edit))
    }

    /// The error of a value that a `Result` is expected of, and that's only what goes in its `Ok( )` or its
    /// `Err( )`. `fits` says whether the value fits a type.
    pub(super) fn missing_ok(expected: &Ty, fits: impl Fn(&Ty) -> bool) -> Option<Message> {
        let (value, error) = as_result_ty(expected.behind_null())?;
        if fits(value) {
            Some(T010::MissingOk {}.into())
        } else {
            fits(error).then(|| T010::MissingErr {}.into())
        }
    }

    /// The same of the bare case `name`.
    pub(super) fn missing_ok_of_case(&self, name: &str, expected: &Ty) -> Option<Message> {
        Self::missing_ok(expected, |ty| {
            let union = Union::of(self.db, ty.behind_null());
            union.is_some_and(|union| union.case_named(name).is_some())
        })
    }

    /// Gives `expr`, of the type `found`, the error of a value that doesn't fit where an `expected` goes.
    pub(super) fn emit_mismatch(&mut self, expr: ExprId, found: &Ty, expected: &Ty, site: FitSite) {
        if *found == Ty::STRING && self.emit_text_for(expr, expected) {
            return;
        }
        if *found == Ty::NUMBER && *expected.behind_null() == Ty::STRING {
            self.emit_expr(expr, T010::NumberForText {});
            return;
        }
        let result = Self::missing_ok(expected, |wanted| {
            fits(self.db, found, wanted, site).is_ok()
        });
        let message = result.unwrap_or_else(|| {
            let expected = needed_of(found, expected);
            let [found, expected] = [found, &expected].map(|ty| Arg::Ty(self.print_ty(ty)));
            T010::Mismatch { found, expected }.into()
        });
        self.emit_expr(expr, message);
    }

    /// Gives `left op right`, which is `expr`, its error. `compares` says whether two types can be compared: the
    /// error is at the side that's one step away from that, or else at the whole.
    pub(super) fn emit_comparison(
        &mut self,
        expr: ExprId,
        op: BinaryOp,
        left: (ExprId, &Ty),
        right: (ExprId, &Ty),
        compares: impl Fn(&Self, &Ty, &Ty) -> bool,
    ) {
        // Of two that don't fit each other, the one that's written right there is wrong: the `5` of `name == 5`.
        let is_literal = |side: ExprId| matches!(self.body.exprs[side], Expr::Lit(_));
        let is_right_literal = is_literal(right.0);
        let mut sides = [(left, right), (right, left)];
        if is_right_literal {
            sides.reverse();
        }
        for ((side, found), (_, other)) in sides {
            let other = other.behind_null();
            let held = self.held_inside(found, |this, value| compares(this, value, other));
            if let Some(message) = held {
                self.emit_expr(side, message);
                return;
            }
            if *found == Ty::STRING && self.emit_text_for(side, other) {
                return;
            }
            if is_literal(side) && *found == Ty::NUMBER && *other == Ty::STRING {
                self.emit_expr(side, T010::NumberForText {});
                return;
            }
        }
        let [left, right] = [left.1, right.1].map(|ty| Arg::Ty(self.print_ty(ty)));
        let op = op.text();
        self.emit_expr(expr, T011::Comparison { op, left, right });
    }
}
