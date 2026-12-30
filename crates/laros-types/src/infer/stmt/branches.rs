//! `if` as a statement: what each branch may take as true, what's true behind them, and the value of the whole.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T010;
use laros_hir::{BlockId, BlockRole, ElseBranch, ExprId, StmtId};

use crate::fits::FitSite;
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
        self.narrow_by(&narrowing.if_true);
        let then_ty = self.check_block(then_block, expected);
        let then_diverges = matches!(then_ty, Ty::Never);
        let assigned_in_then = std::mem::take(&mut self.assigned);

        self.narrow = saved.clone();
        self.narrow_by(&narrowing.if_false);
        let else_ty = match else_branch {
            Some(ElseBranch::Block(b)) => self.check_block(*b, expected),
            Some(ElseBranch::ElseIf(s)) => {
                let role = self.body.blocks[then_block].role;
                self.check_stmt(*s, role, expected)
            }
            None => Ty::Void,
        };
        let else_diverges = matches!(else_ty, Ty::Never);
        let assigned_in_else = std::mem::replace(&mut self.assigned, assigned_before);

        self.narrow = saved;
        // Apply early-exit narrowing FIRST, then invalidate locals mutated in any non-diverging
        // branch so `if (s == null) { return 0 } else { s = null }; s.length` never resurrects `s`.
        if then_diverges && !else_diverges {
            self.narrow_by(&narrowing.if_false);
        } else if else_diverges && !then_diverges {
            self.narrow_by(&narrowing.if_true);
        }
        self.leave_branch(assigned_in_then, then_diverges);
        self.leave_branch(assigned_in_else, else_diverges);

        if then_diverges && else_diverges {
            return Ty::Never;
        }
        let role = self.body.blocks[then_block].role;
        let gives_value = matches!(role, BlockRole::Value | BlockRole::Lambda);
        let Some(else_branch) = else_branch.filter(|_| gives_value) else {
            return Ty::Void;
        };
        let Some(expected) = said_by(expected) else {
            let types = [then_ty, else_ty];
            return match self.join_with_unify(&types, FitSite::Normal) {
                Ok(joined) => {
                    self.note_ways_into(self.body.given_by_last(stmt_id), &joined);
                    joined
                }
                Err(_) if expected.is_some() => self.type_of_several(&types, expected),
                Err((first, second)) => {
                    let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                    self.emit_stmt(stmt_id, T010::BranchJoinMismatch { first, second });
                    Ty::Unknown
                }
            };
        };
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
