//! Pure HIR inspection of `@allow(lint, "reason")` attributes.
//!
//! `laros-db` handles Salsa lookup of the declaration/body referenced by `Diagnostic::allow_on`;
//! the attribute shape rule itself lives once here on [`Body`].

use laros_base::Name;

use crate::literal::Literal;

use super::model::{AttrArgs, Body, CallArg, Expr, ExprId, Stmt, StmtId};
use super::visit::{BodyVisitor, walk_expr};

/// Whether the code that it visits has `value` in it.
struct Holds {
    value: ExprId,
    is_found: bool,
}

impl BodyVisitor for Holds {
    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        self.is_found |= expr == self.value;
        walk_expr(self, body, expr);
    }
}

impl Body {
    /// Returns whether `attrs` contains an `@allow(lint, "non-empty reason")` matching `lint`.
    ///
    /// Requires exactly two positional arguments: the bare lint name and a non-empty plain
    /// string literal (lowered to [`Expr::Lit`] with [`Literal::String`]).
    #[must_use]
    pub fn has_allow_attr(&self, attrs: &[AttrArgs], lint: &str) -> bool {
        let mut attrs = attrs.iter();
        attrs.any(|attr| self.is_allow(&attr.attr, attr.args.as_deref(), lint))
    }

    fn is_allow(&self, attr: &Name, args: Option<&[CallArg]>, lint: &str) -> bool {
        if attr.as_str() != "allow" {
            return false;
        }
        let Some(args) = args else {
            return false;
        };
        if args.len() != 2 || args[0].name.is_some() || args[1].name.is_some() {
            return false;
        }
        let Expr::Path(path) = &self.exprs[args[0].value] else {
            return false;
        };
        if path.segments.len() != 1 || path.segments[0].as_str() != lint {
            return false;
        }
        matches!(
            &self.exprs[args[1].value],
            Expr::Lit(Literal::String(text)) if !text.trim().is_empty()
        )
    }

    /// Returns whether the code `value` is in a variable, a function or a field with a matching `@allow`, however
    /// deep (Language specification → Attributes → Silencing a lint, rule 2).
    #[must_use]
    pub fn code_has_allow(&self, value: ExprId, lint: &str) -> bool {
        let mut code = Holds {
            value,
            is_found: false,
        };
        for (stmt, _) in self.stmts.iter() {
            if self.stmt_has_allow(stmt, lint) {
                code.visit_stmt(self, stmt);
            }
        }
        let entries = &self.signature_entries;
        for attr in &entries.field_attr_args {
            if self.is_allow(&attr.attr, attr.args.as_deref(), lint) {
                let mut defaults = entries.field_defaults.iter();
                if let Some((_, default)) = defaults.find(|(field, _)| *field == attr.member) {
                    code.visit_expr(self, *default);
                }
            }
        }
        code.is_found
    }

    /// Returns whether the statement `stmt_id` in this body carries a matching
    /// `@allow(lint, "non-empty reason")` attribute.
    ///
    /// Returns `false` if `stmt_id` is out of bounds or is not a declaration statement with
    /// attributes (`Stmt::Value` or `Stmt::Function`).
    #[must_use]
    pub fn stmt_has_allow(&self, stmt_id: StmtId, lint: &str) -> bool {
        if stmt_id.into_raw() as usize >= self.stmts.len() {
            return false;
        }
        match &self.stmts[stmt_id] {
            Stmt::Value { attr_args, .. } => self.has_allow_attr(attr_args, lint),
            Stmt::Function(ib) => self.has_allow_attr(&self.inner[*ib].attr_args, lint),
            Stmt::Ref { .. }
            | Stmt::Mount { .. }
            | Stmt::Effect { .. }
            | Stmt::Assign { .. }
            | Stmt::Expr(_)
            | Stmt::If { .. }
            | Stmt::For { .. }
            | Stmt::While { .. }
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::AfterResponse(_)
            | Stmt::Markup(_)
            | Stmt::Head(_)
            | Stmt::Style(_)
            | Stmt::Assert(_)
            | Stmt::Mock { .. }
            | Stmt::Provide(_)
            | Stmt::Setting { .. }
            | Stmt::EnvDefault { .. }
            | Stmt::Catch { .. }
            | Stmt::Refused(_)
            | Stmt::Missing => false,
        }
    }
}
