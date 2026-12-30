//! Where `redirect` may stand: it ends a page, so it goes where a page, a layout or a component would show something
//! (API reference → 13.1 Going somewhere).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T018;
use laros_hir::{BodyKind, ExprId, FileKind, classify_file_kind};

use super::super::InferCtx;
use super::super::assign::Code;

impl InferCtx<'_> {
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
        } else if self.scope.kind == BodyKind::WaitedCalls {
            T018::RedirectInTask {}.into()
        } else if matches!(self.scope.running.code, Code::Effect) {
            T018::RedirectInEffect {}.into()
        } else if self.scope.throws_are_bugs {
            T018::RedirectInHandler {}.into()
        } else {
            return;
        };
        self.emit_expr(callee, mistake);
    }
}
