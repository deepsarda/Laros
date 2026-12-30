//! Which code of a body is read right now: the declaration's own, a function's in it, a lambda's or an effect's, and
//! what holds there.

use laros_hir::{BodyKind, ExprId, InnerBodyId};

use crate::ty::Ty;

use super::InferCtx;
use super::assign::{Code, RunningCode};
use super::call::Together;
use super::expr::OfLambda;
use super::markup::AddressOf;

/// Control-flow and reactive context saved/restored atomically across closures, nested functions,
/// timers, and `mount`/`effect` blocks.
#[derive(Debug, Clone)]
pub(super) struct ScopeState {
    pub(super) running: RunningCode,
    pub(super) kind: BodyKind,
    /// Whether a call in it may fail for reasons of the platform.
    pub(super) may_fail: bool,
    pub(super) expected_ret: Option<Ty>,
    /// The type of the chunks, where it's a function's that sends some. It may end, and `return` stand alone,
    /// without a value.
    pub(super) sends: Option<Ty>,
    /// The type of the progress that its function reports, by its `reports` clause.
    pub(super) reports: Option<Ty>,
    /// In a loop that a `break` can leave, whether one does.
    pub(super) in_loop: Option<bool>,
    /// Whether a `raise` on its own has a failure to pass on: that of the `Failed` arm around it.
    pub(super) in_failed_arm: bool,
    pub(super) in_derived_init: bool,
    pub(super) in_component: bool,
    /// Whether nobody could do anything about a throw of a package there, so that it's a bug.
    pub(super) throws_are_bugs: bool,
    /// What a `mount` keeps, where that's what is read.
    pub(super) mount_value: Option<ExprId>,
    pub(super) of_lambda: OfLambda,
    /// Where the value goes that the code gives, if a choice there may be between values of several types.
    pub(super) several_in: Option<SeveralIn>,
    /// What starts this code together with other code, if anything does.
    pub(super) together: Option<Together>,
    /// What a `?` leaves, where that's the code around this lambda and not the lambda.
    pub(super) left_by_try: Option<LeftByTry>,
}

/// A place where each value of a choice is asked by itself whether it can stand there, so that they need no one type.
#[derive(Debug, Clone)]
pub(super) enum SeveralIn {
    /// The address of an attribute, `src` in `src=@{photo ?? "/none.png"}`.
    Address(AddressOf),
    /// A text, as in `title=@{size ?? "none"}` and `"Size: @{size ?? "none"}"`.
    Text,
    /// What a page shows, which is markup too: `@{if (isNew) <b>New</b> else count}`.
    Page,
}

impl ScopeState {
    /// The start of the code `running` in a body of the `kind`.
    pub(super) const fn new(running: RunningCode, kind: BodyKind) -> Self {
        Self {
            running,
            kind,
            may_fail: false,
            expected_ret: None,
            sends: None,
            reports: None,
            in_loop: None,
            in_failed_arm: false,
            in_derived_init: false,
            in_component: false,
            throws_are_bugs: false,
            mount_value: None,
            of_lambda: OfLambda::new(),
            several_in: None,
            together: None,
            left_by_try: None,
        }
    }

    /// Whether it's the code of a component, a page, a layout or a store itself, and not of a function, a lambda or
    /// an effect in it. A `mut` there is state.
    pub(super) const fn holds_state(&self) -> bool {
        self.in_component && matches!(self.running.code, Code::Item)
    }

    /// The attribute whose address the code gives.
    pub(super) const fn address(&self) -> Option<&AddressOf> {
        match &self.several_in {
            Some(SeveralIn::Address(of)) => Some(of),
            Some(SeveralIn::Text | SeveralIn::Page) | None => None,
        }
    }

    pub(super) const fn is_of_a_lambda(&self) -> bool {
        matches!(self.running.code, Code::Lambda)
    }
}

/// The function or the lambda that a `?` leaves.
#[derive(Debug, Clone)]
pub(super) struct LeftByTry {
    pub(super) is_lambda: bool,
    pub(super) returns: Option<Ty>,
}

impl InferCtx<'_> {
    /// Atomically swaps in a closure/nested scope (`ScopeState` + `NarrowEnv::for_closure`), runs
    /// `f`, and returns `(output, inner_scope)` after restoring both outer states cleanly.
    pub(super) fn with_closure_scope<R>(
        &mut self,
        code: Code,
        expected_ret: Option<Ty>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> (R, ScopeState) {
        let next_narrow = self.narrow.for_closure(|place| self.lifetime_of(place));
        let throws_are_bugs = matches!(code, Code::Effect | Code::Block);
        let running = RunningCode {
            code,
            depth: self.scope.running.depth + 1,
        };
        let next_scope = ScopeState {
            expected_ret,
            in_component: self.scope.in_component,
            throws_are_bugs: self.scope.throws_are_bugs
                || (throws_are_bugs && self.scope.kind == BodyKind::Lifetime),
            ..ScopeState::new(running, self.scope.kind)
        };
        let saved_narrow = std::mem::replace(&mut self.narrow, next_narrow);
        let saved_scope = std::mem::replace(&mut self.scope, next_scope);
        let saved_assigned = std::mem::take(&mut self.assigned);
        let out = f(self);
        self.assigned = saved_assigned;
        let inner_scope = std::mem::replace(&mut self.scope, saved_scope);
        self.narrow = saved_narrow;
        (out, inner_scope)
    }

    /// Reads with `read` what goes to `several_in`, or somewhere else.
    pub(super) fn read_for<R>(
        &mut self,
        several_in: Option<SeveralIn>,
        read: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let around = std::mem::replace(&mut self.scope.several_in, several_in);
        let out = read(self);
        self.scope.several_in = around;
        out
    }

    /// What a `?` here leaves: the function or the lambda it stands in, except in the lambda that `Async.all` or
    /// `Async.settled` takes over a list (Errors → The ? operator, rule 6).
    pub(super) fn left_by_try(&self) -> LeftByTry {
        self.scope.left_by_try.clone().unwrap_or_else(|| LeftByTry {
            is_lambda: self.scope.is_of_a_lambda(),
            returns: self.scope.expected_ret.clone(),
        })
    }

    /// Says that what's read from here on, up to the end of the closure, is in the body `inner`.
    pub(super) fn enter(&mut self, inner: InnerBodyId) {
        self.scope.kind = self.body_kinds.inner[&inner];
        self.scope.throws_are_bugs = self.scope.kind == BodyKind::Lifetime
            && (self.scope.throws_are_bugs || self.is_run_for_what_it_does(inner));
    }
}
