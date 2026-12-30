//! Flow-sensitive narrowing (`Place`, `Narrowed`, `Narrowing`), logical combinators
//! (`!`, `&&`, `||`), pre-loop `mut`-assignment invalidation, and reactive lifetime tracking
//! (Compiler → 11. Type checking → Narrowing; Language specification → Expressions → is).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{ItemKey, ItemKind, Name};
use laros_hir::{BlockId, Body, Expr, ExprId, LocalId, MapKey, Resolution, Stmt};

use crate::decl::DeclDb;
use crate::fits::{FitSite, join_types};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::assign::{Code, steps};

/// Root of a narrowable path (`local` variable/parameter, or a declaration's name).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlaceRoot {
    Local(LocalId),
    /// A file's constant, a store, or the type of a provided value (`Viewer`). A cookie isn't here: the code that
    /// tests it can also set it.
    Item(ItemKey),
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

    #[must_use]
    pub fn item(key: ItemKey) -> Self {
        Self {
            root: PlaceRoot::Item(key),
            fields: Vec::new(),
        }
    }

    /// The place as it's written, like `user.address`.
    pub(super) fn text(&self, body: &Body) -> String {
        let root = match &self.root {
            PlaceRoot::Local(local) => body.locals[*local].name.as_str(),
            PlaceRoot::Item(key) => key.name.ident().map_or("the value", Name::as_str),
        };
        let fields = self.fields.iter().map(Name::as_str);
        let path: Vec<&str> = std::iter::once(root).chain(fields).collect();
        path.join(".")
    }
}

/// What an assignment changes: `user.address`, with everything below it. Of a list or a map that it changes an
/// item of, it's only what's below, like `todos.first`: `todos` itself stays what a test said.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ChangedPlace {
    place: Place,
    only_below: bool,
}

impl ChangedPlace {
    /// What an assignment to `target` changes, if it starts at a variable. No test speaks of anything else.
    pub(super) fn of_target(
        body: &Body,
        res: &laros_hir::BodyResolution,
        target: ExprId,
    ) -> Option<Self> {
        let mut steps: Vec<ExprId> = steps(body, target).collect();
        let Some(Resolution::Local(local)) = res.expr_resolutions.get(steps.pop()?) else {
            return None;
        };
        let mut changed = Self {
            place: Place::local(*local),
            only_below: false,
        };
        for step in steps.into_iter().rev() {
            if let Expr::Field { name, .. } = &body.exprs[step] {
                changed.place.fields.push(name.clone());
            } else {
                changed.only_below = true;
                break;
            }
        }
        Some(changed)
    }

    fn holds(&self, place: &Place) -> bool {
        place.root == self.place.root
            && place.fields.starts_with(&self.place.fields)
            && !(self.only_below && place.fields.len() == self.place.fields.len())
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
    /// Constants, a file's too, parameters, provided values, loop vars outside markup.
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
    /// What a test said about places that a loop assigns inside the current branch.
    ended_by_loop: BTreeMap<Place, Narrowed>,
    /// What a test said about places before a handler, a lambda or a timer began.
    ended_by_handler: BTreeMap<Place, Narrowed>,
}

impl NarrowEnv {
    pub(super) fn apply(&mut self, place: Place, narrowed: Narrowed) {
        self.ended_by_loop.remove(&place);
        self.ended_by_handler.remove(&place);
        self.active.insert(place, narrowed);
    }

    pub(super) fn get(&self, place: &Place) -> Option<&Narrowed> {
        self.active.get(place)
    }

    /// Remembers what a test says about `place` that doesn't hold here, so that reading a field that only
    /// `narrowed` has says `T016::NarrowingEndedByHandler`.
    fn end_by_handler(&mut self, place: Place, narrowed: Narrowed) {
        self.active.remove(&place);
        self.ended_by_handler.insert(place, narrowed);
    }

    /// What a test said about `place` until a loop ended it.
    pub(super) fn ended_by_loop(&self, place: &Place) -> Option<&Narrowed> {
        self.ended_by_loop.get(place)
    }

    /// What a test said about `place` until a handler, a lambda or a timer began.
    pub(super) fn ended_by_handler(&self, place: &Place) -> Option<&Narrowed> {
        self.ended_by_handler.get(place)
    }

    /// Forgets what a test said about `place`, and returns it.
    pub(super) fn take(&mut self, place: &Place) -> Option<(Place, Narrowed)> {
        self.active.remove_entry(place)
    }

    /// Forgets what the tests before an assignment said about what it changes.
    pub(super) fn forget(&mut self, changed: &ChangedPlace) {
        self.active.retain(|place, _| !changed.holds(place));
    }

    /// The same for everything that a loop's body changes, from where the loop starts. It remembers the places,
    /// so that reading a field of one says `T016::NarrowingEndedByLoop`.
    pub(super) fn forget_in_loop(&mut self, changed: &BTreeSet<ChangedPlace>) {
        for each in changed {
            let ended = self.active.iter().filter(|(place, _)| each.holds(place));
            let ended = ended.map(|(place, narrowed)| (place.clone(), narrowed.clone()));
            self.ended_by_loop.extend(ended);
            self.forget(each);
        }
    }

    /// Builds the narrowing environment visible inside a lambda, nested function, or timer block:
    /// what never changes stays narrowed; a `mut` and a reactive value have their declared types again.
    pub(super) fn for_closure(&self, lifetime_of: impl Fn(&Place) -> NarrowLifetime) -> Self {
        let mut child = Self {
            ended_by_handler: self.ended_by_handler.clone(),
            ..Self::default()
        };
        for (place, narrowed) in &self.active {
            match lifetime_of(place) {
                NarrowLifetime::Immutable => {
                    child.active.insert(place.clone(), narrowed.clone());
                }
                NarrowLifetime::FunctionMut | NarrowLifetime::Reactive => {
                    child.end_by_handler(place.clone(), narrowed.clone());
                }
            }
        }
        child
    }

    /// Extracts a [`Place`] from a bare local or field-access chain (`x`, `d.conflict`, `Shop.cart`).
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
                    let root = match res.expr_resolutions.get(cur) {
                        Some(Resolution::Local(local)) => PlaceRoot::Local(*local),
                        Some(Resolution::Item(key)) if key.kind != ItemKind::Cookie => {
                            PlaceRoot::Item(key.clone())
                        }
                        _ => return None,
                    };
                    fields.reverse();
                    return Some(Place { root, fields });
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

impl InferCtx<'_> {
    pub(super) fn lifetime_of(&self, place: &Place) -> NarrowLifetime {
        match &place.root {
            PlaceRoot::Local(local) => {
                // The `form` of a page is a constant, and what's typed into it changes `form.title`.
                let ty = self.local_ty.get(*local);
                let is_live = matches!(ty, Some(Ty::Adt(adt)) if matches!(adt.def, TypeDefId::Std(id) if id.is_live()));
                if is_live && !place.fields.is_empty() {
                    return NarrowLifetime::Reactive;
                }
                let lifetime = self.local_lifetime.get(local).copied();
                lifetime.unwrap_or(NarrowLifetime::Immutable)
            }
            PlaceRoot::Item(key) if key.kind == ItemKind::Store => NarrowLifetime::Reactive,
            PlaceRoot::Item(_) => NarrowLifetime::Immutable,
        }
    }

    /// Takes in what a test says, for the code that it covers. A function, a lambda or an effect of a component
    /// runs later than the page is drawn, or for longer, so there it says nothing about what can change while
    /// the page is open (Language specification → Expressions → How long a narrowing lasts, rule 3).
    pub(super) fn narrow_by(&mut self, tested: &[(Place, Narrowed)]) {
        let runs_later = !matches!(self.scope.running.code, Code::Item);
        for (place, narrowed) in tested {
            if runs_later && self.lifetime_of(place) == NarrowLifetime::Reactive {
                self.narrow.end_by_handler(place.clone(), narrowed.clone());
            } else {
                self.narrow.apply(place.clone(), narrowed.clone());
            }
        }
    }
}

/// Resolution-aware helper finding all `LocalId`s assigned anywhere inside `block_id`.
pub(super) fn collect_assigned_locals_resolved(
    body: &Body,
    res: &laros_hir::BodyResolution,
    block_id: BlockId,
    out: &mut BTreeSet<ChangedPlace>,
) {
    laros_base::maybe_grow(|| {
        for &stmt_id in &body.blocks[block_id].stmts {
            collect_assigned_stmt_resolved(body, res, stmt_id, out);
        }
    });
}

fn collect_assigned_expr_resolved(
    body: &Body,
    res: &laros_hir::BodyResolution,
    expr_id: ExprId,
    out: &mut BTreeSet<ChangedPlace>,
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
            for (key, value) in entries {
                if let MapKey::Value(key) = key {
                    collect_assigned_expr_resolved(body, res, *key, out);
                }
                collect_assigned_expr_resolved(body, res, *value, out);
            }
        }
        Expr::Record { fields, .. } => {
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
    out: &mut BTreeSet<ChangedPlace>,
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

fn collect_assigned_stmt_resolved(
    body: &Body,
    res: &laros_hir::BodyResolution,
    stmt_id: laros_hir::StmtId,
    out: &mut BTreeSet<ChangedPlace>,
) {
    laros_base::maybe_grow(|| match &body.stmts[stmt_id] {
        Stmt::Assign { target, value, .. } => {
            out.extend(ChangedPlace::of_target(body, res, *target));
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
