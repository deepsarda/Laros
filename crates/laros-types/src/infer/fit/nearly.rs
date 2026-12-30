//! What's right but for one step: a value that may be `null`, one that's still in an `Async` or a `Result`, a text
//! where a number goes, a value that goes in `Ok( )`. The error says the step (Compiler → 12. Diagnostics).

use laros_base::ItemKind;
use laros_diagnostics::messages::{T010, T011, T018, T019};
use laros_diagnostics::words::{Step, step_between};
use laros_diagnostics::{Arg, BodyNode, Diagnostic, Edit, Message, NoteId};
use laros_hir::{BinaryOp, CallArg, Expr, ExprId, Literal};

use crate::cases::Union;
use crate::fits::{
    FitResult, FitSite, as_async_ty, as_list_ty, as_result_ty, fits, needed_of, peel_pii,
};
use crate::library::members_of;
use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;
use super::super::expr::currency_of;

/// What makes a value of the library's type `found` an `expected`, if it's one step away.
pub(in crate::infer) fn step_to(found: &Ty, expected: &Ty) -> Option<Step> {
    let name = |ty: &Ty| match members_of(ty)?.0 {
        TypeDefId::Std(id) => Some(id.name()),
        TypeDefId::Item(_) | TypeDefId::Currency(_) => None,
    };
    step_between(name(found)?, name(expected.behind_null())?)
}

impl InferCtx<'_> {
    /// Gives `expr`, of the type `found`, the error `otherwise`, or a better one if what it holds is what's wanted.
    /// `does` says whether that would do there.
    pub(in crate::infer) fn emit_unless_inside(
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
    pub(in crate::infer) fn held_inside(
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
    pub(in crate::infer) fn still_closed(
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
    pub(in crate::infer) fn emit_or_for_null(&mut self, expr: ExprId, left: ExprId, found: &Ty) {
        let found = Arg::Ty(self.print_ty(found));
        let [at, sign] = [
            BodyNode::Expr(left.into_raw()),
            BodyNode::ExprName {
                expr: expr.into_raw(),
                name: 0,
            },
        ]
        .map(|node| self.anchor_at(node));
        let error = Diagnostic::new(T011::OrForNull { found }, at);
        let error = error.with_edit(Edit::unsafe_replace(sign, "??"));
        self.diagnostics.push(error);
    }

    /// The error for a `null` where an `expected` goes.
    pub(in crate::infer) fn null_for(&self, expected: &Ty) -> Message {
        let value = as_result_ty(expected).map(|(value, _)| value);
        let wanted = value.unwrap_or(expected);
        let print = |ty: &Ty| Arg::Ty(self.print_ty(ty));
        if matches!(wanted, Ty::Nullable(_)) {
            T010::MissingOk {}.into()
        } else if matches!(wanted, Ty::Void | Ty::Never) {
            let (found, expected) = (Arg::Ty("null".into()), print(expected));
            T010::Mismatch { found, expected }.into()
        } else {
            self.null_not_taken(wanted)
        }
    }

    /// Says that a `null` is no `ty`, and how the type is written that has one.
    pub(in crate::infer) fn null_not_taken(&self, ty: &Ty) -> Message {
        let expected = Arg::Ty(self.print_ty(ty));
        if let Ty::Fn(it) = ty {
            // A `?` on the result was most likely meant for the function.
            let function = Ty::function(it.params.clone(), it.ret.behind_null().clone(), it.of);
            let nullable = Arg::Ty(self.print_ty(&Ty::nullable(function)));
            T010::NullForAFunction { expected, nullable }.into()
        } else {
            T010::NullNotTaken { expected }.into()
        }
    }

    /// Gives the text `expr` its error where an `expected` goes that a text can be made into. Gives whether it is
    /// one.
    pub(in crate::infer) fn emit_text_for(&mut self, expr: ExprId, expected: &Ty) -> bool {
        if *peel_pii(expected.behind_null()).0 == Ty::NUMBER {
            let message = self.text_for_amount(expr);
            self.emit_expr(expr, message.unwrap_or(T010::TextForNumber {}.into()));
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
    pub(in crate::infer) fn case_as_text(
        &self,
        literal: &Literal,
        expected: &Ty,
        node: BodyNode,
    ) -> Option<Diagnostic> {
        let Literal::String(text) = literal else {
            return None;
        };
        let (expected, _) = peel_pii(expected.behind_null());
        let union = Union::of(self.db, expected)?;
        let (_, case) = union.case_named(text).filter(|it| it.1.fields.is_empty())?;
        let at = self.anchor_at(node);
        let edit = Edit::unsafe_replace(at.clone(), case.name.as_str());
        let message = T010::CaseAsText {
            case: case.name,
            r#union: Arg::Ty(union.def().name().into()),
        };
        Some(Diagnostic::new(message, at).with_edit(edit))
    }

    /// The error of a value that a `Result` is expected of, and that's only what goes in its `Ok( )` or its
    /// `Err( )`. `fits` says whether the value fits a type.
    pub(in crate::infer) fn missing_ok(
        expected: &Ty,
        fits: impl Fn(&Ty) -> bool,
    ) -> Option<Message> {
        let (value, error) = as_result_ty(expected.behind_null())?;
        if fits(value) {
            Some(T010::MissingOk {}.into())
        } else {
            fits(error).then(|| T010::MissingErr {}.into())
        }
    }

    /// The same of the bare case `name`.
    pub(in crate::infer) fn missing_ok_of_case(
        &self,
        name: &str,
        expected: &Ty,
    ) -> Option<Message> {
        Self::missing_ok(expected, |ty| {
            let union = Union::of(self.db, ty.behind_null());
            union.is_some_and(|union| union.case_named(name).is_some())
        })
    }

    /// Gives `expr`, of the type `found`, the error of a value that doesn't fit where an `expected` goes.
    pub(in crate::infer) fn emit_mismatch(
        &mut self,
        expr: ExprId,
        found: &Ty,
        expected: &Ty,
        site: FitSite,
    ) {
        if self.emit_field_by_name(expr, expected) {
            return;
        }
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
            if let Some(line) = self.line_that_names(found, &expected) {
                let [found, expected] = [found, &expected].map(|ty| Arg::Ty(self.print_ty(ty)));
                let error = T010::TextsNotNamed {
                    found,
                    expected,
                    line,
                };
                return error.into();
            }
            let gives_it = |ret: &Ty| fits(self.db, ret, &expected, site).is_ok();
            self.call_forgotten(expr, found, gives_it)
                .or_else(|| self.one_step_away(expr, found, &expected))
                .or_else(|| self.case_by_case(expr, found, &expected))
                .or_else(|| self.mistake_of_call_with(expr, found, &expected))
                .unwrap_or_else(|| {
                    let found = Arg::Ty(self.print_given(found, &expected));
                    let expected = Arg::Ty(self.print_ty(&expected));
                    T010::Mismatch { found, expected }.into()
                })
        });
        self.emit_expr(expr, message);
    }

    /// The error of `input.trim` where `input.trim()` is meant: a function that takes nothing, where what it `gives`
    /// would do.
    pub(in crate::infer) fn call_forgotten(
        &self,
        value: ExprId,
        found: &Ty,
        gives: impl FnOnce(&Ty) -> bool,
    ) -> Option<Message> {
        let Ty::Fn(function) = found else {
            return None;
        };
        let is_name = matches!(self.body.exprs[value], Expr::Path(_) | Expr::Field { .. });
        (is_name && function.params.is_empty() && gives(&function.ret)).then(|| {
            let value = self.quote(value);
            T010::NotCalled { value }.into()
        })
    }

    /// The error of a `value` that's made an `expected` another way: the items of a list, or another union.
    fn case_by_case(&self, value: ExprId, found: &Ty, expected: &Ty) -> Option<Message> {
        let from = Arg::Ty(self.print_given(found, expected));
        let to = Arg::Ty(self.print_ty(expected));
        if union_of(found).is_some() && union_of(expected).is_some() {
            let value = self.quote(value);
            let (found, expected) = (from, to);
            return Some(
                T010::UnionForUnion {
                    found,
                    expected,
                    value,
                }
                .into(),
            );
        }
        let (item, wanted) = (as_list_ty(found)?, as_list_ty(expected)?);
        // Behind `users ?? []`, a `.map(…)` would be the last value's alone.
        if matches!(
            self.body.exprs[value],
            Expr::Binary { .. }
                | Expr::If { .. }
                | Expr::Match { .. }
                | Expr::Lambda(_)
                | Expr::Block(_)
        ) {
            return None;
        }
        if matches!(item, Ty::Nullable(plain) if **plain == *wanted) {
            let value = self.quote(value);
            let (found, expected) = (from, to);
            return Some(
                T010::ListWithNulls {
                    found,
                    expected,
                    value,
                }
                .into(),
            );
        }
        let has_wanted = |all: Union| all.cases().any(|case| case.member.as_ref() == Some(wanted));
        if Union::of(self.db, item).is_some_and(has_wanted) {
            let [item, member] = [item, wanted].map(|ty| Arg::Ty(self.print_ty(ty)));
            let (found, expected) = (from, to);
            return Some(
                T010::ItemsToKeep {
                    found,
                    expected,
                    item,
                    member,
                }
                .into(),
            );
        }
        let r#union = union_of(wanted)?;
        let fit = fits(self.db, item, wanted, FitSite::Normal);
        if !matches!(fit, FitResult::IntoUnion(_)) {
            return None;
        }
        // `User u`, the letter that the type starts with.
        let item = self.print_ty(item);
        let first = item.chars().find(char::is_ascii_alphabetic)?;
        let name = first.to_ascii_lowercase().to_string();
        let message = T010::ItemsIntoCases {
            found: from,
            expected: to,
            value: self.quote(value),
            item: Arg::Ty(item),
            name: Arg::Ty(name.into()),
            r#union: Arg::Ty(r#union.into()),
        };
        Some(message.into())
    }

    /// The error of a `value` that one step more makes an `expected`: `order.placedAt.in(time.zone())`.
    pub(in crate::infer) fn one_step_away(
        &self,
        value: ExprId,
        found: &Ty,
        expected: &Ty,
    ) -> Option<Message> {
        let may_be_null = matches!((found, expected), (Ty::Nullable(_), Ty::Nullable(_)));
        let plain = if may_be_null {
            found.behind_null()
        } else {
            found
        };
        let Step { before, after, why } = step_to(plain, expected)?;
        // `days: 3d` asks for a number of days. `/ 1s` is only right for `seconds:`.
        let is_other = |arg: &CallArg| {
            arg.value == value && arg.name.as_ref().is_some_and(|it| it.as_str() != "seconds")
        };
        let has_other =
            |call: &Expr| matches!(call, Expr::Call { args, .. } if args.iter().any(is_other));
        if after == " / 1s" && self.body.exprs.iter().any(|(_, it)| has_other(it)) {
            return None;
        }
        let mut before = before.to_owned();
        let mut after = after.to_owned();
        if let Ty::Adt(money) = expected.behind_null()
            && let Some(currency) = money.args.first().and_then(currency_of)
        {
            after = after.replace("Inr", currency.name());
        }
        if matches!(expected, Ty::Nullable(_)) {
            after.truncate(after.find(" ?? ").unwrap_or(after.len()));
        }
        if may_be_null {
            // Only a member has a way to leave `null` as it is.
            if !after.starts_with('.') {
                return None;
            }
            after.insert(0, '?');
        } else if matches!(self.body.exprs[value], Expr::Lit(_)) {
            // `500 * 1ms` is `500ms`.
            after = after.replace(" * 1", "");
        } else if before.is_empty() && matches!(self.body.exprs[value], Expr::Binary { .. }) {
            before.push('(');
            after.insert(0, ')');
        }
        let [found, expected] = [found, expected].map(|ty| Arg::Ty(self.print_ty(ty)));
        let error = T010::OneStepAway {
            found,
            expected,
            before,
            value: self.quote(value),
            after,
            why: Arg::Note(NoteId::Lines, why.split('\n').map(Arg::from).collect()),
        };
        Some(error.into())
    }

    /// Gives `left op right`, which is `expr`, its error. `compares` says whether two types can be compared: the
    /// error is at the side that's one step away from that, or else at the whole.
    pub(in crate::infer) fn emit_comparison(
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
        for ((side, found), (beside, other)) in sides {
            // `save.status == Done`, `shape != Circle`: a case that holds a value is a function by itself.
            if matches!(found, Ty::Fn(_)) && self.types.cases.contains_key(&side) {
                let is_not = op == BinaryOp::Ne;
                let (before, after) = if is_not { ("!(", ")") } else { ("", "") };
                let error = T011::EqualsCase {
                    op: op.text(),
                    case: self.quote(side),
                    value: self.quote(beside),
                    before,
                    after,
                };
                self.emit_expr(expr, error);
                return;
            }
            let other = other.behind_null();
            let held = self.held_inside(found, |this, value| compares(this, value, other));
            let held = held.or_else(|| self.compared_case(side, found, other));
            if let Some(message) = held {
                self.emit_expr(side, message);
                return;
            }
            if *found == Ty::STRING && self.emit_text_for(side, other) {
                return;
            }
            // Not for `text < 5`: two texts are compared by their letters, so the text has to become a number.
            let is_equality = matches!(op, BinaryOp::Eq | BinaryOp::Ne);
            if is_literal(side) && is_equality && *found == Ty::NUMBER && *other == Ty::STRING {
                self.emit_expr(side, T010::NumberForText {});
                return;
            }
        }
        let [left, right] = [left.1, right.1].map(|ty| Arg::Ty(self.print_ty(ty)));
        let op = op.text();
        self.emit_expr(expr, T011::Comparison { op, left, right });
    }
}

/// The name of the union that `ty` is, if a `.lr` file of the project declares it.
fn union_of(ty: &Ty) -> Option<&str> {
    let Ty::Adt(adt) = ty else { return None };
    let key = adt.def.as_item()?;
    let is_declared = key.kind == ItemKind::Union && key.file.as_str().ends_with(".lr");
    is_declared.then(|| adt.def.name())
}
