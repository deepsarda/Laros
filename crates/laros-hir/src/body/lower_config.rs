//! The block body of a `config` (Compiler → 10. The front end → Bodies, "What becomes a body"):
//! each setting with its value, and each `env` default. Each `env` entry's type and attributes
//! are in its signature body.

use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::item_tree::{has_token, setting_key};

use super::LowerCtx;
use super::lower_shared::name_of;
use super::model::{BlockRole, Expr, Stmt, StmtId};

impl LowerCtx {
    /// The settings and `env` defaults directly under `node`, a config or a setting, in written
    /// order.
    pub(super) fn lower_config_items(&mut self, node: &SyntaxNode) -> Vec<StmtId> {
        laros_base::maybe_grow(|| {
            let mut stmts = Vec::new();
            for child in node.children() {
                if let Some(entry) = ast::ConfigEntry::cast(child.clone()) {
                    stmts.push(self.lower_setting(&entry));
                } else if let Some(block) = ast::EnvBlock::cast(child) {
                    let defaults = block.env_decls();
                    stmts.extend(defaults.filter_map(|entry| self.lower_env_default(&entry)));
                }
            }
            stmts
        })
    }

    /// One setting: its value, then what's nested in it. Each keeps its own place, so a value
    /// that's missing is never taken for the next setting's.
    fn lower_setting(&mut self, entry: &ast::ConfigEntry) -> StmtId {
        let value = match entry.value() {
            Some(value) => Some(self.lower_expr(value.syntax(), BlockRole::Value)),
            None if has_token(entry.syntax(), SyntaxKind::L_BRACE) => None,
            // `env: { … }`, whose braces are the block's.
            None if entry.env_blocks().next().is_some() => None,
            None => Some(self.alloc_expr(Expr::Missing, None)),
        };
        let setting = Stmt::Setting {
            key: setting_key(entry.config_key()),
            value,
            nested: self.lower_config_items(entry.syntax()),
        };
        self.alloc_stmt(setting, Some(entry.syntax()))
    }

    /// The default of the `env` entry `entry`, when it has an `=`.
    fn lower_env_default(&mut self, entry: &ast::EnvDecl) -> Option<StmtId> {
        if !has_token(entry.syntax(), SyntaxKind::EQ) {
            return None;
        }
        let default = Stmt::EnvDefault {
            name: name_of(entry.name_def().as_ref().map(AstNode::syntax)),
            value: self.lower_child_expr(entry.expr(), BlockRole::Value),
        };
        Some(self.alloc_stmt(default, Some(entry.syntax())))
    }
}
