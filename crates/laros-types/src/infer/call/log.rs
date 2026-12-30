//! A log line: `log.info("saved", id: todo.id)` (API reference → 16.1 `log`).

use laros_base::Name;
use laros_diagnostics::messages::T015;
use laros_hir::{CallArg, Expr, ExprId, Literal};

use crate::fits::KeptAs;
use crate::ty::Ty;

use super::super::InferCtx;

impl InferCtx<'_> {
    /// Types the values of the log line `call` with its `level`. Its message is a text that's written right there,
    /// and each value behind it has a name.
    pub(super) fn call_log(&mut self, call: ExprId, level: &Name, args: &[CallArg]) {
        // A refused part has its error.
        let is_written = |arg: &CallArg| {
            let value = &self.body.exprs[arg.value];
            matches!(value, Expr::Lit(Literal::String(_)) | Expr::Refused { .. })
        };
        if !args.first().is_some_and(is_written) {
            let at = args.first().map_or(call, |arg| arg.value);
            let call = format!("log.{level}");
            self.emit_expr(at, T015::MessageNotWritten { call });
        }
        for (at, arg) in args.iter().enumerate() {
            let has_no_name = at > 0 && arg.name.is_none();
            if has_no_name {
                self.emit_expr(arg.value, T015::LogUnnamedArg {});
            }
            let ty = self.type_expr(arg.value, has_no_name.then_some(&Ty::Unknown));
            if at > 0 {
                self.check_logged(arg.value, &ty);
                self.check_kept(arg.value, &ty, KeptAs::Log);
            }
        }
    }
}
