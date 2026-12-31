//! `for` and `while` (Language specification → Statements).

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T020;
use laros_hir::{BlockId, BlockRole, Expr, ExprId, Literal, LocalId, TypeRefId};

use crate::fits::{FitSite, apply_pii, fits, peel_pii, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;

impl InferCtx<'_> {
    /// The type of what a `for` over a `ty` takes one by one: the items of a list or a set, the chunks of a stream, and
    /// what a package's object gives.
    fn element_of(&self, ty: &Ty) -> Option<Ty> {
        let Ty::Adt(adt) = ty else {
            return None;
        };
        let holds_many = ["List", "Set", "Stream"];
        if holds_many.iter().any(|name| adt.def.is_std_named(name)) {
            return adt.args.first().cloned();
        }
        self.items_of_package(ty)
    }

    pub(super) fn check_for_stmt(
        &mut self,
        local: LocalId,
        ty_ref: TypeRefId,
        items: ExprId,
        key: Option<ExprId>,
        body: BlockId,
    ) -> Ty {
        let declared_elem = self.lower_type_ref(ty_ref);
        // A list written in the header is read by the type of the variable. Anything else has a type of its own.
        let list = (matches!(self.body.exprs[items], Expr::List(_)) && !declared_elem.is_unknown())
            .then(|| std_adt_named("List", [declared_elem.clone()]));
        let items_ty = self.type_expr(items, list.as_ref());
        // The list is read once, in front of the first round.
        self.enter_loop(None, body);
        let items_r = self.unifier.resolve_deep(&items_ty);
        // An item has the label of its list.
        let (many, is_labeled) = peel_pii(&items_r);

        let actual_elem = if items_r.contains_unknown() {
            Ty::Unknown
        } else if let Some(elem) = self.element_of(many) {
            apply_pii(elem, is_labeled)
        } else if matches!(many, Ty::Adt(adt) if adt.def.is_std_named("Map")) {
            self.emit_expr(items, T020::ForOnMap {});
            Ty::Unknown
        } else {
            let found = Arg::Ty(self.print_ty(&items_r));
            let otherwise = T020::NotIterable { found };
            let does = |this: &Self, value: &Ty| this.element_of(peel_pii(value).0).is_some();
            self.emit_unless_inside(items, &items_r, does, otherwise);
            Ty::Unknown
        };

        let is_known = !declared_elem.contains_unknown() && !actual_elem.contains_unknown();
        if is_known && !fits(self.db, &actual_elem, &declared_elem, FitSite::Normal).is_ok() {
            self.check_items(items, &items_r, &actual_elem, &declared_elem);
        }
        self.note_way_of_held(items, &actual_elem, &declared_elem);

        let elem_ty = if declared_elem.is_unknown() {
            actual_elem
        } else {
            declared_elem
        };
        self.bind(local, elem_ty);
        self.note_owner_of(local, items);

        // Save narrowings AFTER pre-loop invalidation and restore after the loop body so
        // early-return narrowings inside one loop iteration never leak past the loop. The `key` is read for each item too.
        let saved = self.narrow.clone();
        if let Some(key) = key {
            self.check_key(key);
        }
        let _ = self.check_round(body);
        self.narrow = saved;
        Ty::Void
    }

    /// Checks the `body` of a loop. Gives whether a `break` leaves the loop. None can leave one that shows markup.
    fn check_round(&mut self, body: BlockId) -> bool {
        let can_be_left = self.body.blocks[body].role != BlockRole::Markup;
        let in_loop = can_be_left.then_some(false);
        let around = std::mem::replace(&mut self.scope.in_loop, in_loop);
        let _ = self.check_block(body, None);
        std::mem::replace(&mut self.scope.in_loop, around) == Some(true)
    }

    pub(super) fn check_while_stmt(&mut self, cond: ExprId, body: BlockId) -> Ty {
        self.enter_loop(Some(cond), body);

        self.type_condition(cond);
        let narrowing = self
            .types
            .narrowings
            .get(&cond)
            .cloned()
            .unwrap_or_default();
        let saved = self.narrow.clone();
        self.narrow_by(&narrowing.if_true);
        let is_left = self.check_round(body);
        self.narrow = saved;
        // Only a `return` or the like gets out of a `while (true)` without a `break`, so nothing runs after it.
        let is_endless = self.body.exprs[cond] == Expr::Lit(Literal::Bool(true)) && !is_left;
        if is_endless { Ty::Never } else { Ty::Void }
    }
}
