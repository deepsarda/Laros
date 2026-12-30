//! What a call gives where it's written: the function's value, an `Async` or a `Result` (Language
//! specification → Expressions → Calls, rule 6, and Statements → Statements in a test, rule 9).
//! [`given`] is the only place that decides it, and whether the call may fail for reasons of the
//! platform: a `?` and a `match` ask here.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T018, T019};
use laros_hir::{BodyKind, CallArg, Expr, ExprId};

use crate::decl::Runs;
use crate::fits::{as_async_ty, as_result_ty, as_stream_ty, std_adt_named};
use crate::ty::Ty;

use super::InferCtx;

/// What a call gives.
struct Given {
    ty: Ty,
    /// Whether it may fail for reasons of the platform there, so that a `?` can pass that on and a
    /// `match` has a `Failed`. One body can't tell whether a plain function passes such a failure on,
    /// so it's true for each that might.
    ///
    /// Whether the call does fail is for the graph, and so is the error for one with neither a `?`
    /// nor a `match` (Errors → The ? operator, rule 4).
    may_fail: bool,
}

/// What a body of the kind `caller` gets when it calls a function that runs at `runs`, returns a
/// `returns` and `reports` its progress.
fn given(runs: Runs, caller: BodyKind, returns: Ty, reports: Ty) -> Given {
    match (caller, runs) {
        (_, Runs::Library) => match waited_for(&returns) {
            Some(ty) if caller != BodyKind::Lifetime => Given {
                ty,
                may_fail: caller == BodyKind::WaitedCalls,
            },
            // Its file says when it may fail. None of those that are there do.
            _ => Given {
                ty: returns,
                may_fail: false,
            },
        },
        // It may throw, which isn't a failure of the platform's: `type_given_by_package` says who decides about it.
        (_, Runs::Foreign { .. }) => Given {
            ty: returns,
            may_fail: false,
        },
        (BodyKind::WaitedCalls, _) => Given {
            ty: returns,
            may_fail: true,
        },
        (BodyKind::Lifetime, Runs::Exposed | Runs::Worker) => Given {
            ty: live(returns, reports),
            may_fail: false,
        },
        // The browser can't call it, and that's the one error it has.
        (BodyKind::Lifetime, Runs::Server) => Given {
            ty: returns,
            may_fail: true,
        },
        (BodyKind::Lifetime, Runs::Caller) => Given {
            ty: returns,
            may_fail: false,
        },
        (BodyKind::Test, Runs::Exposed) => Given {
            ty: as_the_browser_gets_it(returns),
            may_fail: false,
        },
        // A failure of the platform fails the test.
        (BodyKind::Test, Runs::Server | Runs::Worker | Runs::Caller) => Given {
            ty: returns,
            may_fail: false,
        },
    }
}

/// `Async<T, E, S>` for a function that returns a `Result<T, E>`, and the `Stream` itself for one that
/// returns a `Stream`.
pub(super) fn live(returns: Ty, reports: Ty) -> Ty {
    if as_stream_ty(&returns).is_some() {
        return returns;
    }
    let (value, error) = match as_result_ty(&returns) {
        Some((value, error)) => (value.clone(), error.clone()),
        None => (returns, Ty::Never),
    };
    std_adt_named("Async", [value, error, reports])
}

/// `Result<T, E>` for a function of the library that returns an `Async<T, E>`, like `upload.text()`, where its call is
/// waited for: no live value is there (Language specification → Types → Live types, rule 3).
fn waited_for(returns: &Ty) -> Option<Ty> {
    if let Ty::Adt(read) = returns
        && read.def.is_std_named("Async")
        && let [value, error, ..] = &read.args[..]
    {
        Some(std_adt_named("Result", [value.clone(), error.clone()]))
    } else {
        None
    }
}

/// `Result<T, RequestError<E>>`, with the whole list as the `T` of a `Stream`.
fn as_the_browser_gets_it(returns: Ty) -> Ty {
    let (value, error) = if let Some((value, error)) = as_result_ty(&returns) {
        (value.clone(), error.clone())
    } else if let Some((chunk, error)) = as_stream_ty(&returns) {
        (std_adt_named("List", [chunk.clone()]), error.clone())
    } else {
        (returns, Ty::Never)
    };
    std_adt_named("Result", [value, std_adt_named("RequestError", [error])])
}

impl InferCtx<'_> {
    /// Notes the call `call` of a function that runs at `runs`, and gives its type.
    pub(super) fn type_given_by(
        &mut self,
        call: ExprId,
        runs: Runs,
        returns: Ty,
        reports: Ty,
    ) -> Ty {
        let Given { ty, may_fail } = given(runs, self.scope.kind, returns, reports);
        if may_fail {
            self.note_failing(call);
        }
        match runs {
            Runs::Foreign { waits } => self.type_given_by_package(call, ty, waits),
            Runs::Exposed | Runs::Server | Runs::Worker | Runs::Caller | Runs::Library => ty,
        }
    }

    /// Notes the call `call` of a function that runs at `runs` where one of its `args`, whose types are
    /// known, may fail: what a lambda passes on arrives at the call that it's given to (The ? operator,
    /// rule 6).
    pub(super) fn pass_failures_on(&mut self, call: ExprId, runs: Runs, args: &[CallArg]) {
        if runs == Runs::Library && args.iter().any(|arg| self.may_fail_inside(arg.value)) {
            self.note_failing(call);
        }
    }

    pub(super) fn note_failing(&mut self, call: ExprId) {
        self.failing_calls.insert(call);
        self.scope.may_fail = true;
    }

    /// Whether calling the argument `arg` may fail for reasons of the platform.
    pub(super) fn may_fail_inside(&self, arg: ExprId) -> bool {
        if matches!(self.body.exprs[arg], Expr::Lambda(_)) {
            return self.failing_calls.contains(&arg);
        }
        let ty = self.expr_ty.get(arg);
        let ty = ty.map(|ty| self.unifier.resolve_shallow(ty));
        self.scope.kind == BodyKind::WaitedCalls && matches!(ty, Some(Ty::Fn(_)))
    }

    /// Whether `value` comes from a call that may fail for reasons of the platform, itself or down its
    /// chain of members and methods: `listNotes().length` (The ? operator, rule 4).
    pub(super) fn may_fail(&self, mut value: ExprId) -> bool {
        while !self.failing_calls.contains(&value) {
            // The member of `listNotes().first()` is what's called.
            if let Expr::Call { callee, .. } = self.body.exprs[value] {
                value = callee;
            }
            let (Expr::ChainEnd(inner) | Expr::Field { base: inner, .. }) = self.body.exprs[value]
            else {
                return false;
            };
            value = inner;
        }
        true
    }

    /// The error for the `Async` or the `Result` that `expr` is, where what it holds is wanted: `does`
    /// says whether that would do there. Gives whether it is one.
    pub(super) fn emit_not_yet_open(
        &mut self,
        expr: ExprId,
        found: &Ty,
        does: impl FnOnce(&Self, &Ty) -> bool,
    ) -> bool {
        let is_async = as_async_ty(found).is_some();
        let value = as_async_ty(found).or_else(|| as_result_ty(found).map(|(value, _)| value));
        let Some(value) = value.filter(|value| does(self, value)) else {
            return false;
        };
        let value = Arg::Ty(self.print_ty(value));
        if is_async {
            self.emit_expr(expr, T018::NotHereYet { value });
        } else {
            self.emit_expr(expr, T019::StillInResult { value });
        }
        true
    }
}
