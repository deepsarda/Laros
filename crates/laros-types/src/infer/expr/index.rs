//! `list[i]` and `map[key]`: what's read there, and what an assignment changes there (Language specification →
//! Expressions → Member access and indexing, rule 3; Statements → Assignment, rule 6).

use std::collections::BTreeMap;

use laros_diagnostics::messages::T024;
use laros_diagnostics::{Arg, Message};
use laros_hir::{BinaryOp, Expr, ExprId};

use crate::fits::{apply_pii, as_list_ty, is_std_named, is_tuple, peel_pii, without_label};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::super::assign::StepUse;

impl InferCtx<'_> {
    pub(super) fn type_index(&mut self, expr_id: ExprId, base: ExprId, index: ExprId) -> Ty {
        let base_ty = self.type_expr(base, None);
        let base_r = self.unifier.resolve_deep(&base_ty);
        let base_r = self.go_on_with_chain(expr_id, base, base_r, Self::can_index);
        // A list or a map that isn't there has nothing at the index either. An assignment needs one to change.
        let step_use = self.target_steps.get(&expr_id).copied();
        let (base_r, null_skips_it) = self.start_of_step(base, base_r, step_use.is_none());
        // An item has the label of its list.
        let (items, is_labeled) = peel_pii(&base_r);
        if let Ty::Adt(adt) = items
            && is_std_named(items, "Map")
            && let [key, value] = &adt.args[..]
        {
            return self.read_in_step(null_skips_it, |this| {
                this.type_entry(expr_id, index, [key, value], is_labeled)
            });
        }
        let idx_ty = self.read_in_step(null_skips_it, |this| {
            this.type_expr(index, Some(&Ty::Prim(Prim::Number)))
        });
        let idx_r = self.unifier.resolve_deep(&idx_ty);

        if base_r.contains_unknown() {
            return Ty::Unknown;
        }
        let elem = as_list_ty(items).cloned();
        if let Some(elem) = elem.or_else(|| self.items_of_package(items)) {
            if elem.is_unknown() {
                return Ty::Unknown;
            }
            // What's read at a labeled index has the label too. A list without one can't be changed there.
            let (number, by_a_labeled) = peel_pii(&idx_r);
            let is_refused = by_a_labeled && !is_labeled && step_use.is_some();
            let elem = apply_pii(elem, is_labeled || by_a_labeled);
            if !idx_r.contains_unknown() && (is_refused || *number != Ty::Prim(Prim::Number)) {
                self.emit_expr(
                    index,
                    T024::IndexNotNumber {
                        found: Arg::Ty(self.print_ty(&idx_r)),
                    },
                );
            }
            return if step_use.is_some() {
                elem
            } else {
                Ty::nullable(elem)
            };
        }
        // One byte, which can be read and not set.
        if is_std_named(items, "Bytes") && step_use.is_none() {
            return Ty::nullable(apply_pii(Ty::Prim(Prim::Number), is_labeled));
        }
        let found = Arg::Ty(self.print_ty(&base_r));
        let (value, _) = without_label(&base_r);
        let message: Message = if value != *value.behind_null() && self.can_index(&value) {
            T024::MaybeNull { found }.into()
        } else if (self.fields_of_object(value.behind_null())).is_some_and(|it| is_tuple(&it)) {
            T024::ItemOfTuple { found }.into()
        } else {
            T024::NotIndexable { found }.into()
        };
        self.emit_expr(expr_id, message);
        Ty::Unknown
    }

    /// Whether a `[ ]` can stand behind a value of the type `ty`, or could if it weren't `null`.
    fn can_index(&self, ty: &Ty) -> bool {
        let value = ty.behind_null();
        is_std_named(value, "Map")
            || as_list_ty(value).is_some()
            || self.items_of_package(value).is_some()
    }

    /// The type of `entry`, which the `index` reads or sets in a map from `key` to `value`.
    fn type_entry(
        &mut self,
        entry: ExprId,
        index: ExprId,
        [key, value]: [&Ty; 2],
        is_labeled: bool,
    ) -> Ty {
        let step_use = self.target_steps.get(&entry).copied();
        let mut key = apply_pii(key.clone(), is_labeled);
        let mut read = BTreeMap::new();
        // What's read by a labeled key has the label too. A map without one can't be changed there.
        let by_a_labeled =
            step_use.is_none() && !is_labeled && self.let_labeled(&mut key, index, &mut read);
        self.check_value(index, &key, &read);
        let entry_ty = apply_pii(value.clone(), is_labeled || by_a_labeled);
        let shown = self.quote(entry);
        match step_use {
            None => return Ty::nullable(entry_ty),
            Some(StepUse::Set | StepUse::SetAndShown) => return entry_ty,
            Some(StepUse::Changed) => {
                let (held, _) = peel_pii(value.behind_null());
                let message: Message = if as_list_ty(held).is_some() {
                    T024::PartOfAList { entry: shown }.into()
                } else if is_std_named(held, "Map") {
                    T024::PartOfAMap { entry: shown }.into()
                } else {
                    T024::PartOfARecord { entry: shown }.into()
                };
                self.emit_expr(entry, message);
            }
            Some(StepUse::Combined(operator, with)) => {
                let is_sum = matches!(operator, BinaryOp::Add | BinaryOp::Sub);
                let is_count = is_sum && *peel_pii(value.behind_null()).0 == Ty::Prim(Prim::Number);
                // Anything else would need parentheses behind some operators.
                let is_one_value = matches!(
                    self.body.exprs[with],
                    Expr::Path(_)
                        | Expr::Lit(_)
                        | Expr::Field { .. }
                        | Expr::Index { .. }
                        | Expr::Call { .. }
                );
                let left_open = || Arg::Text("…".into());
                let message = T024::NothingToStartWith {
                    entry: shown,
                    sign: operator.text(),
                    start: if is_count {
                        Arg::Text("0".into())
                    } else {
                        left_open()
                    },
                    value: if is_one_value {
                        self.quote(with)
                    } else {
                        left_open()
                    },
                };
                self.emit_expr(entry, message);
            }
        }
        Ty::Unknown
    }
}
