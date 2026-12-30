//! `if` as a statement: what each branch may take as true, what's true behind them, and the value of the whole.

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

        let before = self.narrow.clone();
        let holds = [narrowing.if_true, narrowing.if_false];
        let role = self.body.blocks[then_block].role;
        let mut types = [Ty::Void, Ty::Void];
        let mut ends = [None, None];
        let mut read = |this: &mut Self, at: usize, expected: Option<&Ty>| {
            let read = |this: &mut Self| match else_branch {
                _ if at == 0 => this.check_block(then_block, expected),
                Some(ElseBranch::Block(block)) => this.check_block(*block, expected),
                Some(ElseBranch::ElseIf(next)) => this.check_stmt(*next, role, expected),
                // The test is false there, and nothing else happens.
                None => Ty::Void,
            };
            (types[at], ends[at]) = this.read_branch(&before, &holds[at], read);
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
        if self.go_on_behind(before, ends) {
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
