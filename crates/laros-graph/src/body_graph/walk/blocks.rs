//! Blocks and their statements: what's declared, what runs under a condition, and what a block gives.

use laros_hir::{
    BlockId, BlockRole, ElseBranch, ExprId, LocalId, MatchArm, MatchArmBody, Stmt, StmtId,
};

use super::super::model::{NodeKind, Origin, ValueNode};
use super::reads::{Read, waited};
use super::{Cause, Walk};

impl Walk<'_> {
    /// Walks the block of the body itself. Its last line is what the body gives, if it `gives` a value.
    pub(super) fn body(&mut self, block: BlockId, gives: bool) {
        let last = self.of.body.blocks[block].stmts.last();
        let mut reads = Vec::new();
        self.block(block, &mut reads);
        if let Some(&last) = last.filter(|_| gives && !reads.is_empty()) {
            let cause = self.enter(Origin::Stmt(last));
            self.give(&reads, cause);
        }
    }

    /// Walks a block. What its last line gives goes to `reads`, where the block gives a value.
    pub(super) fn block(&mut self, block: BlockId, reads: &mut Vec<Read>) {
        let block = &self.of.body.blocks[block];
        let gives = matches!(block.role, BlockRole::Value | BlockRole::Lambda);
        let last = block.stmts.last().filter(|_| gives);
        for stmt in &block.stmts {
            let mut unused = Vec::new();
            let reads = if last == Some(stmt) {
                &mut *reads
            } else {
                &mut unused
            };
            laros_base::maybe_grow(|| self.stmt(*stmt, block.role, reads));
        }
    }

    pub(super) fn stmt(&mut self, stmt: StmtId, role: BlockRole, reads: &mut Vec<Read>) {
        let of = self.of;
        let is_markup = role == BlockRole::Markup;
        match &of.body.stmts[stmt] {
            &Stmt::Value {
                kind, local, init, ..
            } => self.value(kind, local, init),
            &Stmt::Expr(value) if is_markup => self.shown(value),
            &Stmt::Expr(value) => self.read(value, reads),
            &Stmt::Assert(value) => {
                self.reads(value);
            }
            &Stmt::Markup(element) => self.element(element),
            Stmt::If {
                cond,
                then_block,
                else_branch,
            } => {
                let cause = self.enter(Origin::Stmt(stmt));
                if is_markup {
                    self.shown_if(*cond, *then_block, else_branch.as_ref(), cause);
                    return;
                }
                let tested = self.tested(*cond, reads);
                self.decided(tested, |this| {
                    this.block(*then_block, reads);
                    this.other(else_branch.as_ref(), role, reads);
                });
            }
            &Stmt::For {
                local, items, body, ..
            } if is_markup => {
                let cause = self.enter(Origin::Stmt(stmt));
                self.shown_for(local, items, body, cause);
            }
            &Stmt::For {
                local, items, body, ..
            } => {
                let list = self.items(local, items);
                let by = self.nodes_of(&list);
                self.decided(by, |this| this.block(body, &mut Vec::new()));
            }
            &Stmt::While { cond, body } => {
                let tested = self.tested(cond, &mut Vec::new());
                self.decided(tested, |this| this.block(body, &mut Vec::new()));
            }
            &Stmt::Return(value) => {
                let cause = self.enter(Origin::Stmt(stmt));
                if let Some(value) = value {
                    let given = self.reads(value);
                    self.give(&given, cause);
                }
            }
            &Stmt::Function(function) => self.nested_function(function),
            // The rows of the walk table that aren't built yet.
            Stmt::Ref { .. }
            | Stmt::Mount { .. }
            | Stmt::Effect { .. }
            | Stmt::Assign { .. }
            | Stmt::AfterResponse(_)
            | Stmt::Head(_)
            | Stmt::Mock { .. }
            | Stmt::Provide(_)
            | Stmt::Setting { .. }
            | Stmt::EnvDefault { .. }
            | Stmt::Catch { .. } => {}
            Stmt::Break | Stmt::Continue | Stmt::Style(_) | Stmt::Refused(_) | Stmt::Missing => {}
        }
    }

    /// Walks the `else` of an `if`.
    pub(super) fn other(
        &mut self,
        other: Option<&ElseBranch>,
        role: BlockRole,
        reads: &mut Vec<Read>,
    ) {
        match other {
            Some(&ElseBranch::Block(block)) => self.block(block, reads),
            Some(&ElseBranch::ElseIf(stmt)) => {
                laros_base::maybe_grow(|| self.stmt(stmt, role, reads));
            }
            None => {}
        }
    }

    /// Walks a condition, and gives the nodes that decide it. A value that's chosen by it is made from it too.
    pub(super) fn tested(&mut self, cond: ExprId, chosen: &mut Vec<Read>) -> Vec<u32> {
        let mut tested = Vec::new();
        self.made_from([cond], &mut tested);
        for read in &mut tested {
            read.is_condition = true;
        }
        let by = self.nodes_of(&tested);
        chosen.append(&mut tested);
        by
    }

    /// Walks the list of a `for`, and lets its name stand for each value in it, which no field names.
    pub(super) fn items(&mut self, local: LocalId, items: ExprId) -> Vec<Read> {
        let mut list = Vec::new();
        self.made_from([items], &mut list);
        self.locals.insert(local, waited(&list));
        list
    }

    /// Walks a `match` in code, whose arms give the values of `reads`.
    pub(super) fn arms(&mut self, value: ExprId, arms: &[MatchArm], reads: &mut Vec<Read>) {
        let matched = self.reads(value);
        let by = self.nodes_of(&matched);
        for arm in arms {
            self.bind(arm.pat, &matched);
            self.decided(by.iter().copied(), |this| match arm.body {
                MatchArmBody::Expr(value) => this.read(value, reads),
                MatchArmBody::Block(block) => this.block(block, reads),
            });
        }
        reads.extend(matched.iter().map(|read| Read {
            is_condition: true,
            ..read.closed()
        }));
    }

    /// Links what the body gives with its values.
    fn give(&mut self, reads: &[Read], cause: Cause) {
        let result = self.bodies[self.here].graph.result.unwrap_or_else(|| {
            // Whatever decides about one `return`, the body has a result.
            let outer = std::mem::take(&mut self.deciding);
            let result = self.node(NodeKind::Value(ValueNode::Result), cause, None);
            self.deciding = outer;
            result
        });
        self.bodies[self.here].graph.result = Some(result);
        self.uses(reads, result);
    }
}
