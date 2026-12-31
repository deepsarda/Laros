//! Lambdas, and the type of one that nothing says: that of its values, which have one type (Language specification →
//! Expressions → Lambdas, rule 5).

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T017, T019};
use laros_hir::{ExprId, InnerBodyId};

use crate::fits::{FitSite, as_result_ty, peel_pii};
use crate::library::input_of_start;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::assign::Code;
use super::super::call::Together;
use super::super::narrow::{NarrowEnv, NarrowLifetime};
use super::said_by;

/// What a lambda gives, as far as its body is read.
#[derive(Debug, Clone)]
pub(in crate::infer) struct OfLambda {
    /// The type of each value that's read: of a `return`, and of the last line.
    pub(in crate::infer) types: Vec<Ty>,
    /// The value of each `return`.
    pub(in crate::infer) returned: Vec<ExprId>,
    /// The values that can't say their own type, with what holds where each stands. `None` where none has to wait.
    waiting: Option<Vec<(ExprId, NarrowEnv)>>,
    /// How many of them were on the last line of a block, and not in a `return`.
    pub(in crate::infer) ends_waiting: usize,
    /// Whether what's read is an arm of a `match`, whose last line is the value of the `match`.
    pub(in crate::infer) is_in_an_arm: bool,
    /// Whether a package gets them.
    pub(in crate::infer) gives_back: bool,
    /// Each `?` that returns an error from the lambda, and that error.
    errors: Vec<(ExprId, Ty)>,
}

impl OfLambda {
    pub(in crate::infer) const fn new() -> Self {
        Self {
            types: Vec::new(),
            returned: Vec::new(),
            waiting: None,
            ends_waiting: 0,
            is_in_an_arm: false,
            gives_back: false,
            errors: Vec::new(),
        }
    }
}

impl InferCtx<'_> {
    /// Types a lambda. Its `?` leaves the code around it if `together` says that it's the one that `Async.all` or
    /// `Async.settled` runs for each item of a list.
    pub(in crate::infer) fn type_lambda(
        &mut self,
        expr_id: ExprId,
        ib_id: InnerBodyId,
        expected: Option<&Ty>,
        together: Option<Together>,
    ) -> Ty {
        let inner = self.body.inner[ib_id].clone();
        let expected_r = expected.map(|expected| self.unifier.resolve_deep(expected));
        let expected_r = expected_r.as_ref().map(Ty::behind_null);
        // A place whose type isn't known doesn't know what the function gives back either.
        let (expected_fn, expected_ret) = match expected_r {
            Some(Ty::Fn(function)) => (Some(function.clone()), Some(function.ret.clone())),
            Some(Ty::Unknown) => (None, Some(Ty::Unknown)),
            Some(start) if input_of_start(start).is_some() => (None, Some(start.clone())),
            _ => (None, None),
        };
        let expected_ret = expected_ret.filter(|ret| !ret.contains_var());

        let mut param_tys = Vec::with_capacity(inner.params.len());
        for (idx, (local_id, ty_ref)) in inner.params.iter().enumerate() {
            let lowered = self.lower_type_ref(*ty_ref);
            let pty = if lowered.is_unknown()
                && let Some(ef) = &expected_fn
                && let Some(ep) = ef.params.get(idx)
            {
                ep.clone()
            } else {
                lowered
            };
            self.types.local_ty.insert(*local_id, pty.clone());
            self.local_lifetime
                .insert(*local_id, NarrowLifetime::Immutable);
            param_tys.push(pty);
        }

        let is_called_by_package = expected_fn.as_ref().is_some_and(|it| it.is_foreign());
        let gives_back = (is_called_by_package || self.passed_on.contains(&expr_id))
            && expected_ret != Some(Ty::Void);
        let left_by_try = together.is_some().then(|| self.left_by_try());
        let is_around = left_by_try.is_some();
        let (body_ty, mut inner_scope) =
            self.with_closure_scope(Code::Lambda, expected_ret.clone(), |this| {
                this.enter(ib_id);
                this.scope.together = together;
                this.scope.left_by_try = left_by_try;
                this.scope.of_lambda.gives_back = gives_back;
                if gives_back {
                    this.give_back(&this.body.given_by_block(inner.block));
                }
                this.scope.of_lambda.waiting = expected_ret.is_none().then(Vec::new);
                let last = this.check_block(inner.block, expected_ret.as_ref());
                this.scope.of_lambda.types.push(last.clone());
                this.read_waiting();
                last
            });
        let errors = std::mem::take(&mut inner_scope.of_lambda.errors);
        if is_around {
            self.scope.may_fail |= inner_scope.may_fail;
        } else if inner_scope.may_fail {
            self.failing_calls.insert(expr_id);
        }

        let mut given = inner_scope.of_lambda.returned;
        given.extend(self.body.given_by_block(inner.block));
        let ret_ty = if let Some(exp_ret) = said_by(expected_ret.as_ref()) {
            if !self.check_end(inner.block, &body_ty, exp_ret) {
                let (plain, _) = peel_pii(exp_ret);
                let expected = Arg::Ty(self.print_ty(plain));
                self.emit_expr(expr_id, T017::MissingReturn { expected });
            }
            self.with_own_label(exp_ret.clone(), &given)
        } else {
            if gives_back {
                let unasked = given.iter().flat_map(|&it| self.body.values_of(it));
                self.unasked.insert(expr_id, unasked.collect());
            }
            let joined = self.join_with_unify(&inner_scope.of_lambda.types, FitSite::Normal);
            let joined = joined.unwrap_or_else(|(first, second)| {
                if expected_ret.is_none() {
                    let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                    self.emit_expr(expr_id, T010::BranchJoinMismatch { first, second });
                }
                Ty::Unknown
            });
            self.note_ways_into(given, &joined);
            if !is_around {
                self.check_errors_of_lambda(expr_id, &errors, &joined);
            }
            self.unifier.resolve_deep(&joined)
        };
        if is_around {
            // They leave the code around it, which may be a lambda too.
            for (try_expr, err) in errors {
                self.note_error(try_expr, err);
            }
        }

        let lambda_ty = Ty::func(param_tys, ret_ty);
        if let Some(exp) = expected {
            self.unifier.solve_vars(&lambda_ty, exp);
        }
        lambda_ty
    }

    /// Whether `value`, which the lambda around it gives, has to wait for its other values: nothing says the lambda's
    /// type, and the value can't say its own, like `null` and `Ok(check(i)?)`.
    pub(in crate::infer) fn waits_for_the_others(
        &mut self,
        value: ExprId,
        expected: Option<&Ty>,
    ) -> bool {
        if expected.is_some() || self.is_read_alone(value) {
            return false;
        }
        let holds = &self.narrow;
        let waiting = self.scope.of_lambda.waiting.as_mut();
        waiting.is_some_and(|waiting| {
            waiting.push((value, holds.clone()));
            true
        })
    }

    /// Reads the values that waited, by the type of the others, the surest first. One of them may hold a `return` whose
    /// value has to wait too.
    fn read_waiting(&mut self) {
        while let Some(waiting) = self.scope.of_lambda.waiting.take()
            && let Some(surest) = waiting.iter().map(|(it, _)| self.type_from(*it)).min()
        {
            let is_next = |(value, _): &(ExprId, NarrowEnv)| self.type_from(*value) == surest;
            let (next, later): (Vec<_>, Vec<_>) = waiting.into_iter().partition(is_next);
            self.scope.of_lambda.waiting = Some(later);
            let types = self.scope.of_lambda.types.clone();
            let joined = self.join_with_unify(&types, FitSite::Normal);
            let joined = joined.unwrap_or(Ty::Unknown);
            for (value, holds) in next {
                let here = std::mem::replace(&mut self.narrow, holds);
                let expected = self.type_beside(value, &joined);
                let ty = self.type_or_check(value, expected.as_ref());
                self.narrow = here;
                self.scope.of_lambda.types.push(ty);
            }
        }
    }

    /// Whether the `?` in `try_expr` returns `err` from a lambda whose type nothing says. What the lambda gives
    /// decides whether it fits.
    pub(in crate::infer::expr) fn is_error_of_lambda(
        &mut self,
        try_expr: ExprId,
        err: &Ty,
    ) -> bool {
        let left = self.left_by_try();
        let is_it = left.is_lambda && said_by(left.returns.as_ref()).is_none();
        if is_it {
            self.note_error(try_expr, err.clone());
        }
        is_it
    }

    fn note_error(&mut self, try_expr: ExprId, err: Ty) {
        // `sent.orUnavailable("…")?` returns no `Err`. What it passes on is the platform's (rule 5.4).
        if err == Ty::Never {
            return;
        }
        self.scope.of_lambda.errors.push((try_expr, err));
    }

    /// Takes the error of `result` from the `errors`, if it's open: the one type that each of them fits, or the first
    /// one's if there's none.
    fn take_error(&mut self, errors: &[Ty], result: &Ty) {
        if let Some((_, open)) = as_result_ty(result)
            && self.unifier.resolve_deep(open).contains_var()
        {
            let joined = self.join_with_unify(errors, FitSite::Normal);
            let error = joined.unwrap_or_else(|(first, _)| first);
            if error != Ty::Never {
                self.unifier.solve_vars(&error, open);
            }
        }
    }

    /// Checks the `errors` that a lambda's `?`s return, which gives a `given` otherwise: that it's a `Result`, and
    /// that each of them fits its error.
    fn check_errors_of_lambda(&mut self, lambda: ExprId, errors: &[(ExprId, Ty)], given: &Ty) {
        let given = self.unifier.resolve_deep(given);
        if given.contains_unknown() {
            return;
        }
        let Some((_, expected)) = as_result_ty(&given) else {
            if errors.iter().any(|(_, err)| !err.contains_unknown()) {
                let ok = Arg::Ty(self.print_ty(&given));
                self.emit_expr(lambda, T019::LambdaMixedResult { ok });
            }
            return;
        };
        // `Ok(check(i)?)` leaves its error open.
        let types: Vec<Ty> = errors.iter().map(|(_, err)| err.clone()).collect();
        self.take_error(&types, &given);
        for (try_expr, err) in errors {
            self.check_passed_error(*try_expr, err, expected);
        }
    }
}
