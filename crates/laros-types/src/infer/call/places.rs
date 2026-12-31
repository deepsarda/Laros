//! What only works in some places. `redirect`, `raise` and `notFound` end a page or a part of it, so they go where a
//! page, a layout or a component would show something (API reference → 13.1 Going somewhere). `http` runs on a server
//! (7.2 `http.browser`).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T018;
use laros_hir::{BodyKind, ExprId, FileKind, classify_file_kind};

use super::super::InferCtx;
use super::super::assign::Code;

/// Code of a component that shows nothing itself.
#[derive(Clone, Copy)]
enum Aside {
    /// The function of an action or a form.
    Task,
    Effect,
    /// A handler, or a function that one calls.
    Later,
}

impl InferCtx<'_> {
    fn aside(&self) -> Option<Aside> {
        if self.scope.kind == BodyKind::WaitedCalls {
            Some(Aside::Task)
        } else if matches!(self.scope.running.code, Code::Effect) {
            Some(Aside::Effect)
        } else {
            self.scope.throws_are_bugs.then_some(Aside::Later)
        }
    }

    /// Checks where the `raise` at `expr` stands, which raises what it's given or else the failure of its arm.
    pub(in super::super) fn check_raise(&mut self, expr: ExprId, is_given: bool) {
        // In code that waits for a call, it passes the call's failure on, as a `?` there does.
        let passes_on = !is_given && self.scope.in_failed_arm;
        let waits = !self.scope.in_component || self.scope.kind == BodyKind::WaitedCalls;
        if passes_on && waits {
            return;
        }
        let mistake: Message = match self.aside() {
            _ if !self.scope.in_component => T018::RaiseOutsideComponent {}.into(),
            Some(Aside::Effect) => T018::RaiseInEffect {}.into(),
            Some(Aside::Task | Aside::Later) => T018::RaiseInHandler {}.into(),
            None if !is_given && !passes_on => T018::RaiseOutsideFailed {}.into(),
            None => return,
        };
        self.emit_expr(expr, mistake);
    }

    /// Checks where the `notFound` at `expr` stands.
    pub(in super::super) fn check_not_found(&mut self, expr: ExprId) {
        let mistake: Message = match self.aside() {
            _ if !self.scope.in_component => T018::RaiseOutsideComponent {}.into(),
            Some(Aside::Effect) => T018::NotFoundInEffect {}.into(),
            Some(Aside::Task | Aside::Later) => T018::NotFoundInHandler {}.into(),
            None => return,
        };
        self.emit_expr(expr, mistake);
    }

    /// Checks where the call of `redirect`, whose name is `callee`, stands. What another function does that's called
    /// there isn't followed.
    pub(super) fn check_redirect(&mut self, callee: ExprId) {
        let file = classify_file_kind(&self.item.file).kind;
        let mistake: Message = if !self.scope.in_component {
            if file == FileKind::RouteServer {
                T018::RedirectInRawRoute {}.into()
            } else if file.is_server_file() {
                T018::RedirectOnServer {}.into()
            } else {
                T018::RaiseOutsideComponent {}.into()
            }
        } else {
            match self.aside() {
                Some(Aside::Task) => T018::RedirectInTask {}.into(),
                Some(Aside::Effect) => T018::RedirectInEffect {}.into(),
                Some(Aside::Later) => T018::RedirectInHandler {}.into(),
                None => return,
            }
        };
        self.emit_expr(callee, mistake);
    }

    /// Whether `http`, whose function is called, stands in code of the browser, and says so. A function that's shared
    /// may run on a server, and what calls it isn't followed.
    pub(super) fn is_http_in_browser(&mut self, http: ExprId) -> bool {
        let file = classify_file_kind(&self.item.file).kind;
        let is_wrong =
            self.scope.in_component || matches!(file, FileKind::Client | FileKind::Worker);
        if is_wrong {
            self.emit_expr(http, T018::HttpInBrowser {});
        }
        is_wrong
    }
}
