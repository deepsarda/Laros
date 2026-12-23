//! A use of a database file whose name isn't one plain name. The file has the one error
//! (`F052`), so nothing is said where code writes it. `db/order-items.lr` written as its name
//! is reads as a difference, `db.order` less `items.all()`, and neither `order` nor `items` is
//! a name of anything.

use laros_base::Name;

use crate::body::{BinaryOp, Expr, ExprId};
use crate::scope::ProjectModules;

use super::ctx::ResolveCtx;

/// How far code has written a misnamed database file's name.
pub(super) struct WrittenSoFar {
    /// The expression that ends with what's written: `db.order`, then `db.order-line`.
    end: ExprId,
    /// `order`, then `order-line`.
    name: String,
}

impl ResolveCtx<'_> {
    /// Notes that `field` writes `db.<name>`, when a misnamed file's name starts so.
    pub(super) fn begin_db_file_name(
        &mut self,
        modules: &ProjectModules,
        field: ExprId,
        name: &Name,
    ) {
        if modules.starts_a_misnamed_file(name.as_str()) {
            self.db_file_name = Some(WrittenSoFar {
                end: field,
                name: name.as_str().to_owned(),
            });
        }
    }

    /// Resolves the operands of `binary`. When a `-` in it goes on with a misnamed database
    /// file's name, the name the right side starts with is a part of that.
    pub(super) fn resolve_operands(
        &mut self,
        binary: ExprId,
        op: BinaryOp,
        lhs: ExprId,
        rhs: ExprId,
    ) {
        self.resolve_expr(lhs);
        if op == BinaryOp::Sub
            && let Some(so_far) = &self.db_file_name
            && self.ends_with(lhs, so_far.end)
            && let Some((head, name)) = self.starts_with_name(rhs)
            && let Some(project) = self.project
        {
            let name = format!("{}-{name}", so_far.name);
            self.db_file_name = None;
            if project.modules().starts_a_misnamed_file(&name) {
                self.db_file_name_part = Some(head);
                if head == rhs {
                    self.db_file_name = Some(WrittenSoFar { end: binary, name });
                }
            }
        }
        self.resolve_expr(rhs);
    }

    /// Whether the code of `expr` ends with that of `end`: `1 + db.order` ends with `db.order`.
    fn ends_with(&self, mut expr: ExprId, end: ExprId) -> bool {
        while expr != end {
            let (Expr::Binary { rhs: last, .. } | Expr::Unary { operand: last, .. }) =
                &self.body.exprs[expr]
            else {
                return false;
            };
            expr = *last;
        }
        true
    }

    /// The name the code of `expr` starts with, `items` of `items.all()?`, and its expression.
    fn starts_with_name(&self, mut expr: ExprId) -> Option<(ExprId, &Name)> {
        loop {
            let code = &self.body.exprs[expr];
            if let Expr::Path(path) = code {
                return path.segments.first().map(|name| (expr, name));
            }
            let (Expr::Field { base: first, .. }
            | Expr::Index { base: first, .. }
            | Expr::Call { callee: first, .. }
            | Expr::Try(first)
            | Expr::ChainEnd(first)
            | Expr::Binary { lhs: first, .. }) = code
            else {
                return None;
            };
            expr = *first;
        }
    }
}
