//! `is` type/case tests and postfix `?` operator checking.

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::{T012, T017, T019};
use laros_diagnostics::{Arg, BodyNode, Diagnostic, Edit, Message};
use laros_hir::{BodyKind, Expr, ExprId, Resolution, TypeRef, TypeRefId};

use crate::cases::{Union, as_held_in};
use crate::fits::{
    FitResult, FitSite, apply_pii, as_async_ty, as_result_ty, as_stream_ty, fits, std_adt_named,
    without_label,
};
use crate::packages::is_told_by_javascript;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::call::Together;
use super::super::case_pat::{Written, names_in_front};
use super::super::cases_left::{CasesLeft, Narrowed, VALUE, way_into};
use super::super::narrow::{NarrowEnv, Narrowing, Place};
use super::super::result::{Conversion, PlainTrySite};
use super::said_by;

/// What a test says the tested value is: where it holds, and where it doesn't, if it says something there.
type Said = (Narrowed, Option<Narrowed>);

/// What a wrong test says, so that no other error follows from it, whether it holds or not.
const NOTHING_KNOWN: Said = (Narrowed::UNKNOWN, Some(Narrowed::UNKNOWN));

impl InferCtx<'_> {
    pub(in crate::infer::expr) fn type_is(
        &mut self,
        expr_id: ExprId,
        value: ExprId,
        target: TypeRefId,
    ) -> Ty {
        let val_ty = self.type_expr(value, None);
        let (tested, is_labeled) = without_label(&self.unifier.resolve_deep(&val_ty));
        if !tested.contains_unknown() {
            self.check_is(expr_id, value, (&tested, is_labeled), target);
        }
        Ty::BOOLEAN
    }

    /// Checks whether `value`, of the type `tested`, may be tested for `target`, and notes what the test narrows.
    /// That keeps the label of one that `is_labeled` (Types → Labels, rule 6).
    fn check_is(
        &mut self,
        expr_id: ExprId,
        value: ExprId,
        (tested, is_labeled): (&Ty, bool),
        target: TypeRefId,
    ) {
        // Check `a is b` where `b` resolved to a local value instead of a type or union case.
        if let Some(Resolution::Local(_)) = self.res.type_resolutions.get(target) {
            let name = match &self.body.types[target] {
                laros_hir::TypeRef::Named { path, .. } => {
                    path.segments.last().cloned().unwrap_or_else(Name::missing)
                }
                laros_hir::TypeRef::Nullable(_)
                | laros_hir::TypeRef::Function { .. }
                | laros_hir::TypeRef::Missing => Name::missing(),
            };
            self.emit_expr(expr_id, T012::ValueOnRight { name });
            self.narrows((expr_id, true), value, NOTHING_KNOWN);
            return;
        }

        let says = match self.what_is_says(value, (tested, is_labeled), target) {
            Ok(says) => says,
            Err(message) => {
                // A test before this one may have said it all, as in `item is Todo || item is Tag`. It takes nothing
                // away that `is` may ask, so this one asks the declared type. All that's new is that there's a value.
                let place = NarrowEnv::expr_place(self.body, self.res, value);
                if let Some((place, known)) = place.and_then(|place| self.narrow.take(&place)) {
                    let _ = self.type_is(expr_id, value, target);
                    let says = self.types.narrowings.get(&expr_id);
                    let mut holds = says.iter().flat_map(|says| &says.if_true);
                    let is_unknown = holds.any(|(_, it)| it.ty.contains_unknown());
                    self.narrow.apply(place, known.clone());
                    if !is_unknown {
                        self.types.narrowings.remove(&expr_id);
                        if matches!(known.ty, Ty::Nullable(_)) {
                            let there = known.with(self.db, &[VALUE]);
                            self.narrows((expr_id, true), value, (there, None));
                        }
                    }
                    return;
                }
                self.emit_expr(expr_id, message);
                NOTHING_KNOWN
            }
        };
        // On a live value it's a plain test (rule 7).
        if tested.behind_null().is_live() && says != NOTHING_KNOWN {
            return;
        }
        let label = |says: Narrowed| Narrowed {
            ty: apply_pii(says.ty, is_labeled),
            left: says.left,
        };
        let (holds, fails) = says;
        self.narrows((expr_id, true), value, (label(holds), fails.map(label)));
    }

    /// Notes what a `test` says about its `value`: `there` where it gives `holds`, and `else_` where it doesn't.
    pub(super) fn narrows(
        &mut self,
        (test, holds): (ExprId, bool),
        value: ExprId,
        (there, else_): Said,
    ) {
        let if_true = self.says_of(value, there);
        let Some((place, _)) = if_true.first() else {
            return;
        };
        let place = place.clone();
        let if_false = else_.map(|says| (place.clone(), says));
        let narrowing = Narrowing {
            if_false: if_false.into_iter().collect(),
            if_true,
        };
        let narrowing = if holds { narrowing } else { narrowing.negate() };
        self.types.narrowings.insert(test, narrowing);
        self.note_tested(&place, value);
    }

    /// Notes what the `value` at `place` is in front of a test of it. Behind another test it's a part of what that one
    /// saw.
    pub(super) fn note_tested(&mut self, place: &Place, value: ExprId) {
        if self.narrow.get(place).is_none() || !self.tested_as.contains_key(place) {
            let whole = self.in_front_of_test(value).ty;
            self.tested_as.insert(place.clone(), whole);
        }
    }

    /// What a `value` of the type `tested` is where the test for `target` holds, and where it doesn't. On a `T?` stands
    /// `T`, or what may stand there for a `T`, and a `null` is none of them (rules 1 and 4).
    fn what_is_says(
        &mut self,
        value: ExprId,
        (tested, is_labeled): (&Ty, bool),
        target: TypeRefId,
    ) -> Result<Said, Message> {
        let of = tested.behind_null();
        let may_be_null = of != tested;
        let union = Union::of(self.db, of);
        // JavaScript's tests hold for no `null`.
        if is_told_by_javascript(self.db, of) {
            let ty = self.lower_type_ref(target);
            return Ok((Narrowed::to(ty), None));
        }
        if union.is_none() && !may_be_null {
            let found = Arg::Ty(self.print_ty(tested));
            if tested.is_live() && self.has_member(tested, &CasesLeft::All, &Name::new("status")) {
                let value = self.quote(value);
                return Err(T012::NotItsStatus { found, value }.into());
            }
            return Err(T012::NotTestable { found }.into());
        }
        if let Some(message) = self.type_names_two_things(target, of) {
            return Err(message);
        }

        let name = self.member_name_of_type_ref(target).map(Name::new);
        let path = if let TypeRef::Named { path, .. } = &self.body.types[target] {
            Some(path)
        } else {
            None
        };
        let means = self.res.type_resolutions.get(target);
        let named = union.as_ref().zip(path);
        let named = named.and_then(|(union, path)| self.own_case(union, means, path));
        // `Plan` in `plan is Plan.Free` only says whose `Free`.
        let written_in = path.and_then(|path| self.type_in_front(means, path));
        let found_in = if union.is_some() { of } else { tested };
        // The `SaveError.Full` of a union is a case, and no type. One named from its tag is a case too, which may have the
        // name of a library's type: `Link`.
        let is_case = written_in.as_ref().zip(name.as_ref());
        let is_case = is_case.is_some_and(|(union, name)| union.name() != name.as_str())
            || named.as_ref().is_some_and(|(_, case)| !case.is_a_type());
        let own = union.as_ref().map(Union::def);
        let other = written_in.filter(|written_in| Some(written_in) != own);
        let is_type = !is_case && means != Some(&Resolution::CaseWaiting);
        let mut way =
            if let Some((index, _)) = named.as_ref().filter(|(_, case)| case.member.is_none()) {
                vec![*index]
            } else {
                let ty = if is_type {
                    let ty = self.lower_type_ref(target);
                    // The `T` of a `Pii<string>?` has the label, so it may stand here too.
                    if is_labeled { without_label(&ty).0 } else { ty }
                } else if let Some(member) = named.and_then(|(_, case)| case.member) {
                    // A currency, which is no type in scope.
                    member
                } else {
                    let name = name.filter(|_| !self.has_lost_part(of));
                    return name.map_or(Ok(NOTHING_KNOWN), |name| {
                        let front = path.map(names_in_front).unwrap_or_default();
                        let other = other.as_ref().map(|other| (other, front.as_str()));
                        let written = Written::BehindIs(value, other);
                        Err(self.not_a_member(name.as_str(), found_in, written))
                    });
                };
                if ty.contains_unknown() {
                    return Ok(NOTHING_KNOWN);
                }
                let ty = as_held_in(self.db, of, ty);
                let fit = fits(self.db, &ty, of, FitSite::Normal);
                // An error in a declaration may leave it open, and then nobody can say that it's none.
                let is_member = fit == FitResult::Unknown
                    || matches!(fit, FitResult::IntoUnion(way) if !way.is_empty());
                if !is_member && !(may_be_null && ty == *of) {
                    let target = self.print_ty(&ty);
                    return Err(if name.is_some() {
                        self.not_a_member(&target, found_in, Written::BehindIs(value, None))
                    } else {
                        let found = Arg::Ty(self.print_ty(found_in));
                        let target = Arg::Ty(target);
                        T012::NotMember { target, found }.into()
                    });
                }
                // A `Money<Usd>` or a class of a package may be one of several values of a case.
                let Some(way) = way_into(self.db, of, &ty) else {
                    return Ok((Narrowed::to(ty), None));
                };
                way
            };
        if may_be_null {
            way.insert(0, VALUE);
        }
        let tested = self.in_front_of_test(value);
        Ok((tested.with(self.db, &way), tested.without(self.db, &way)))
    }

    /// Types `operand?`. What a call gives says what its `?` may pass on, also where members and methods
    /// stand between the two: `listNotes().length?` (Errors → The ? operator).
    pub(in crate::infer::expr) fn type_try(
        &mut self,
        expr_id: ExprId,
        operand: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        if let Some(Together::Settled(held)) = &self.scope.together
            && held.contains(&expr_id)
        {
            self.emit_expr(expr_id, T019::InSettled {});
            self.type_expr(operand, None);
            return Ty::Unknown;
        }
        let op_expected = self.left_by_try().returns.as_ref().and_then(|encl| {
            let (_, encl_err) = as_result_ty(encl)?;
            let ok_ty = said_by(expected)
                .cloned()
                .unwrap_or_else(|| Ty::Var(self.unifier.fresh()));
            Some(std_adt_named("Result", [ok_ty, encl_err.clone()]))
        });
        let op_ty = self.type_expr(operand, op_expected.as_ref());
        let op_r = self.unifier.resolve_deep(&op_ty);
        if op_r.contains_unknown() {
            let _ = self.is_error_of_lambda(expr_id, &Ty::Unknown);
            return Ty::Unknown;
        }

        let (value, null_skips_it) = self.start_of_step(operand, op_r.clone(), false);
        if let Some(ok) = self.pass_on_error(expr_id, operand, &value) {
            return self.end_of_step(expr_id, ok, null_skips_it);
        }
        if self.may_fail(operand) {
            self.types.plain_try_sites.push(PlainTrySite {
                try_expr: expr_id,
                operand_expr: operand,
                value_ty: value.clone(),
            });
            return self.end_of_step(expr_id, value, null_skips_it);
        }
        if let Some((_, err)) = as_stream_ty(&op_r)
            && self.scope.kind != BodyKind::Lifetime
        {
            // `for (Chunk c of chunks?)`: the stream stays, and its error leaves the function.
            let err = err.clone();
            return self.check_result_try(expr_id, op_r, err);
        }

        let is_live = as_async_ty(&op_r).is_some() || as_stream_ty(&op_r).is_some();
        let is_field = matches!(self.body.exprs[operand], Expr::Field { .. });
        if is_live {
            self.emit_expr(expr_id, T019::OnAsync {});
        } else if is_field {
            self.emit_expr(expr_id, T019::OnField {});
        } else if self.is_async_all(operand) {
            self.emit_expr(expr_id, T019::BehindAll {});
        } else if let Ty::Nullable(inner) = &op_r {
            let inner = Arg::Ty(self.print_ty(inner));
            self.emit_expr(expr_id, T019::OnNullable { inner });
        } else {
            let found = Arg::Ty(self.print_ty(&op_r));
            self.emit_expr(expr_id, T019::OnPlainValue { found });
        }
        Ty::Unknown
    }

    /// What a step behind `?.` works on, where `base` in front of it is a `ty`: a value that may be `null` (Member
    /// access and indexing, rule 2). In a chain of a package's calls, that's what their one `Result` is around, and the
    /// chain goes on with the `step`: `page.find("a")?.text`. `link` is the member behind the `?.`. One that a test
    /// around it already found has no error, so that a new test at the top doesn't bring one to each line below.
    pub(in crate::infer) fn behind_question_dot(
        &mut self,
        link: ExprId,
        step: ExprId,
        base: ExprId,
        ty: Ty,
    ) -> Ty {
        let ty = self.go_on_with_chain(step, base, ty, |_, value| may_be_null(value));
        if !self.is_never_null(base, &ty) {
            return ty;
        }
        let sign = self.anchor_at(BodyNode::ExprName {
            expr: link.into_raw(),
            name: 1,
        });
        let is_in_a_chain = self.ends_in_a_result(base);
        let held = as_result_ty(&ty).map(|(value, _)| value);
        if held.is_some() && !is_in_a_chain {
            let error = Diagnostic::new(T019::GoesOnBehind {}, sign);
            self.diagnostics.push(error);
            return Ty::Unknown;
        }
        let found = Arg::Ty(self.print_ty(held.unwrap_or(&ty)));
        let mut error = Diagnostic::new(T019::NeverNull { found }, sign.clone());
        // Where the call may fail, its `?` is missing at the end too.
        if !is_in_a_chain && !self.may_fail(base) {
            error.edit = Some(Edit::safe_replace(sign, "."));
        }
        self.diagnostics.push(error);
        if is_in_a_chain { Ty::Unknown } else { ty }
    }

    /// Says that what's behind the `??` of `nullish` is never used, where `left` in front of it is a `ty` that's never
    /// `null`. A `Result` and an `Async` have an error of their own there. Taking it out is a guess: the type may lack
    /// its `?` instead.
    pub(super) fn check_left_of_nullish(&mut self, nullish: ExprId, left: ExprId, ty: &Ty) {
        if !self.is_never_null(left, ty) || self.still_closed(ty, |_, _| true).is_some() {
            return;
        }
        let expr = nullish.into_raw();
        let [sign, rest] = [0, 1].map(|name| self.anchor_at(BodyNode::ExprName { expr, name }));
        let found = Arg::Ty(self.print_ty(ty));
        let error = Diagnostic::new(T019::NeverUsed { found }, sign);
        self.diagnostics
            .push(error.with_edit(Edit::unsafe_replace(rest, "")));
    }

    /// Whether the `ty` of `expr` is known and never `null`, and it isn't a test that says so.
    fn is_never_null(&self, expr: ExprId, ty: &Ty) -> bool {
        !may_be_null(ty) && !ty.contains_unknown() && !self.is_tested(expr)
    }

    /// Whether it's a test that says that `expr` isn't `null`: one of `expr` itself, or of what's in front of a `?.`
    /// in its chain, like the `post` of `post?.title.trim()`.
    pub(super) fn is_tested(&self, expr: ExprId) -> bool {
        let mut is_tested = self.tested_for_null.contains(&expr);
        let mut step = &self.body.exprs[expr];
        while let Expr::Field { base: inner, .. }
        | Expr::Index { base: inner, .. }
        | Expr::Call { callee: inner, .. }
        | Expr::Try(inner)
        | Expr::ChainEnd(inner) = step
        {
            is_tested |= matches!(step, Expr::Field { optional: true, .. })
                && self.tested_for_null.contains(inner);
            step = &self.body.exprs[*inner];
        }
        is_tested
    }

    /// What's in the `value` of `operand` where that's a `Result`, whose error the `?` in `try_expr` passes on.
    fn pass_on_error(&mut self, try_expr: ExprId, operand: ExprId, value: &Ty) -> Option<Ty> {
        let (ok, err) = as_result_ty(value)?;
        if !self.runtime_takes_error_of(operand) {
            return Some(self.check_result_try(try_expr, ok.clone(), err.clone()));
        }
        self.note_failing(operand);
        self.types.plain_try_sites.push(PlainTrySite {
            try_expr,
            operand_expr: operand,
            value_ty: ok.clone(),
        });
        Some(ok.clone())
    }

    /// Says at `expr` that nothing takes its `Result`. A function could return the error to its caller with a `?`, and
    /// so could a lambda whose type nothing says. The handler of an event, an `effect` and a test have no caller that
    /// would take it.
    pub(in crate::infer) fn emit_dropped_result(&mut self, expr: ExprId) {
        let left = self.left_by_try();
        let has_a_caller = match said_by(left.returns.as_ref()) {
            Some(returns) => !left.is_lambda || as_result_ty(returns).is_some(),
            None => left.is_lambda,
        };
        if has_a_caller {
            self.emit_expr(expr, T017::DroppedResult {});
        } else {
            self.emit_expr(expr, T017::DroppedWithoutCaller {});
        }
    }

    fn check_result_try(&mut self, expr_id: ExprId, ok: Ty, err: Ty) -> Ty {
        if self.is_error_of_lambda(expr_id, &err) {
            return ok;
        }
        let Some(enclosing_ret) = self.left_by_try().returns else {
            if self.item.kind == ItemKind::Test {
                self.emit_expr(expr_id, T019::InTest {});
            } else {
                self.emit_expr(expr_id, T019::OutsideResultFn {});
            }
            return ok;
        };
        if enclosing_ret.contains_unknown() {
            return ok;
        }
        let Some((_, expected_err)) = as_result_ty(&enclosing_ret) else {
            // `sent.orUnavailable("…")?` returns no `Err`. What it passes on is the platform's.
            if err != Ty::Never || self.scope.kind != BodyKind::WaitedCalls {
                self.emit_expr(expr_id, T019::OutsideResultFn {});
            }
            return ok;
        };

        self.check_passed_error(expr_id, &err, expected_err);
        ok
    }

    /// Checks that the error `err`, which the `?` in `try_expr` passes on, fits the `expected` one of what it leaves.
    pub(in crate::infer::expr) fn check_passed_error(
        &mut self,
        try_expr: ExprId,
        err: &Ty,
        expected: &Ty,
    ) {
        if err.contains_var() || expected.contains_var() {
            self.unifier.solve_vars(err, expected);
        }
        let err_r = self.unifier.resolve_deep(err);
        let exp_r = self.unifier.resolve_deep(expected);
        let is_open = |ty: &Ty| ty.contains_unknown() || matches!(ty, Ty::Var(_));
        if is_open(&err_r) || is_open(&exp_r) {
            return;
        }
        match fits(self.db, &err_r, &exp_r, FitSite::Normal) {
            FitResult::IntoUnion(path) => {
                let behind_null = false;
                let way = Conversion { path, behind_null };
                self.types.error_conversions.insert(try_expr, way);
            }
            FitResult::Mismatch => {
                let found = Arg::Ty(self.print_ty(&err_r));
                let expected = Arg::Ty(self.print_ty(&exp_r));
                self.emit_expr(try_expr, T019::ErrMismatch { found, expected });
            }
            FitResult::Exact | FitResult::Narrowed | FitResult::Unknown => {}
        }
    }
}

/// Whether a value of the type `ty` may be `null`, or nobody knows.
pub(super) const fn may_be_null(ty: &Ty) -> bool {
    matches!(
        ty,
        Ty::Nullable(_) | Ty::JsValue | Ty::Param(_) | Ty::Var(_)
    )
}
