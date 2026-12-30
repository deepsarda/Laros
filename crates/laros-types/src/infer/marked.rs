//! What only a function may do that says whether it reads or writes (API reference → 7. Other services).

use laros_base::ItemKind;
use laros_diagnostics::messages::T035;
use laros_hir::ExprId;

use crate::decl::{DeclDb, is_mark};

use super::InferCtx;

impl InferCtx<'_> {
    /// Checks that the function around `call`, which calls a service as `named`, says whether that reads or writes
    /// (API reference → 7. Other services). What the code of anything else may call is for the graph.
    pub(super) fn check_marked(&mut self, call: ExprId, named: &str) {
        let marks = &self
            .db
            .signature_body(self.item)
            .signature_entries
            .attr_args;
        let is_marked = marks.iter().any(|it| is_mark(&it.attr));
        let is_function = self.item.kind == ItemKind::Function && self.item.container.is_none();
        if is_function
            && !is_marked
            && let Some(function) = self.item.name.ident()
        {
            let error = T035::CallsAService {
                function: function.clone(),
                call: named.to_owned(),
            };
            self.emit_expr(call, error);
        }
    }
}
