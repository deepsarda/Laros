//! Flow-sensitive narrowing (`Place`, `Narrowed`, `Narrowing`), logical combinators
//! (`!`, `&&`, `||`), pre-loop `mut`-assignment invalidation, and reactive lifetime tracking
//! (Compiler → 11. Type checking → Narrowing; Language specification → Expressions → is).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_hir::{BlockId, Body, Expr, ExprId, LocalId, Stmt};

use crate::decl::DeclDb;
use crate::fits::{FitSite, join_types};
use crate::ty::{Ty, TypeDefId};

/// Root of a narrowable path (`local` variable/parameter or provided value).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlaceRoot {
    Local(LocalId),
    Provided(TypeDefId),
}

/// A narrowable variable or field path (`user`, `d.conflict`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Place {
    pub root: PlaceRoot,
    pub fields: Vec<Name>,
}

impl Place {
    #[must_use]
    pub fn local(id: LocalId) -> Self {
        Self {
            root: PlaceRoot::Local(id),
            fields: Vec::new(),
        }
    }

    /// Returns `true` if `self` is the same place as `other` or a field path beneath it.
    #[must_use]
    pub fn starts_with_local(&self, id: LocalId) -> bool {
        self.root == PlaceRoot::Local(id)
    }
}

/// Result of narrowing a [`Place`]: either a concrete type or a union narrowed to one new case.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Narrowed {
    pub ty: Ty,
    pub case: Option<usize>,
}

/// Two narrowing environments produced by a test expression: when true vs when false.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Narrowing {
    pub if_true: Vec<(Place, Narrowed)>,
    pub if_false: Vec<(Place, Narrowed)>,
}

impl Narrowing {
    /// `!cond`: swap true and false lists.
    #[must_use]
    pub fn negate(mut self) -> Self {
        std::mem::swap(&mut self.if_true, &mut self.if_false);
        self
    }

    /// `a && b`: true gets `a.true` then `b.true`; false gets the intersection of `a.false` and
    /// `b.false` joined per place.
    #[must_use]
    pub fn and(db: &dyn DeclDb, mut a: Self, mut b: Self) -> Self {
        a.if_true.append(&mut b.if_true);
        let if_false = intersect_lists(db, &a.if_false, &b.if_false);
        Self {
            if_true: a.if_true,
            if_false,
        }
    }

    /// `a || b`: true gets the intersection of `a.true` and `b.true` joined per place; false gets
    /// `a.false` then `b.false`.
    #[must_use]
    pub fn or(db: &dyn DeclDb, mut a: Self, mut b: Self) -> Self {
        let if_true = intersect_lists(db, &a.if_true, &b.if_true);
        a.if_false.append(&mut b.if_false);
        Self {
            if_true,
            if_false: a.if_false,
        }
    }
}

fn intersect_lists(
    db: &dyn DeclDb,
    left: &[(Place, Narrowed)],
    right: &[(Place, Narrowed)],
) -> Vec<(Place, Narrowed)> {
    let mut out = Vec::new();
    for (place, ln) in left {
        if let Some((_, rn)) = right.iter().find(|(p, _)| p == place) {
            if ln.case.is_some() && ln.case == rn.case && ln.ty == rn.ty {
                out.push((place.clone(), ln.clone()));
            } else if ln.case.is_none()
                && rn.case.is_none()
                && let Ok(joined) = join_types(db, &[ln.ty.clone(), rn.ty.clone()], FitSite::Normal)
            {
                out.push((
                    place.clone(),
                    Narrowed {
                        ty: joined,
                        case: None,
                    },
                ));
            }
        }
    }
    out
}

/// How long a narrowing on a local stays valid (Language specification → Expressions → How long a
/// narrowing lasts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NarrowLifetime {
    /// Constants, parameters, provided values, loop vars outside markup.
    Immutable,
    /// `mut` variable of the current function (invalidated on assign, loop-assign, or closure).
    FunctionMut,
    /// Reactive state (`url mut`, `local mut`, `derived`, `source`, prop, store field, markup
    /// loop var): valid in markup & initializers, invalidated inside handlers/timers/closures.
    Reactive,
}

/// Active narrowing state threaded through statements and expressions.
#[derive(Debug, Clone, Default)]
pub(super) struct NarrowEnv {
    active: BTreeMap<Place, Narrowed>,
    /// Locals whose narrowing was ended by a loop assigning them inside the current branch.
    ended_by_loop: BTreeSet<LocalId>,
    /// Locals whose narrowing was ended by crossing into a handler/lambda/timer.
    ended_by_handler: BTreeSet<LocalId>,
}

impl NarrowEnv {
    pub(super) fn apply(&mut self, items: &[(Place, Narrowed)]) {
        for (place, narrowed) in items {
            self.active.insert(place.clone(), narrowed.clone());
            if let PlaceRoot::Local(id) = place.root {
                self.ended_by_loop.remove(&id);
                self.ended_by_handler.remove(&id);
            }
        }
    }

    pub(super) fn get(&self, place: &Place) -> Option<&Narrowed> {
        self.active.get(place)
    }

    pub(super) fn was_ended_by_loop(&self, local: LocalId) -> bool {
        self.ended_by_loop.contains(&local)
    }

    pub(super) fn was_ended_by_handler(&self, local: LocalId) -> bool {
        self.ended_by_handler.contains(&local)
    }

    /// Invalidates all narrowings rooted at `local` (after assignment `x = ...`).
    pub(super) fn invalidate_local(&mut self, local: LocalId) {
        self.active.retain(|p, _| !p.starts_with_local(local));
    }

    /// Invalidates all narrowings rooted at any local in `locals` (used to avoid resurrecting
    /// narrowings invalidated in a non-diverging sibling branch of `if` or `match`).
    pub(super) fn invalidate_locals(&mut self, locals: &BTreeSet<LocalId>) {
        if !locals.is_empty() {
            self.active
                .retain(|p, _| !matches!(p.root, PlaceRoot::Local(id) if locals.contains(&id)));
        }
    }

    /// Pre-loop invalidation: ends narrowings on every `mut` local assigned anywhere inside the
    /// loop body, remembering them so reading `x.field` right after emits `T016::NarrowingEndedByLoop`.
    pub(super) fn invalidate_loop_assigned(&mut self, assigned: &BTreeSet<LocalId>) {
        for &local in assigned {
            let had_narrow = self.active.keys().any(|p| p.starts_with_local(local));
            if had_narrow {
                self.invalidate_local(local);
                self.ended_by_loop.insert(local);
            }
        }
    }

    /// Builds the narrowing environment visible inside a lambda, nested function, or timer block:
    /// immutable locals stay narrowed; `mut` and reactive locals revert to their declared types.
    pub(super) fn for_closure(&self, lifetime_of: impl Fn(LocalId) -> NarrowLifetime) -> Self {
        let mut child = Self::default();
        for (place, narrowed) in &self.active {
            match place.root {
                PlaceRoot::Provided(_) => {
                    child.active.insert(place.clone(), narrowed.clone());
                }
                PlaceRoot::Local(id) => match lifetime_of(id) {
                    NarrowLifetime::Immutable => {
                        child.active.insert(place.clone(), narrowed.clone());
                    }
                    NarrowLifetime::FunctionMut | NarrowLifetime::Reactive => {
                        child.ended_by_handler.insert(id);
                    }
                },
            }
        }
        child
    }

    /// Extracts a [`Place`] from a bare local or field-access chain (`x`, `d.conflict`).
    pub(super) fn expr_place(
        body: &Body,
        res: &laros_hir::BodyResolution,
        expr_id: ExprId,
    ) -> Option<Place> {
        let mut fields = Vec::new();
        let mut cur = expr_id;
        loop {
            match &body.exprs[cur] {
                Expr::Path(path) if path.segments.len() == 1 => {
                    let Some(laros_hir::Resolution::Local(local)) = res.expr_resolutions.get(cur)
                    else {
                        return None;
                    };
                    fields.reverse();
                    return Some(Place {
                        root: PlaceRoot::Local(*local),
                        fields,
                    });
                }
                Expr::Field {
                    base,
                    name,
                    optional: false,
                } => {
                    fields.push(name.clone());
                    cur = *base;
                }
                Expr::Missing
                | Expr::Refused { .. }
                | Expr::Path(_)
                | Expr::Lit(_)
                | Expr::Call { .. }
                | Expr::Field { optional: true, .. }
                | Expr::Index { .. }
                | Expr::ChainEnd(_)
                | Expr::Unary { .. }
                | Expr::Binary { .. }
                | Expr::Is { .. }
                | Expr::Try(_)
                | Expr::If { .. }
                | Expr::Match { .. }
                | Expr::Lambda(_)
                | Expr::Block(_)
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
                | Expr::SelfValue => return None,
            }
        }
    }
}

/// Resolution-aware helper finding all `LocalId`s assigned anywhere inside `block_id`.
pub(super) fn collect_assigned_locals_resolved(
    body: &Body,
    res: &laros_hir::BodyResolution,
    block_id: BlockId,
    out: &mut BTreeSet<LocalId>,
) {
    laros_base::maybe_grow(|| {
        for &stmt_id in &body.blocks[block_id].stmts {
            collect_assigned_stmt_resolved(body, res, stmt_id, out);
        }
    });
}

pub(super) fn collect_assigned_expr_resolved(
    body: &Body,
    res: &laros_hir::BodyResolution,
    expr_id: ExprId,
    out: &mut BTreeSet<LocalId>,
) {
    laros_base::maybe_grow(|| match &body.exprs[expr_id] {
        Expr::Block(b) => collect_assigned_locals_resolved(body, res, *b, out),
        Expr::Match { value, arms, .. } => {
            collect_assigned_expr_resolved(body, res, *value, out);
            for arm in arms {
                match arm.body {
                    laros_hir::MatchArmBody::Expr(e) => {
                        collect_assigned_expr_resolved(body, res, e, out);
                    }
                    laros_hir::MatchArmBody::Block(b) => {
                        collect_assigned_locals_resolved(body, res, b, out);
                    }
                }
            }
        }
        Expr::If {
            cond,
            then_expr,
            else_expr,
        } => {
            collect_assigned_expr_resolved(body, res, *cond, out);
            collect_assigned_expr_resolved(body, res, *then_expr, out);
            collect_assigned_expr_resolved(body, res, *else_expr, out);
        }
        Expr::Element(elem_id) => collect_assigned_element_resolved(body, res, *elem_id, out),
        Expr::ChainEnd(inner) | Expr::Try(inner) | Expr::Unary { operand: inner, .. } => {
            collect_assigned_expr_resolved(body, res, *inner, out);
        }
        Expr::Binary { lhs, rhs, .. }
        | Expr::Index {
            base: lhs,
            index: rhs,
        } => {
            collect_assigned_expr_resolved(body, res, *lhs, out);
            collect_assigned_expr_resolved(body, res, *rhs, out);
        }
        Expr::Field { base, .. } | Expr::Is { value: base, .. } => {
            collect_assigned_expr_resolved(body, res, *base, out);
        }
        Expr::Call { callee, args, .. } => {
            collect_assigned_expr_resolved(body, res, *callee, out);
            for a in args {
                collect_assigned_expr_resolved(body, res, a.value, out);
            }
        }
        Expr::List(items) => {
            for &it in items {
                collect_assigned_expr_resolved(body, res, it, out);
            }
        }
        Expr::Map(entries) => {
            for &(k, v) in entries {
                collect_assigned_expr_resolved(body, res, k, out);
                collect_assigned_expr_resolved(body, res, v, out);
            }
        }
        Expr::Record { fields, .. } | Expr::Braces(fields) => {
            for &(_, v) in fields {
                collect_assigned_expr_resolved(body, res, v, out);
            }
        }
        Expr::Str { parts, tag } => {
            if let Some(t) = tag {
                collect_assigned_expr_resolved(body, res, *t, out);
            }
            for p in parts {
                if let laros_hir::StrPart::Interp(e) = p {
                    collect_assigned_expr_resolved(body, res, *e, out);
                }
            }
        }
        Expr::Refused { value, .. } => collect_assigned_expr_resolved(body, res, *value, out),
        Expr::Raise(Some(e)) => collect_assigned_expr_resolved(body, res, *e, out),
        // Stop at closure/timer boundaries: assignments inside them don't run inline in the loop.
        Expr::Lambda(_)
        | Expr::Timer { .. }
        | Expr::Missing
        | Expr::Path(_)
        | Expr::Lit(_)
        | Expr::EmptyBraces
        | Expr::Raise(None)
        | Expr::NotFound
        | Expr::Nothing
        | Expr::Null
        | Expr::SelfValue => {}
    });
}

fn collect_assigned_element_resolved(
    body: &Body,
    res: &laros_hir::BodyResolution,
    elem_id: laros_hir::ElementId,
    out: &mut BTreeSet<LocalId>,
) {
    laros_base::maybe_grow(|| {
        let elem = &body.elements[elem_id];
        for attr in &elem.attrs {
            match &attr.value {
                laros_hir::AttrValue::Value(e) => {
                    collect_assigned_expr_resolved(body, res, *e, out);
                }
                laros_hir::AttrValue::TextWithHoles(parts) => {
                    for p in parts {
                        if let laros_hir::StrPart::Interp(e) = p {
                            collect_assigned_expr_resolved(body, res, *e, out);
                        }
                    }
                }
                laros_hir::AttrValue::Bare
                | laros_hir::AttrValue::Text(_)
                | laros_hir::AttrValue::Missing => {}
            }
        }
        for child in &elem.children {
            match child {
                laros_hir::MarkupChild::Element(e) => {
                    collect_assigned_element_resolved(body, res, *e, out);
                }
                laros_hir::MarkupChild::Insertion(e) => {
                    collect_assigned_expr_resolved(body, res, *e, out);
                }
                laros_hir::MarkupChild::Stmt(s) => {
                    collect_assigned_stmt_resolved(body, res, *s, out);
                }
                laros_hir::MarkupChild::Text(_) => {}
            }
        }
    });
}

pub(super) fn collect_assigned_stmt_resolved(
    body: &Body,
    res: &laros_hir::BodyResolution,
    stmt_id: laros_hir::StmtId,
    out: &mut BTreeSet<LocalId>,
) {
    laros_base::maybe_grow(|| match &body.stmts[stmt_id] {
        Stmt::Assign { target, value, .. } => {
            let mut cur = *target;
            loop {
                match &body.exprs[cur] {
                    Expr::Path(path) if path.segments.len() == 1 => {
                        if let Some(laros_hir::Resolution::Local(local)) =
                            res.expr_resolutions.get(cur)
                        {
                            out.insert(*local);
                        }
                        break;
                    }
                    Expr::Field { base, .. } | Expr::Index { base, .. } => cur = *base,
                    Expr::Missing
                    | Expr::Refused { .. }
                    | Expr::Path(_)
                    | Expr::Lit(_)
                    | Expr::Call { .. }
                    | Expr::ChainEnd(_)
                    | Expr::Unary { .. }
                    | Expr::Binary { .. }
                    | Expr::Is { .. }
                    | Expr::Try(_)
                    | Expr::If { .. }
                    | Expr::Match { .. }
                    | Expr::Lambda(_)
                    | Expr::Block(_)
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
                    | Expr::SelfValue => break,
                }
            }
            collect_assigned_expr_resolved(body, res, *value, out);
        }
        Stmt::If {
            cond,
            then_block,
            else_branch,
        } => {
            collect_assigned_expr_resolved(body, res, *cond, out);
            collect_assigned_locals_resolved(body, res, *then_block, out);
            if let Some(eb) = else_branch {
                match eb {
                    laros_hir::ElseBranch::Block(b) => {
                        collect_assigned_locals_resolved(body, res, *b, out);
                    }
                    laros_hir::ElseBranch::ElseIf(s) => {
                        collect_assigned_stmt_resolved(body, res, *s, out);
                    }
                }
            }
        }
        Stmt::For { body: inner, .. } | Stmt::While { body: inner, .. } => {
            collect_assigned_locals_resolved(body, res, *inner, out);
        }
        Stmt::Value {
            init: Some(init), ..
        } => collect_assigned_expr_resolved(body, res, *init, out),
        Stmt::Markup(elem_id) => collect_assigned_element_resolved(body, res, *elem_id, out),
        Stmt::Expr(e) => collect_assigned_expr_resolved(body, res, *e, out),
        Stmt::Value { init: None, .. }
        | Stmt::Ref { .. }
        | Stmt::Mount { .. }
        | Stmt::Effect { .. }
        | Stmt::Function(_)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::AfterResponse(_)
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
