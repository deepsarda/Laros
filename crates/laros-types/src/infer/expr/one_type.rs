//! Several values that have one type: the items of a list, the branches of an `if`, both sides of `??`. Those that
//! can't say their own type take it from the others (Language specification → Types → The expected type, rule 3).

use laros_base::Name;
use laros_hir::{BinaryOp, Expr, ExprId, MatchArmBody, Resolution};

use crate::fits::{FitSite, as_list_ty, join_types};
use crate::ty::Ty;

use super::super::InferCtx;
use super::said_by;

impl InferCtx<'_> {
    /// Resolves `InferVar`s, unifies compatible container shapes containing `InferVar`s
    /// (e.g. `if (b) Ok(1) else Err("bad")` -> `Result<number, string>`, `[Ok(1), Err("bad")]`),
    /// and then runs order-independent [`join_types`].
    pub(in crate::infer) fn join_with_unify(
        &mut self,
        tys: &[Ty],
        site: FitSite,
    ) -> Result<Ty, (Ty, Ty)> {
        let anchor_idx = tys.iter().position(|t| {
            let r = self.unifier.resolve_deep(t);
            !matches!(r, Ty::Never | Ty::Unknown)
        });
        if let Some(idx) = anchor_idx {
            for (i, raw) in tys.iter().enumerate() {
                if i == idx {
                    continue;
                }
                let anchor = self.unifier.resolve_deep(&tys[idx]);
                let next = self.unifier.resolve_deep(raw);
                if matches!(next, Ty::Never | Ty::Unknown) {
                    continue;
                }
                if anchor.contains_var() || next.contains_var() {
                    let _ = self.unifier.unify(&anchor, &next);
                }
            }
        }
        let resolved: Vec<Ty> = tys.iter().map(|t| self.unifier.resolve_deep(t)).collect();
        join_types(self.db, &resolved, site)
    }

    /// Whether `expr` can be read by itself, so that nothing has to expect a type of it (Language specification →
    /// Types → The expected type). A `null`, `{}`, a lambda, and a bare case or field can't, and neither can what
    /// holds nothing else, like `[]` and `if (a) Low else High`.
    ///
    /// Each value that holds others asks it of them, so an answer is kept: `if (a) if (b) if (c) 1` would be walked
    /// again at each level.
    pub(in crate::infer) fn is_read_alone(&self, expr: ExprId) -> bool {
        let kept = self.read_alone.borrow().get(expr).copied();
        kept.unwrap_or_else(|| {
            let answer = laros_base::maybe_grow(|| self.can_be_read_alone(expr));
            self.read_alone.borrow_mut().insert(expr, answer);
            answer
        })
    }

    /// The answer of [`Self::is_read_alone`], from the parts of `expr`.
    fn can_be_read_alone(&self, expr: ExprId) -> bool {
        let is_any = |parts: &[ExprId]| parts.iter().any(|&part| self.is_read_alone(part));
        match &self.body.exprs[expr] {
            Expr::Null | Expr::EmptyBraces | Expr::Lambda(_) => false,
            Expr::Call { callee, .. } => {
                // The library's `Set(…)` says what it makes.
                let named = self.res.expr_resolutions.get(*callee);
                matches!(named, Some(Resolution::Std(_))) || self.is_read_alone(*callee)
            }
            Expr::List(items) => is_any(items),
            Expr::Map(entries) => {
                let has_name = entries.iter().any(|(key, _)| key.is_name());
                !has_name && entries.iter().any(|(_, value)| self.is_read_alone(*value))
            }
            Expr::If { .. } | Expr::Match { .. } | Expr::Block(_) => {
                let given = self.given_by(expr);
                given.is_empty() || is_any(&given)
            }
            Expr::Binary {
                op: BinaryOp::Nullish,
                lhs,
                rhs,
            } => is_any(&[*lhs, *rhs]),
            Expr::Path(_) => {
                let named = self.res.expr_resolutions.get(expr);
                let is_waiting = matches!(
                    named,
                    Some(Resolution::CaseWaiting | Resolution::FieldWaiting)
                );
                // The place may ask for a union that has a case of this name.
                let is_type = matches!(named, Some(Resolution::Std(id)) if Name::new(id.name()).is_capitalized());
                !is_waiting && !is_type
            }
            Expr::Missing
            | Expr::Refused { .. }
            | Expr::Lit(_)
            | Expr::Field { .. }
            | Expr::Index { .. }
            | Expr::ChainEnd(_)
            | Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Is { .. }
            | Expr::Try(_)
            | Expr::Record { .. }
            | Expr::Str { .. }
            | Expr::Element(_)
            | Expr::Timer { .. }
            | Expr::Raise(_)
            | Expr::NotFound
            | Expr::Nothing
            | Expr::SelfValue => true,
        }
    }

    /// The values that `value` gives one of: those of the branches of an `if` or a `match`, and a block's last line. A
    /// branch that ends in something else, like `return`, gives none.
    pub(in crate::infer::expr) fn given_by(&self, value: ExprId) -> Vec<ExprId> {
        let of = |branch: ExprId| {
            if let Expr::Block(block) = self.body.exprs[branch] {
                self.last_stmt_expr(block)
            } else {
                Some(branch)
            }
        };
        if let Expr::If {
            then_expr,
            else_expr,
            ..
        } = self.body.exprs[value]
        {
            [then_expr, else_expr].into_iter().filter_map(of).collect()
        } else if let Expr::Match { arms, .. } = &self.body.exprs[value] {
            let given = arms.iter().filter_map(|arm| match arm.body {
                MatchArmBody::Expr(value) => of(value),
                MatchArmBody::Block(block) => self.last_stmt_expr(block),
            });
            given.collect()
        } else if let Expr::Block(block) = self.body.exprs[value] {
            self.last_stmt_expr(block).into_iter().collect()
        } else {
            Vec::new()
        }
    }

    /// The type that `expr`, which can't say its own, takes from the values beside it, which are `joined`. It's for a
    /// place whose type isn't known: `expr` needn't be one of them there, so where it can't be, it's unknown.
    fn type_beside(&self, expr: ExprId, joined: &Ty) -> Ty {
        let written = &self.body.exprs[expr];
        if matches!(written, Expr::Null) {
            return Ty::nullable(joined.clone());
        }
        let can_be_one = if matches!(written, Expr::List(_)) {
            as_list_ty(joined).is_some()
        } else if matches!(written, Expr::Lambda(_)) {
            matches!(joined, Ty::Fn(_))
        } else if matches!(written, Expr::EmptyBraces) {
            self.takes_braces(joined)
        } else {
            self.is_declared_union(joined)
        };
        if can_be_one {
            joined.clone()
        } else {
            Ty::Unknown
        }
    }

    /// Reads several values that have one type: the `expected` one, or the one of their own types that each of them
    /// fits (the same section, rule 3). `value` gives the expression of one, or the last one of a block that has one.
    /// Those that can't say their own type are read last, by the others' type.
    pub(in crate::infer) fn type_as_one(
        &mut self,
        count: usize,
        expected: Option<&Ty>,
        value: impl Fn(usize) -> Option<ExprId>,
        mut read: impl FnMut(&mut Self, usize, Option<&Ty>) -> Ty,
    ) -> Result<Ty, (Ty, Ty)> {
        // An address may have other types than the `Link` that's expected of it, so it says its own.
        let says_its_own = self.scope.address.is_some();
        if let Some(expected) = said_by(expected).filter(|_| !says_its_own) {
            for at in 0..count {
                read(self, at, Some(expected));
            }
            return Ok(expected.clone());
        }
        // One that has nothing beside it has nothing to wait for.
        let is_last =
            |at: &usize| count > 1 && value(*at).is_some_and(|value| !self.is_read_alone(value));
        let (last, first): (Vec<usize>, Vec<usize>) = (0..count).partition(is_last);
        let mut types: Vec<Ty> = first.iter().map(|&at| read(self, at, expected)).collect();
        let joined = self.join_with_unify(&types, FitSite::Normal);
        if let Some(expected) = expected {
            // Nobody says that they have one type, so it's no error if they don't.
            let joined = joined.unwrap_or(Ty::Unknown);
            for at in last {
                let beside = match value(at) {
                    Some(value) if joined != Ty::Never => self.type_beside(value, &joined),
                    _ => Ty::Unknown,
                };
                let beside = said_by(Some(&beside)).unwrap_or(expected);
                types.push(read(self, at, Some(beside)));
            }
            let joined = self.join_with_unify(&types, FitSite::Normal);
            // One that's no address has its error already.
            let is_right = |ty: &Ty| !says_its_own || self.is_address(ty, expected);
            return Ok(joined.ok().filter(is_right).unwrap_or(Ty::Unknown));
        }
        if last.is_empty() {
            return joined;
        }
        let expected = match &joined {
            Ok(Ty::Never) => None,
            Ok(joined) => Some(joined),
            Err(_) => Some(&Ty::Unknown),
        };
        types.extend(last.iter().map(|&at| read(self, at, expected)));
        joined?;
        self.join_with_unify(&types, FitSite::Normal)
    }
}
