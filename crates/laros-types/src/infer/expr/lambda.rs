//! Lambdas, and the type of one that nothing says: that of its values, which have one type (Language specification →
//! Expressions → Lambdas, rule 5).

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T017, T019};
use laros_hir::{BinaryOp, Expr, ExprId, InnerBodyId, Resolution};

use crate::fits::{FitSite, as_result_ty, fits, peel_pii, std_adt_named, with_labeled_parts};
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
    /// The type of each `return` that says one.
    pub(in crate::infer) types: Vec<Ty>,
    /// The values that can't say their own type, with what holds where each stands. `None` where none has to wait.
    waiting: Option<Vec<(ExprId, NarrowEnv)>>,
    /// The type by which they're read.
    read_by: Option<Ty>,
    /// Whether what's read is an arm of a `match`, whose last line is the value of the `match`.
    pub(in crate::infer) is_in_an_arm: bool,
    /// Each `?` that returns an error from the lambda, and that error.
    errors: Vec<(ExprId, Ty)>,
    /// Each `Err(…)` whose error says its own type, with that error and its type.
    named_errors: Vec<(ExprId, ExprId, Ty)>,
}

impl OfLambda {
    pub(in crate::infer) const fn new() -> Self {
        Self {
            types: Vec::new(),
            waiting: None,
            read_by: None,
            is_in_an_arm: false,
            errors: Vec::new(),
            named_errors: Vec::new(),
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

        let left_by_try = together.is_some().then(|| self.left_by_try());
        let is_around = left_by_try.is_some();
        let (body_ty, mut inner_scope) =
            self.with_closure_scope(Code::Lambda, expected_ret.clone(), |this| {
                this.enter(ib_id);
                this.scope.together = together;
                this.scope.left_by_try = left_by_try;
                this.scope.of_lambda.waiting = expected_ret.is_none().then(Vec::new);
                let last = this.check_block(inner.block, expected_ret.as_ref());
                this.read_waiting(&last);
                last
            });
        let errors = std::mem::take(&mut inner_scope.of_lambda.errors);
        if is_around {
            self.scope.may_fail |= inner_scope.may_fail;
        } else if inner_scope.may_fail {
            self.failing_calls.insert(expr_id);
        }

        let ret_ty = if let Some(exp_ret) = said_by(expected_ret.as_ref()) {
            if !self.check_end(inner.block, &body_ty, exp_ret) {
                let (plain, _) = peel_pii(exp_ret);
                let expected = Arg::Ty(self.print_ty(plain));
                self.emit_expr(expr_id, T017::MissingReturn { expected });
            }
            // Its own type says whether what it gives has the label, which nothing asks for.
            let given = inner_scope.of_lambda.types.iter().chain([&body_ty]);
            let given: Vec<Ty> = given.map(|ty| self.unifier.resolve_deep(ty)).collect();
            let (plain, _) = peel_pii(exp_ret);
            let on_its_parts = with_labeled_parts(plain);
            if !given.iter().any(Ty::contains_label) {
                plain.clone()
            } else if exp_ret != plain
                && given
                    .iter()
                    .all(|ty| fits(self.db, ty, &on_its_parts, FitSite::Normal).is_ok())
            {
                on_its_parts
            } else {
                exp_ret.clone()
            }
        } else {
            let mut all_rets = inner_scope.of_lambda.types;
            all_rets.push(body_ty.clone());
            let joined = self.join_with_unify(&all_rets, FitSite::Normal);
            let joined = joined.unwrap_or_else(|(first, second)| {
                if expected_ret.is_none() {
                    let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                    self.emit_expr(expr_id, T010::BranchJoinMismatch { first, second });
                }
                Ty::Unknown
            });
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

    /// Whether `value`, which the lambda around it gives, itself or in a branch, has to wait once more, until the rest
    /// of the lambda is read, since its `expected` type is still open. That's one that can't say its own type, like
    /// `Err(Empty)` and `null`, and an `Err(LineError.Empty)`, which decides about the lambda's error with the `?`s.
    pub(in crate::infer::expr) fn waits_for_the_rest(
        &mut self,
        value: ExprId,
        expected: &Ty,
    ) -> bool {
        if self.scope.of_lambda.waiting.is_none() || self.is_read_alone(value) {
            return false;
        }
        let expected = Some(self.unifier.resolve_deep(expected)).filter(Ty::contains_var);
        let read_by = self.scope.of_lambda.read_by.as_ref();
        if expected.is_none() || read_by.map(|it| self.unifier.resolve_deep(it)) != expected {
            return false;
        }
        let written = &self.body.exprs[value];
        // The parts of these wait by themselves.
        if matches!(
            written,
            Expr::If { .. }
                | Expr::Match { .. }
                | Expr::Block(_)
                | Expr::Binary {
                    op: BinaryOp::Nullish,
                    ..
                }
        ) {
            return false;
        }
        if let Expr::Call { args, .. } = written
            && args.iter().all(|arg| self.is_read_alone(arg.value))
        {
            let error = args.first().map(|arg| arg.value);
            let error = error.filter(|_| args.len() == 1 && self.is_bare(value, "Err"));
            if let Some(error) = error {
                let ty = self.type_expr(error, None);
                self.scope.of_lambda.named_errors.push((value, error, ty));
            }
            return error.is_some();
        }
        let holds = &self.narrow;
        let waiting = self.scope.of_lambda.waiting.as_mut();
        waiting.is_some_and(|waiting| {
            waiting.push((value, holds.clone()));
            true
        })
    }

    /// The type by which `value`, which a `return` gives, is read: the `expected` one, or the one of the values that
    /// waited, where it stands in one of them.
    pub(in crate::infer) fn read_by(&self, expected: Option<Ty>) -> Option<Ty> {
        expected.or_else(|| self.scope.of_lambda.read_by.clone())
    }

    /// Reads the values that waited, by the type of the others, where `last` is that of the body's last line.
    fn read_waiting(&mut self, last: &Ty) {
        let waiting = self.scope.of_lambda.waiting.take().unwrap_or_default();
        if waiting.is_empty() {
            return;
        }
        let mut types = self.scope.of_lambda.types.clone();
        types.push(last.clone());
        let joined = self.join_with_unify(&types, FitSite::Normal);
        let names: Vec<(ExprId, Name)> = if joined == Ok(Ty::Never) {
            let values = waiting.iter();
            values.flat_map(|(it, _)| self.bare_results(*it)).collect()
        } else {
            Vec::new()
        };
        let read_by = match joined {
            Ok(Ty::Never) if names.is_empty() => None,
            // A `?` that returns an error from the lambda says that they're its `Result` (rule 5.3), and it may stand
            // in one of them.
            Ok(Ty::Never) => {
                let open = [(); 2].map(|()| Ty::Var(self.unifier.fresh()));
                Some(std_adt_named("Result", open))
            }
            Ok(joined) => Some(joined),
            Err(_) => Some(Ty::Unknown),
        };
        self.scope.of_lambda.waiting = read_by.is_some().then(Vec::new);
        self.scope.of_lambda.read_by = read_by;
        for value in waiting {
            self.read_waited(value);
        }
        let rest = self.scope.of_lambda.waiting.take().unwrap_or_default();
        // The others need the errors of all the `?`s, and one may stand in an `Ok`.
        let (oks, others): (Vec<_>, Vec<_>) = rest
            .into_iter()
            .partition(|(it, _)| self.is_bare(*it, "Ok"));
        for value in oks {
            self.read_waited(value);
        }
        self.decide_error_of_lambda();
        for value in others {
            self.read_waited(value);
        }
        self.check_bare_results(names);
    }

    fn read_waited(&mut self, (value, holds): (ExprId, NarrowEnv)) {
        let here = std::mem::replace(&mut self.narrow, holds);
        let expected = self.read_by(None);
        let ty = self.type_or_check(value, expected.as_ref());
        self.narrow = here;
        self.scope.of_lambda.types.push(ty);
    }

    /// Says at each of the `names`, the `Ok`s and `Err`s that say alone what the lambda gives, that nothing says whose
    /// cases they are, if no `?` did, or if one of the two types isn't known.
    fn check_bare_results(&mut self, names: Vec<(ExprId, Name)>) {
        let is_open = self
            .read_by(None)
            .is_some_and(|it| self.unifier.resolve_deep(&it).contains_var());
        if names.is_empty() || (!is_open && !self.scope.of_lambda.errors.is_empty()) {
            return;
        }
        for (callee, name) in names {
            self.emit_unreadable_case(callee, name);
        }
        self.scope.of_lambda.types.push(Ty::Unknown);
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

    /// Takes the error of the lambda's `Result` from its `?`s and from each `Err(LineError.Empty)`, for what an
    /// `Err(Empty)` holds.
    fn decide_error_of_lambda(&mut self) {
        let Some(result) = self.read_by(None) else {
            return;
        };
        let of_lambda = &mut self.scope.of_lambda;
        let named = std::mem::take(&mut of_lambda.named_errors);
        let of_tries = of_lambda.errors.iter().map(|(_, ty)| ty);
        let types = of_tries.chain(named.iter().map(|(_, _, ty)| ty));
        let types: Vec<Ty> = types.cloned().collect();
        self.take_error(&types, &result);
        for (value, error, ty) in named {
            self.fit_read_error(value, (error, &ty), &result);
        }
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
        // `Result.Ok(check(i)?)` leaves its error open.
        let types: Vec<Ty> = errors.iter().map(|(_, err)| err.clone()).collect();
        self.take_error(&types, &given);
        for (try_expr, err) in errors {
            self.check_passed_error(*try_expr, err, expected);
        }
    }

    /// The name of the `Ok(…)` or `Err(…)` that `value` is, if it's written without its union.
    fn bare_result(&self, value: ExprId) -> Option<(ExprId, Name)> {
        let Expr::Call { callee, .. } = self.body.exprs[value] else {
            return None;
        };
        let is_bare = self.res.expr_resolutions.get(callee) == Some(&Resolution::CaseWaiting);
        let Expr::Path(path) = &self.body.exprs[callee] else {
            return None;
        };
        let name = path.segments.last().filter(|_| is_bare)?;
        matches!(name.as_str(), "Ok" | "Err").then(|| (callee, name.clone()))
    }

    /// Whether `value` is an `Ok(…)` or an `Err(…)` without its union, as `name` says.
    fn is_bare(&self, value: ExprId, name: &str) -> bool {
        (self.bare_result(value)).is_some_and(|(_, found)| found.as_str() == name)
    }

    /// The name of each `Ok(…)` and `Err(…)` without its union that `value` gives, itself or in a branch.
    fn bare_results(&self, value: ExprId) -> Vec<(ExprId, Name)> {
        let mut found = Vec::new();
        let mut open = vec![value];
        while let Some(value) = open.pop() {
            found.extend(self.bare_result(value));
            open.extend(self.given_by(value).into_iter().rev());
        }
        found
    }
}
