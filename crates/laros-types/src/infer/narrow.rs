//! Flow-sensitive narrowing (`Place`, `Narrowed`, `Narrowing`), logical combinators
//! (`!`, `&&`, `||`), pre-loop `mut`-assignment invalidation, and reactive lifetime tracking
//! (Compiler → 11. Type checking → Narrowing; Language specification → Expressions → is).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::T016;
use laros_hir::visit::{BodyVisitor, walk_expr, walk_stmt};
use laros_hir::{
    BlockId, Body, BodyResolution, Expr, ExprId, InnerBodyId, LibraryFile, LocalId, ProjectMember,
    Resolution, Stmt, StmtId,
};

use crate::decl::DeclDb;
use crate::fits::{FitSite, join_types};
use crate::library::provided_type;
use crate::ty::Ty;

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
    pub(super) fn of_target(body: &Body, res: &BodyResolution, target: ExprId) -> Option<Self> {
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
    pub(super) fn expr_place(body: &Body, res: &BodyResolution, expr_id: ExprId) -> Option<Place> {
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
                        Some(Resolution::Std(id)) => {
                            PlaceRoot::Item(provided_type(*id)?.key.clone())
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
                    // `lib.last`, of a file that's imported whole, is the same place as an imported `last`.
                    if let Some(ProjectMember::Shared(key)) = res.member_resolutions.get(cur) {
                        fields.reverse();
                        let root = PlaceRoot::Item(key.clone());
                        return (key.kind != ItemKind::Cookie).then_some(Place { root, fields });
                    }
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
                let ty = self.types.local_ty.get(*local);
                let is_live = ty.is_some_and(Ty::is_live);
                if is_live && !place.fields.is_empty() {
                    return NarrowLifetime::Reactive;
                }
                let lifetime = self.local_lifetime.get(local).copied();
                lifetime.unwrap_or(NarrowLifetime::Immutable)
            }
            // The library's `Location` is another one behind each link.
            PlaceRoot::Item(key)
                if key.kind == ItemKind::Store || LibraryFile::at(&key.file).is_some() =>
            {
                NarrowLifetime::Reactive
            }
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

    /// Ends what's narrowed on everything that a loop assigns in its `block`, or in the `cond` of a `while`: a round
    /// starts behind the one before it, and so does the code after the loop, where a `break` may leave it.
    pub(super) fn enter_loop(&mut self, cond: Option<ExprId>, block: BlockId) {
        let mut assigned = AssignedInARound {
            res: self.res,
            changed: BTreeSet::new(),
        };
        if let Some(cond) = cond {
            assigned.visit_expr(self.body, cond);
        }
        assigned.visit_block(self.body, block);
        self.narrow.forget_in_loop(&assigned.changed);
        self.assigned.extend(assigned.changed);
    }

    /// Ends what's narrowed on the places that a branch `assigned`, unless nothing after it runs.
    pub(super) fn leave_branch(&mut self, assigned: BTreeSet<ChangedPlace>, diverges: bool) {
        if diverges {
            return;
        }
        for changed in &assigned {
            self.narrow.forget(changed);
        }
        self.assigned.extend(assigned);
    }

    /// Emits `T016::NarrowingEndedByLoop` or `T016::NarrowingEndedByHandler` when a test said something about
    /// `base` that doesn't hold here any more. Only for where that's what's missing, so that `s?.length` and
    /// `shape.area()`, which the wider type has too, are no error.
    pub(super) fn check_narrowing_ended_diagnostic(
        &mut self,
        expr_id: ExprId,
        base: ExprId,
    ) -> bool {
        if let Some(place) = NarrowEnv::expr_place(self.body, self.res, base) {
            let name = place.text(self.body);
            if self.narrow.ended_by_loop(&place).is_some() {
                self.emit_expr(expr_id, T016::NarrowingEndedByLoop { name });
                return true;
            }
            if self.narrow.ended_by_handler(&place).is_some() {
                self.emit_expr(expr_id, T016::NarrowingEndedByHandler { name });
                return true;
            }
        }
        false
    }
}

/// Collects what the code of a loop assigns in each round. A function, a lambda, a timer or an effect in there
/// has code of its own, which doesn't run as a part of the round.
struct AssignedInARound<'a> {
    res: &'a BodyResolution,
    changed: BTreeSet<ChangedPlace>,
}

impl BodyVisitor for AssignedInARound<'_> {
    fn visit_stmt(&mut self, body: &Body, stmt: StmtId) {
        let written = &body.stmts[stmt];
        if let Stmt::Assign { target, .. } = written {
            let changed = ChangedPlace::of_target(body, self.res, *target);
            self.changed.extend(changed);
        }
        if !matches!(
            written,
            Stmt::Mount { .. } | Stmt::Effect { .. } | Stmt::AfterResponse(_)
        ) {
            walk_stmt(self, body, stmt);
        }
    }

    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        if !matches!(body.exprs[expr], Expr::Timer { .. }) {
            walk_expr(self, body, expr);
        }
    }

    fn visit_inner_body(&mut self, _: &Body, _: InnerBodyId) {}
}
