//! The block body of a `config` (Compiler → 10. The front end → Bodies, "What becomes a body"):
//! each setting's value and each `env` default is code. Each `env` entry's type and attribute
//! arguments are in its signature body.

use laros_syntax::ast::{self, AstNode};

use crate::item_tree::{ConfigPart, config_parts};

use super::LowerCtx;
use super::model::{BlockRole, Stmt, StmtId};

impl LowerCtx {
    /// A config's block: each setting's value and each `env` default, a statement each, in
    /// written order, a setting's own value before what's nested in it.
    pub(super) fn lower_config_values(&mut self, config: &ast::ConfigDecl) -> Vec<StmtId> {
        config_parts(config)
            .into_iter()
            .filter_map(|part| match part {
                ConfigPart::Setting(entry) => entry.value(),
                ConfigPart::Env(entry) => entry.expr(),
            })
            .map(|value| {
                let expr = self.lower_expr(value.syntax(), BlockRole::Value);
                self.alloc_stmt(Stmt::Expr(expr), Some(value.syntax()))
            })
            .collect()
    }
}
