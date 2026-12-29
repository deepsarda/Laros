//! Pure HIR classification of event-handler inner bodies.
//!
//! Both name resolution (initializer ordering) and [`crate::compute_body_kinds`] share
//! [`Body::event_handler_bodies`] as the single source of truth for which lambdas run on an
//! element event rather than during render.

use std::collections::BTreeSet;

use super::model::{
    AttrPrefix, AttrValue, BinaryOp, BlockId, Body, ElseBranch, Expr, ExprId, InnerBodyId,
    MatchArmBody, Stmt, StmtId,
};

impl Body {
    /// Returns every inner body reachable as an event handler from an `on:` attribute's value,
    /// walking through `ChainEnd` (parenthesized chains), `if`/`else` branches, `match` arm
    /// bodies, nullish coalescing (`??`), and value blocks (including tail `if` statements).
    #[must_use]
    pub fn event_handler_bodies(&self) -> BTreeSet<InnerBodyId> {
        let mut out = BTreeSet::new();
        for (_, element) in self.elements.iter() {
            for attr in &element.attrs {
                if attr.prefix == AttrPrefix::On
                    && let AttrValue::Value(expr) = attr.value
                {
                    self.collect_event_handler_lambdas(expr, &mut out);
                }
            }
        }
        out
    }

    fn collect_event_handler_lambdas(&self, expr_id: ExprId, out: &mut BTreeSet<InnerBodyId>) {
        laros_base::maybe_grow(|| match &self.exprs[expr_id] {
            Expr::Lambda(ib_id) => {
                out.insert(*ib_id);
            }
            Expr::ChainEnd(inner) => self.collect_event_handler_lambdas(*inner, out),
            Expr::Binary {
                op: BinaryOp::Nullish,
                lhs,
                rhs,
            } => {
                self.collect_event_handler_lambdas(*lhs, out);
                self.collect_event_handler_lambdas(*rhs, out);
            }
            Expr::If {
                then_expr,
                else_expr,
                ..
            } => {
                self.collect_event_handler_lambdas(*then_expr, out);
                self.collect_event_handler_lambdas(*else_expr, out);
            }
            Expr::Match { arms, .. } => {
                for arm in arms {
                    match arm.body {
                        MatchArmBody::Expr(expr) => self.collect_event_handler_lambdas(expr, out),
                        MatchArmBody::Block(blk) => self.collect_block_handler_lambdas(blk, out),
                    }
                }
            }
            Expr::Block(blk) => self.collect_block_handler_lambdas(*blk, out),
            Expr::Missing
            | Expr::Refused { .. }
            | Expr::Path(_)
            | Expr::Lit(_)
            | Expr::Call { .. }
            | Expr::Field { .. }
            | Expr::Index { .. }
            | Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Is { .. }
            | Expr::Try(_)
            | Expr::List(_)
            | Expr::Map(_)
            | Expr::EmptyBraces
            | Expr::Record { .. }
            | Expr::Braces(_)
            | Expr::Str { .. }
            | Expr::Element(_)
            | Expr::Timer { .. }
            | Expr::Raise(_)
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null
            | Expr::SelfValue => {}
        });
    }

    fn collect_block_handler_lambdas(&self, blk: BlockId, out: &mut BTreeSet<InnerBodyId>) {
        if let Some(&last) = self.blocks[blk].stmts.last() {
            self.collect_stmt_handler_lambdas(last, out);
        }
    }

    fn collect_stmt_handler_lambdas(&self, stmt_id: StmtId, out: &mut BTreeSet<InnerBodyId>) {
        laros_base::maybe_grow(|| match self.stmts[stmt_id] {
            Stmt::Expr(expr) | Stmt::Return(Some(expr)) => {
                self.collect_event_handler_lambdas(expr, out);
            }
            Stmt::If {
                then_block,
                ref else_branch,
                ..
            } => {
                self.collect_block_handler_lambdas(then_block, out);
                match else_branch {
                    Some(ElseBranch::Block(blk)) => self.collect_block_handler_lambdas(*blk, out),
                    Some(ElseBranch::ElseIf(else_if)) => {
                        self.collect_stmt_handler_lambdas(*else_if, out);
                    }
                    None => {}
                }
            }
            Stmt::Value { .. }
            | Stmt::Ref { .. }
            | Stmt::Mount { .. }
            | Stmt::Effect { .. }
            | Stmt::Function(_)
            | Stmt::Assign { .. }
            | Stmt::For { .. }
            | Stmt::While { .. }
            | Stmt::Return(None)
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
            | Stmt::Missing => {}
        });
    }
}
