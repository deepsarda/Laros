//! Body-local unification over [`InferVar`] with occurs check and complete finalization.
//!
//! Invariant: after [`Unifier::finalize_ty`], zero [`Ty::Var`] ever remains in `InferenceResult`.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::fits::with_labeled_parts;
use crate::ty::{InferVar, Ty};

/// The variables in `ty`.
pub(super) fn vars_of(ty: &Ty) -> BTreeSet<InferVar> {
    let vars = RefCell::new(BTreeSet::new());
    ty.any_node(&|node| {
        if let Ty::Var(var) = node {
            vars.borrow_mut().insert(*var);
        }
        false
    });
    vars.into_inner()
}

/// Body-local inference variable table.
#[derive(Debug, Default)]
pub(super) struct Unifier {
    next_id: u32,
    bindings: BTreeMap<InferVar, Ty>,
}

impl Unifier {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Allocates a fresh unbound [`InferVar`].
    pub(super) fn fresh(&mut self) -> InferVar {
        let var = InferVar(self.next_id);
        self.next_id += 1;
        var
    }

    /// Resolves any top-level chain of bound [`InferVar`]s.
    pub(super) fn resolve_shallow(&self, ty: &Ty) -> Ty {
        let mut cur = ty;
        let mut steps = 0usize;
        while let Ty::Var(v) = cur
            && let Some(next) = self.bindings.get(v)
            && steps < 256
        {
            cur = next;
            steps += 1;
        }
        cur.clone()
    }

    /// Deeply resolves every bound [`InferVar`] inside `ty`, leaving still-unbound vars intact.
    pub(super) fn resolve_deep(&self, ty: &Ty) -> Ty {
        if !ty.contains_var() {
            return ty.clone();
        }
        self.resolve_deep_inner(ty, 0)
    }

    fn resolve_deep_inner(&self, ty: &Ty, depth: usize) -> Ty {
        if depth > 256 {
            return Ty::Unknown;
        }
        ty.subst_vars(&|var| {
            self.bindings
                .get(&var)
                .map(|bound| self.resolve_deep_inner(bound, depth + 1))
        })
    }

    /// Finalizes `ty` for storage inside `InferenceResult`, resolving every bound variable and
    /// replacing any remaining unbound [`InferVar`] with [`Ty::Unknown`].
    pub(super) fn finalize_ty(&self, ty: &Ty) -> Ty {
        if !ty.contains_var() {
            return ty.clone();
        }
        self.finalize_inner(ty, 0)
    }

    fn finalize_inner(&self, ty: &Ty, depth: usize) -> Ty {
        if depth > 256 {
            return Ty::Unknown;
        }
        ty.subst_vars(&|var| {
            Some(
                self.bindings
                    .get(&var)
                    .map_or(Ty::Unknown, |bound| self.finalize_inner(bound, depth + 1)),
            )
        })
    }

    /// Returns `true` if `var` occurs inside `ty` (after following existing bindings).
    fn occurs_in(&self, var: InferVar, ty: &Ty, depth: usize) -> bool {
        if depth > 256 {
            return true;
        }
        let resolved = self.resolve_shallow(ty);
        resolved.any_node(&|node| {
            if let Ty::Var(other) = node {
                *other == var
                    || self
                        .bindings
                        .get(other)
                        .is_some_and(|bound| self.occurs_in(var, bound, depth + 1))
            } else {
                false
            }
        })
    }

    /// Binds `var` to `ty`, rejecting cyclic bindings via the occurs check.
    pub(super) fn bind(&mut self, var: InferVar, ty: Ty) -> bool {
        let resolved = self.resolve_shallow(&ty);
        if matches!(resolved, Ty::Var(other) if other == var) {
            return true;
        }
        if self.occurs_in(var, &resolved, 0) {
            return false;
        }
        self.bindings.insert(var, resolved);
        true
    }

    /// Leaves unknown what `ty` leaves open, where nothing will say it any more.
    pub(super) fn give_up_on(&mut self, ty: &Ty) {
        for var in vars_of(&self.resolve_deep(ty)) {
            self.bind(var, Ty::Unknown);
        }
    }

    /// Strictly structural unification of `actual` and `expected` with [`InferVar`] binding.
    ///
    /// Does NOT fall back to `fits`: all subtyping, `FitSite` restrictions, and rule-9 union
    /// conversions are enforced strictly by `fits` after solving `InferVar`s.
    pub(super) fn unify(&mut self, actual: &Ty, expected: &Ty) -> bool {
        laros_base::maybe_grow(|| {
            let a = self.resolve_shallow(actual);
            let b = self.resolve_shallow(expected);

            if a.is_unknown() || b.is_unknown() {
                self.give_up_on(&a);
                self.give_up_on(&b);
                return true;
            }
            if a == b {
                return true;
            }

            match (&a, &b) {
                (Ty::Var(v), _) => self.bind(*v, b),
                (_, Ty::Var(v)) => self.bind(*v, a),
                (Ty::Nullable(inner_a), Ty::Nullable(inner_b)) => self.unify(inner_a, inner_b),
                (Ty::Pii(inner_a), Ty::Pii(inner_b)) => self.unify(inner_a, inner_b),
                (Ty::Owned(inner_a), Ty::Owned(inner_b)) => self.unify(inner_a, inner_b),
                (Ty::Adt(adt_a), Ty::Adt(adt_b))
                    if adt_a.def == adt_b.def && adt_a.args.len() == adt_b.args.len() =>
                {
                    adt_a
                        .args
                        .iter()
                        .zip(adt_b.args.iter())
                        .all(|(x, y)| self.unify(x, y))
                }
                (Ty::Fn(fn_a), Ty::Fn(fn_b)) if fn_a.params.len() == fn_b.params.len() => {
                    let params_ok = fn_a
                        .params
                        .iter()
                        .zip(fn_b.params.iter())
                        .all(|(x, y)| self.unify(x, y));
                    params_ok && self.unify(&fn_a.ret, &fn_b.ret)
                }
                (
                    Ty::Prim(_)
                    | Ty::Void
                    | Ty::Never
                    | Ty::Unknown
                    | Ty::JsValue
                    | Ty::SelfTy
                    | Ty::Param(_)
                    | Ty::CatchErr(_)
                    | Ty::Nullable(_)
                    | Ty::Adt(_)
                    | Ty::Fn(_)
                    | Ty::Pii(_)
                    | Ty::Owned(_),
                    _,
                ) => false,
            }
        })
    }

    /// Best-effort constraint solving: binds `InferVar`s inside `actual`/`expected` wherever the
    /// two shapes match (including peeling `Nullable` on the expected side or `Pii`/`Owned`
    /// wrappers) without ever accepting a non-matching concrete mismatch.
    pub(super) fn solve_vars(&mut self, actual: &Ty, expected: &Ty) {
        laros_base::maybe_grow(|| {
            let a = self.resolve_shallow(actual);
            let b = self.resolve_shallow(expected);
            if a.is_unknown() || b.is_unknown() {
                self.give_up_on(&a);
                self.give_up_on(&b);
                return;
            }
            if a == b {
                return;
            }
            match (&a, &b) {
                (Ty::Var(v), _) => {
                    let _ = self.bind(*v, b);
                }
                (_, Ty::Var(v)) => {
                    let _ = self.bind(*v, a);
                }
                (Ty::Nullable(inner_a), Ty::Nullable(inner_b)) => {
                    self.solve_vars(inner_a, inner_b);
                }
                (_, Ty::Nullable(inner_b)) => self.solve_vars(&a, inner_b),
                (Ty::Pii(inner_a), Ty::Pii(inner_b)) => self.solve_vars(inner_a, inner_b),
                // The label may stand on the parts instead: a `List<Pii<string>>` fits a `Pii<List<string>>`.
                (_, Ty::Pii(inner_b)) => self.solve_vars(&a, &with_labeled_parts(inner_b)),
                (Ty::Owned(inner_a), Ty::Owned(inner_b)) => self.solve_vars(inner_a, inner_b),
                (Ty::Owned(inner_a), _) => self.solve_vars(inner_a, &b),
                (Ty::Adt(adt_a), Ty::Adt(adt_b))
                    if adt_a.def == adt_b.def && adt_a.args.len() == adt_b.args.len() =>
                {
                    for (x, y) in adt_a.args.iter().zip(adt_b.args.iter()) {
                        self.solve_vars(x, y);
                    }
                }
                (Ty::Fn(fn_a), Ty::Fn(fn_b)) if fn_a.params.len() == fn_b.params.len() => {
                    for (x, y) in fn_a.params.iter().zip(fn_b.params.iter()) {
                        self.solve_vars(x, y);
                    }
                    self.solve_vars(&fn_a.ret, &fn_b.ret);
                }
                (
                    Ty::Prim(_)
                    | Ty::Void
                    | Ty::Never
                    | Ty::Unknown
                    | Ty::JsValue
                    | Ty::SelfTy
                    | Ty::Param(_)
                    | Ty::CatchErr(_)
                    | Ty::Nullable(_)
                    | Ty::Adt(_)
                    | Ty::Fn(_)
                    | Ty::Pii(_),
                    _,
                ) => {}
            }
        });
    }
}
