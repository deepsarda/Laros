//! Calls that start together: `Async.all` and `Async.settled` (Language specification → Expressions → Starting
//! calls together, and Types → Combining reads). What they give depends on the body they stand in, so no file of the
//! library declares them.

use std::slice::from_ref;

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T015, T017, T018};
use laros_hir::{BodyKind, CallArg, Expr, ExprId, ItemKind, Resolution, StdId};

use crate::fits::{FitSite, as_async_ty, as_list_ty, as_result_ty, fits, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::expr::said_by;
use super::super::near_names::name_in;

/// What starts code together with other code.
#[derive(Debug, Clone, Copy)]
pub(in crate::infer) enum Together {
    /// `Async.all`
    All,
    /// `Async.settled`, which holds each failure.
    Settled,
}

impl Together {
    pub(in crate::infer) fn callee(&self) -> &'static str {
        match self {
            Self::All => "Async.all",
            Self::Settled => "Async.settled",
        }
    }
}

/// The type of what a call gives, and that of its own errors, or `never`.
type Outcome = (Ty, Ty);

fn list_of(item: Ty) -> Ty {
    std_adt_named("List", [item])
}

impl InferCtx<'_> {
    /// Whether `value` is a call of `Async.all`.
    pub(in crate::infer) fn is_async_all(&self, value: ExprId) -> bool {
        if let Expr::Call { callee, .. } = &self.body.exprs[value]
            && let Expr::Field { base, name, .. } = &self.body.exprs[*callee]
            && let Some(Resolution::Std(of)) = self.res.expr_resolutions.get(*base)
        {
            of.name() == "Async" && name.as_str() == "all"
        } else {
            false
        }
    }

    /// Types the call `call` of `Async.all` or `Async.settled`. `None` for any other function of `Async`.
    pub(in crate::infer::call) fn call_together(
        &mut self,
        call: ExprId,
        of: StdId,
        name: &Name,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let (callee, settles) = match (of.name(), name.as_str()) {
            ("Async", "all") => ("Async.all", false),
            ("Async", "settled") => ("Async.settled", true),
            _ => return None,
        };
        let is_unused = self.unused == Some(call);
        let mut names = args.iter().map(|arg| arg.name.as_ref()).enumerate();
        if let Some((at, name)) = names.find_map(|(at, name)| Some((at, name?))) {
            self.emit_no_parameter(name_in(call, at), callee, name, &[]);
            self.read_args(args);
            return Some(Ty::Unknown);
        }
        if args.is_empty() {
            let message = T015::WrongArgCount {
                callee: callee.to_owned(),
                expected: "at least 1 argument".to_owned(),
                found: Arg::Count(0),
            };
            self.emit_expr(call, message);
            return Some(Ty::Unknown);
        }

        let values: Vec<ExprId> = args.iter().map(|arg| arg.value).collect();
        if self.scope.kind == BodyKind::Lifetime {
            let lambda = values.iter().find(|&&value| self.is_lambda(value));
            if settles {
                self.emit_expr(call, T018::SettledInComponent {});
            } else if let Some(&lambda) = lambda {
                self.emit_expr(lambda, T018::AllOfListInComponent {});
            } else {
                return Some(self.combine_reads(call, &values));
            }
            self.read_args(args);
            return Some(Ty::Unknown);
        }

        let mistakes_before = self.mistakes_so_far();
        let ty = match values[..] {
            [items, run] if self.is_run_for_each(run) => {
                self.start_for_each(call, items, run, settles, is_unused, expected)
            }
            _ => self.start_each(call, &values, settles, is_unused, expected),
        };
        // What it gives is wrong together with them.
        let has_mistake = self.mistakes_so_far() > mistakes_before;
        if settles && is_unused && !has_mistake {
            self.emit_expr(call, T017::DroppedSettled {});
        }
        Some(ty)
    }

    pub(super) fn is_lambda(&self, value: ExprId) -> bool {
        matches!(self.body.exprs[value], Expr::Lambda(_))
    }

    /// Whether the second argument `run` is a function for each item of a list, and no call to start.
    fn is_run_for_each(&self, run: ExprId) -> bool {
        match self.res.expr_resolutions.get(run) {
            Some(Resolution::Item(key)) => key.kind == ItemKind::Function,
            Some(&Resolution::Local(local)) => {
                matches!(self.types.local_ty.get(local), Some(Ty::Fn(_)))
            }
            _ => self.is_lambda(run),
        }
    }

    /// What `Async.settled` holds of a call that gives a `ty`.
    fn outcome_of(&self, ty: &Ty) -> Outcome {
        let ty = self.unifier.resolve_deep(ty);
        let Some((value, error)) = as_result_ty(&ty) else {
            return (ty, Ty::Never);
        };
        // In a test, a call gives the platform's failures itself.
        let error = if self.scope.kind == BodyKind::Test
            && let Ty::Adt(adt) = error
            && adt.def.is_std_named("RequestError")
        {
            &adt.args[0]
        } else {
            error
        };
        (value.clone(), error.clone())
    }

    /// `Async.all(getPost(a), getPost(b))` in a body with a lifetime: one read of them all.
    fn combine_reads(&mut self, call: ExprId, reads: &[ExprId]) -> Ty {
        let mut outcomes = Vec::with_capacity(reads.len());
        for &read in reads {
            let ty = self.type_expr(read, None);
            let ty = self.unifier.resolve_deep(&ty);
            if as_async_ty(&ty).is_some()
                && let Ty::Adt(adt) = &ty
                && let [value, error, ..] = &adt.args[..]
            {
                outcomes.push((value.clone(), error.clone()));
            } else if !ty.contains_unknown() {
                let message = T010::Mismatch {
                    found: Arg::Ty(self.print_ty(&ty)),
                    expected: Arg::Ty("Async".into()),
                };
                self.emit_expr(read, message);
            }
        }
        if outcomes.len() < reads.len() {
            return Ty::Unknown;
        }
        let (values, errors): (Vec<Ty>, Vec<Ty>) = outcomes.into_iter().unzip();
        let value = match self.join_with_unify(&values, FitSite::Normal) {
            Ok(value) => value,
            Err((first, second)) => {
                let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                self.emit_expr(call, T010::ReadsOfTwoTypes { first, second });
                return Ty::Unknown;
            }
        };
        let Some(error) = self.own_error(call, "Async.all", &errors) else {
            return Ty::Unknown;
        };
        for (&read, held) in reads.iter().zip(&values) {
            self.note_way_of_held(read, held, &value);
        }
        std_adt_named("Async", [list_of(value), error, Ty::Void])
    }

    /// The one type of the `errors` that several calls have of their own, or `never` where none has any. They have an
    /// error if there are two.
    fn own_error(&mut self, call: ExprId, callee: &str, errors: &[Ty]) -> Option<Ty> {
        let mut own = errors.iter().filter(|error| **error != Ty::Never);
        let Some(first) = own.next() else {
            return Some(Ty::Never);
        };
        let other = own.find(|&error| {
            error != first && !error.contains_unknown() && !first.contains_unknown()
        });
        let Some(second) = other else {
            return Some(first.clone());
        };
        let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(ty)));
        let callee = callee.to_owned();
        let message = T010::CallsOfTwoErrors {
            callee,
            first,
            second,
        };
        self.emit_expr(call, message);
        None
    }

    /// `Async.all(charge(a)?, charge(b)?)` and `Async.settled(charge(a), charge(b))` where calls are waited for.
    fn start_each(
        &mut self,
        call: ExprId,
        values: &[ExprId],
        settles: bool,
        is_unused: bool,
        expected: Option<&Ty>,
    ) -> Ty {
        let started = if settles {
            for &value in values {
                self.holds_failures_of(self.body.values_of(value));
            }
            Together::Settled
        } else {
            Together::All
        };
        let around = self.scope.together.replace(started);
        let ty = if settles {
            let mut outcomes = Vec::with_capacity(values.len());
            for &value in values {
                let ty = self.type_expr(value, None);
                outcomes.push(self.outcome_of(&ty));
            }
            self.settled(call, values, outcomes)
        } else if is_unused {
            // Each one is as on a line of its own, so they needn't have one type.
            for &value in values {
                self.type_unused(value);
            }
            Ty::Void
        } else {
            self.start_kept(call, values, expected)
        };
        self.scope.together = around;
        ty
    }

    /// Notes that an `Async.settled` gives what goes wrong in `values`, as a value of its list.
    pub(in crate::infer) fn holds_failures_of(&mut self, values: Vec<ExprId>) {
        self.types.held_failures.extend(values);
    }

    /// The calls of an `Async.all` whose values are kept, where `expected` is wanted.
    fn start_kept(&mut self, call: ExprId, values: &[ExprId], expected: Option<&Ty>) -> Ty {
        let item = self.expected_item(expected);
        let joined = if let Some(wanted) = said_by(item.as_ref()) {
            let types: Vec<Ty> = values
                .iter()
                .map(|&value| {
                    let ty = self.type_expr(value, Some(wanted));
                    self.unifier.resolve_deep(&ty)
                })
                .collect();
            // Two types are fine in a list of a union that takes both.
            let has_unfit = types
                .iter()
                .any(|ty| !fits(self.db, ty, wanted, FitSite::Normal).is_ok());
            let joined = self.join_with_unify(&types, FitSite::Normal);
            if has_unfit && joined.is_err() {
                joined
            } else {
                for (&value, ty) in values.iter().zip(&types) {
                    self.check_fit_and_record(value, ty, wanted, FitSite::Normal);
                }
                Ok(wanted.clone())
            }
        } else {
            self.type_as_one(
                values.len(),
                item.as_ref(),
                |at| from_ref(&values[at]),
                |this, at, expected| this.type_or_check(values[at], expected),
            )
        };
        match joined {
            Ok(value) => list_of(value),
            Err((first, second)) => {
                let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                self.emit_expr(call, T010::CallsOfTwoTypes { first, second });
                Ty::Unknown
            }
        }
    }

    /// `Async.all(items, (Item item) => charge(item)?)`, and the same with `Async.settled`.
    fn start_for_each(
        &mut self,
        call: ExprId,
        items: ExprId,
        run: ExprId,
        settles: bool,
        is_unused: bool,
        expected: Option<&Ty>,
    ) -> Ty {
        let list = self.type_expr(items, None);
        let list = self.unifier.resolve_deep(&list);
        let item = as_list_ty(&list).cloned();
        if item.is_none() && !list.contains_unknown() {
            let message = T010::Mismatch {
                found: Arg::Ty(self.print_ty(&list)),
                expected: Arg::Ty("List".into()),
            };
            self.emit_expr(items, message);
        }
        let item = item.unwrap_or(Ty::Unknown);
        let wanted = self.expected_item(expected);
        let wanted = said_by(wanted.as_ref()).filter(|_| !settles).cloned();
        let gives = wanted.unwrap_or_else(|| Ty::Var(self.unifier.fresh()));
        let function = Ty::func([item], gives.clone());
        let mut last = None;
        if let Expr::Lambda(lambda) = self.body.exprs[run] {
            let block = self.body.inner[lambda].block;
            last = self.last_stmt_expr(block);
            let started = if settles {
                self.holds_failures_of(self.body.values_of_block(block));
                Together::Settled
            } else {
                Together::All
            };
            let ty = self.type_lambda(run, lambda, Some(&function), Some(started));
            self.check_fit_and_record(run, &ty, &function, FitSite::Normal);
            self.record_expr_ty(run, ty);
        } else {
            let _ = self.check_expr(run, &function, FitSite::Normal);
            if !settles && self.may_fail_inside(run) {
                self.note_failing(call);
            }
        }
        let gives = self.unifier.resolve_deep(&gives);
        if gives.contains_var() {
            return Ty::Unknown;
        }
        if settles {
            let outcome = self.outcome_of(&gives);
            return self.settled(call, &[], vec![outcome]);
        }
        if !is_unused {
            return list_of(gives);
        }
        if as_result_ty(&gives).is_some() {
            let dropped = last.unwrap_or(call);
            self.emit_dropped_result(dropped);
        }
        Ty::Void
    }

    /// What `Async.settled` gives for calls with these `outcomes`: the `calls`, or a function's for each item.
    fn settled(&mut self, call: ExprId, calls: &[ExprId], outcomes: Vec<Outcome>) -> Ty {
        let (values, errors): (Vec<Ty>, Vec<Ty>) = outcomes.into_iter().unzip();
        let value = match self.join_with_unify(&values, FitSite::Normal) {
            Ok(value) => value,
            Err((first, second)) => {
                let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                self.emit_expr(call, T010::SettledOfTwoTypes { first, second });
                return Ty::Unknown;
            }
        };
        let Some(error) = self.own_error(call, "Async.settled", &errors) else {
            return Ty::Unknown;
        };
        for (&call, held) in calls.iter().zip(&values) {
            self.note_way_of_held(call, held, &value);
        }
        let error = std_adt_named("RequestError", [error]);
        list_of(std_adt_named("Result", [value, error]))
    }
}
