//! The calls that only work in some places. `redirect` ends a page, so it goes where a page, a layout or a component
//! would show something (API reference → 13.1 Going somewhere). `http` runs on a server (7.2 `http.browser`).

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
