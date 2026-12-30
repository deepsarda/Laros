//! `send(chunk)` and `report(status)`: what a function sends while it runs (Language specification → Types → Streams,
//! rules 5 and 6). What they take depends on the function that they're in, so no file of the library declares them.

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T018;
use laros_hir::{CallArg, ExprId, ItemKind};

use crate::fits::as_stream_ty;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::assign::Code;
use super::args::AskedParam;

impl InferCtx<'_> {
    /// Types a call of `send`, whose answer is whether anybody is still there to read the stream.
    pub(in crate::infer::call) fn call_send(&mut self, expr_id: ExprId, args: &[CallArg]) -> Ty {
        if let Some(together) = &self.scope.together {
            let callee = together.callee().to_owned();
            self.emit_expr(expr_id, T018::SendTogether { callee });
            self.read_args(args);
        } else if let Some(chunk) = self.scope.sends.clone() {
            let chunk = AskedParam::new(Name::new("chunk"), chunk, false);
            self.check_args_simple(expr_id, "send", &[chunk], args);
        } else {
            self.say_no_stream(expr_id);
            self.read_args(args);
        }
        Ty::BOOLEAN
    }

    /// Types a call of `report`, in a function with a `reports` clause.
    pub(in crate::infer::call) fn call_report(&mut self, expr_id: ExprId, args: &[CallArg]) -> Ty {
        if let Some(status) = self.scope.reports.clone() {
            let status = AskedParam::new(Name::new("status"), status, false);
            self.check_args_simple(expr_id, "report", &[status], args);
        } else {
            self.emit_expr(expr_id, T018::ReportWithoutClause {});
            self.read_args(args);
        }
        Ty::Void
    }

    fn say_no_stream(&mut self, send: ExprId) {
        let function = match &self.scope.running.code {
            Code::Function(name) => Some(name),
            Code::Item if self.item.kind == ItemKind::Function => self.item.name.ident(),
            Code::Item | Code::Lambda | Code::Effect | Code::Block => None,
        };
        let (Some(function), Some(returns)) = (function, &self.scope.expected_ret) else {
            self.emit_expr(send, T018::SendOutsideStream {});
            return;
        };
        if returns.is_unknown() || as_stream_ty(returns).is_some() {
            return;
        }
        let (function, returns) = (function.clone(), Arg::Ty(self.print_ty(returns)));
        self.emit_expr(send, T018::SendWithoutStream { function, returns });
    }
}
