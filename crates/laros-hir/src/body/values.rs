//! Which of the values written in a body an expression gives (Language specification → Statements → Blocks and
//! their values).

use super::model::{BinaryOp, BlockId, Body, ElseBranch, Expr, ExprId, MatchArmBody, Stmt, StmtId};

impl Body {
    /// Each value that `value` may turn out to be, in written order: itself, or those that a choice or a block gives,
    /// however deep. A branch that ends in something else, like `return`, gives none.
    #[must_use]
    pub fn values_of(&self, value: ExprId) -> Vec<ExprId> {
        self.ends_of(vec![value], |it| self.given_by(it))
    }

    /// Those of [`Self::values_of`] whose `null` is the whole's too: all but the ones left of a `??`.
    #[must_use]
    pub fn values_or_null(&self, value: ExprId) -> Vec<ExprId> {
        self.ends_of(vec![value], |it| {
            if let Expr::Binary {
                op: BinaryOp::Nullish,
                rhs,
                ..
            } = self.exprs[it]
            {
                Some(vec![rhs])
            } else {
                self.given_by(it)
            }
        })
    }

    /// Each value that `block` may give, as [`Self::values_of`] says it.
    #[must_use]
    pub fn values_of_block(&self, block: BlockId) -> Vec<ExprId> {
        self.ends_of(self.given_by_block(block), |it| self.given_by(it))
    }

    /// `value`, and what's in front of it in its chain of calls, members and items: `db.notes.all()[0]` goes down to `db`.
    pub fn chain_of(&self, value: ExprId) -> impl Iterator<Item = ExprId> {
        std::iter::successors(Some(value), |&at| {
            if let Expr::Call { callee: inner, .. }
            | Expr::ChainEnd(inner)
            | Expr::Field { base: inner, .. }
            | Expr::Index { base: inner, .. } = self.exprs[at]
            {
                Some(inner)
            } else {
                None
            }
        })
    }

    fn ends_of(
        &self,
        mut left: Vec<ExprId>,
        given_by: impl Fn(ExprId) -> Option<Vec<ExprId>>,
    ) -> Vec<ExprId> {
        let mut values = Vec::new();
        left.reverse();
        while let Some(value) = left.pop() {
            match given_by(value) {
                Some(given) => left.extend(given.into_iter().rev()),
                None => values.push(value),
            }
        }
        values
    }

    /// The values that `value` gives one of, if it's a choice or a block: the sides of a `??`, the branches of an `if`
    /// or a `match`, and what a block ends in. A branch in braces gives what its block does. Each may be a choice again.
    #[must_use]
    pub fn given_by(&self, value: ExprId) -> Option<Vec<ExprId>> {
        let of = |branch: ExprId| {
            if let Expr::Block(block) = self.exprs[branch] {
                self.given_by_block(block)
            } else {
                vec![branch]
            }
        };
        let written = &self.exprs[value];
        if let Expr::If {
            then_expr: first,
            else_expr: second,
            ..
        }
        | Expr::Binary {
            op: BinaryOp::Nullish,
            lhs: first,
            rhs: second,
        } = written
        {
            Some([of(*first), of(*second)].concat())
        } else if let Expr::Match { arms, .. } = written {
            let given = arms.iter().flat_map(|arm| match arm.body {
                MatchArmBody::Expr(value) => of(value),
                MatchArmBody::Block(block) => self.given_by_block(block),
            });
            Some(given.collect())
        } else if let Expr::Block(block) = written {
            Some(self.given_by_block(*block))
        } else {
            None
        }
    }

    /// The value on the last line of `block`, or those of each branch where that's an `if` with an `else`.
    #[must_use]
    pub fn given_by_block(&self, block: BlockId) -> Vec<ExprId> {
        let last = self.blocks[block].stmts.last();
        last.map_or_else(Vec::new, |&last| self.given_by_last(last))
    }

    /// The values that `last` gives, the last statement of a block, as [`Self::given_by_block`] says it.
    #[must_use]
    pub fn given_by_last(&self, last: StmtId) -> Vec<ExprId> {
        let last_of = |block: BlockId| self.blocks[block].stmts.last().copied();
        let mut given = Vec::new();
        let mut left = vec![last];
        while let Some(last) = left.pop() {
            if let Stmt::Expr(value) = self.stmts[last] {
                given.push(value);
            } else if let Stmt::If {
                then_block,
                else_branch: Some(other),
                ..
            } = &self.stmts[last]
            {
                left.extend(match other {
                    ElseBranch::Block(block) => last_of(*block),
                    ElseBranch::ElseIf(next) => Some(*next),
                });
                left.extend(last_of(*then_block));
            }
        }
        given
    }
}
