//! `if` as a statement: what each branch may take as true, what's true behind them, and the value of the whole.

use std::collections::BTreeSet;

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T010;
use laros_hir::{BlockId, BlockRole, ElseBranch, ExprId, StmtId};

use crate::ty::Ty;

use super::super::InferCtx;
use super::super::expr::said_by;

impl InferCtx<'_> {
    pub(super) fn check_if_stmt(
        &mut self,
        stmt_id: StmtId,
        cond: ExprId,
        then_block: BlockId,
        else_branch: Option<&ElseBranch>,
        expected: Option<&Ty>,
    ) -> Ty {
        self.type_condition(cond);
        let narrowing = self
            .types
            .narrowings
            .get(&cond)
            .cloned()
            .unwrap_or_default();

        let saved = self.narrow.clone();
        let assigned_before = std::mem::take(&mut self.assigned);
        let holds = [narrowing.if_true, narrowing.if_false];
        let role = self.body.blocks[then_block].role;
        let mut types = [Ty::Void, Ty::Void];
        let mut assigned = [BTreeSet::new(), BTreeSet::new()];
        let mut read = |this: &mut Self, at: usize, expected: Option<&Ty>| {
            this.narrow = saved.clone();
            this.narrow_by(&holds[at]);
            types[at] = match else_branch {
                _ if at == 0 => this.check_block(then_block, expected),
                Some(ElseBranch::Block(block)) => this.check_block(*block, expected),
                Some(ElseBranch::ElseIf(next)) => this.check_stmt(*next, role, expected),
                None => Ty::Void,
            };
            assigned[at] = std::mem::take(&mut this.assigned);
            types[at].clone()
        };
        let gives_value = matches!(role, BlockRole::Value | BlockRole::Lambda);
        let given = else_branch.filter(|_| gives_value).map(|other| {
            let other = match other {
                ElseBranch::Block(block) => self.body.given_by_block(*block),
                ElseBranch::ElseIf(next) => self.body.given_by_last(*next),
            };
            [self.body.given_by_block(then_block), other]
        });
        let joined = if let Some(given) = &given {
            self.type_as_one(given.len(), expected, |at| &given[at], read)
        } else {
            read(self, 0, expected);
            read(self, 1, expected);
            Ok(Ty::Void)
        };
        self.assigned = assigned_before;

        self.narrow = saved;
        // Apply early-exit narrowing FIRST, then invalidate locals mutated in any non-diverging
        // branch so `if (s == null) { return 0 } else { s = null }; s.length` never resurrects `s`.
        let [then_diverges, else_diverges] = types.each_ref().map(|ty| *ty == Ty::Never);
        let [if_true, if_false] = &holds;
        if then_diverges && !else_diverges {
            self.narrow_by(if_false);
        } else if else_diverges && !then_diverges {
            self.narrow_by(if_true);
        }
        for (assigned, diverges) in assigned.into_iter().zip([then_diverges, else_diverges]) {
            self.leave_branch(assigned, diverges);
        }

        if then_diverges && else_diverges {
            return Ty::Never;
        }
        let Some(else_branch) = else_branch.filter(|_| gives_value) else {
            return Ty::Void;
        };
        let Some(expected) = said_by(expected) else {
            return joined.unwrap_or_else(|(first, second)| {
                let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                self.emit_stmt(stmt_id, T010::BranchJoinMismatch { first, second });
                Ty::Unknown
            });
        };
        let [then_ty, else_ty] = types;
        let has_first = self.check_end(then_block, &then_ty, expected);
        let has_second = match else_branch {
            ElseBranch::Block(block) => self.check_end(*block, &else_ty, expected),
            // It has looked at its own branches.
            ElseBranch::ElseIf(_) => else_ty != Ty::Void,
        };
        if has_first && has_second {
            expected.clone()
        } else {
            Ty::Void
        }
    }
}
