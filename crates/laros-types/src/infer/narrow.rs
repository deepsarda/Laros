//! Flow-sensitive narrowing (`Place`, `Narrowing`), logical combinators
//! (`!`, `&&`, `||`), pre-loop `mut`-assignment invalidation, and reactive lifetime tracking
//! (Compiler → 11. Type checking → Narrowing; Language specification → Expressions → is).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::{T010, T011, T014, T016, T024, T028};
use laros_diagnostics::{Message, MessageRow};
use laros_hir::visit::{BodyVisitor, walk_expr, walk_stmt};
use laros_hir::{
    BlockId, Body, BodyResolution, Expr, ExprId, InnerBodyId, LibraryFile, LocalId, ProjectMember,
    Resolution, Stmt, StmtId,
};

use crate::decl::DeclDb;
use crate::library::provided_type;
use crate::packages::{WHOLE, place_of_import};
use crate::ty::Ty;

use super::InferCtx;
use super::assign::{Code, RunningCode, steps};
use super::cases_left::{CasesLeft, Narrowed, VALUE};
use super::member::written_path;

mod branches;

/// What a path starts at that a test can say something about.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlaceRoot {
    Local(LocalId),
    /// A file's constant, a store, the type of a provided value (`Viewer`), or the config, whose variables are its
    /// fields. A cookie isn't here: the code that tests it can also set it.
    Item(ItemKey),
    /// `self` in a method.
    SelfValue,
    /// What a package or a binding file exports, by the path at which its exports are looked up.
    Export {
        path: String,
        name: Name,
    },
}

impl PlaceRoot {
    fn of_item(key: &ItemKey) -> Option<Self> {
        (key.kind != ItemKind::Cookie).then(|| Self::Item(key.clone()))
    }

    /// What the name that means `resolution` starts, with the `fields` behind it, from the last one to the first. A
    /// whole binding file isn't a value itself, so its field `limit` is the start, as an imported `limit` is.
    fn of_name(resolution: &Resolution, fields: &mut Vec<Name>) -> Option<Self> {
        match resolution {
            Resolution::Local(local) => Some(Self::Local(*local)),
            Resolution::Item(key) => Self::of_item(key),
            Resolution::Std(id) => Self::of_item(&provided_type(*id)?.key),
            Resolution::External(binding) => {
                let (path, name) = place_of_import(binding)?;
                let whole = name == WHOLE;
                let name = if whole {
                    fields.pop()?
                } else {
                    Name::new(name)
                };
                Some(Self::Export { path, name })
            }
            Resolution::TypeParam(_)
            | Resolution::SelfType
            | Resolution::Currency(_)
            | Resolution::CaseWaiting
            | Resolution::FieldWaiting
            | Resolution::Unknown => None,
        }
    }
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
}

/// What an assignment or an updating call changes: `user.address`, with everything below it. Of a list or a map that it changes an
/// item of, it's only what's below, like `todos.first`: `todos` itself stays what a test said.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ChangedPlace {
    place: Place,
    only_below: bool,
}

impl ChangedPlace {
    /// What an assignment to `target` changes, if a test can say something about it.
    pub(super) fn of_target(body: &Body, res: &BodyResolution, target: ExprId) -> Option<Self> {
        let list_of = |step: ExprId| {
            if let Expr::Index { base, .. } = body.exprs[step] {
                Some(base)
            } else {
                None
            }
        };
        // `a.rows` in `a.rows[i].cells[j]`, since no test says anything about an item.
        let list = steps(body, target).filter_map(list_of).last();
        Some(Self {
            place: NarrowEnv::expr_place(body, res, list.unwrap_or(target))?,
            only_below: list.is_some(),
        })
    }

    /// What the updating call `callee(…)`, like `todos.append(todo)`, changes: `todos` is still there after it, with
    /// other items.
    pub(super) fn of_call(body: &Body, res: &BodyResolution, callee: ExprId) -> Option<Self> {
        let Expr::Field { base, .. } = body.exprs[callee] else {
            return None;
        };
        Some(Self {
            only_below: true,
            ..Self::of_target(body, res, base)?
        })
    }

    fn holds(&self, place: &Place) -> bool {
        place.root == self.place.root
            && place.fields.starts_with(&self.place.fields)
            && !(self.only_below && place.fields.len() == self.place.fields.len())
    }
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

    /// Two things that one test says.
    pub(super) fn beside(mut self, mut other: Self) -> Self {
        self.if_true.append(&mut other.if_true);
        self.if_false.append(&mut other.if_false);
        self
    }

    /// `a && b`: true gets `a.true` then `b.true`; false gets the places in both `a.false` and `b.false`, each with
    /// what's left of it in one of the two. `tested_as` says what a place was in front of the tests.
    #[must_use]
    pub fn and(db: &dyn DeclDb, tested_as: &BTreeMap<Place, Ty>, mut a: Self, mut b: Self) -> Self {
        a.if_true.append(&mut b.if_true);
        let if_false = one_of_lists(db, tested_as, &a.if_false, &b.if_false);
        Self {
            if_true: a.if_true,
            if_false,
        }
    }

    /// `a || b`: true gets the places in both `a.true` and `b.true`, in the same way; false gets `a.false` then
    /// `b.false`.
    #[must_use]
    pub fn or(db: &dyn DeclDb, tested_as: &BTreeMap<Place, Ty>, mut a: Self, mut b: Self) -> Self {
        let if_true = one_of_lists(db, tested_as, &a.if_true, &b.if_true);
        a.if_false.append(&mut b.if_false);
        Self {
            if_true,
            if_false: a.if_false,
        }
    }

    /// Forgets what the test says about what's `changed` after it.
    pub(super) fn forget(&mut self, changed: &BTreeSet<ChangedPlace>) {
        for says in [&mut self.if_true, &mut self.if_false] {
            says.retain(|(place, _)| !changed.iter().any(|it| it.holds(place)));
        }
    }
}

/// What holds where one of the two lists does.
fn one_of_lists(
    db: &dyn DeclDb,
    tested_as: &BTreeMap<Place, Ty>,
    left: &[(Place, Narrowed)],
    right: &[(Place, Narrowed)],
) -> Vec<(Place, Narrowed)> {
    let mut out = Vec::new();
    for (place, ln) in left {
        // The last test of a place knows what the ones before it say.
        let Some((_, rn)) = right.iter().rfind(|(p, _)| p == place) else {
            continue;
        };
        let one = one_of(db, tested_as.get(place), ln, rn);
        out.extend(one.map(|one| (place.clone(), one)));
    }
    out
}

/// What holds of a place where one of the two does. In front of the tests it was a `whole`.
fn one_of(
    db: &dyn DeclDb,
    whole: Option<&Ty>,
    one: &Narrowed,
    other: &Narrowed,
) -> Option<Narrowed> {
    if one == other {
        return Some(one.clone());
    }
    one.or(other, db, whole?)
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
    /// The `export let` of a binding file, which that file can assign at any time.
    Never,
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
                NarrowLifetime::FunctionMut | NarrowLifetime::Reactive | NarrowLifetime::Never => {
                    child.end_by_handler(place.clone(), narrowed.clone());
                }
            }
        }
        child
    }

    /// Extracts a [`Place`] from a name or a field path (`x`, `d.conflict`, `Shop.cart`). `d?.conflict` is the same
    /// one, since a test that finds a value there says that `d` isn't `null` either. Each kind of name is listed
    /// here and in [`PlaceRoot::of_name`], so that a new one has to say whether it narrows.
    pub(super) fn expr_place(body: &Body, res: &BodyResolution, expr_id: ExprId) -> Option<Place> {
        let mut fields = Vec::new();
        let mut cur = expr_id;
        let root = loop {
            match &body.exprs[cur] {
                Expr::SelfValue => break PlaceRoot::SelfValue,
                Expr::Path(path) if path.segments.len() == 1 => {
                    break PlaceRoot::of_name(res.expr_resolutions.get(cur)?, &mut fields)?;
                }
                Expr::Field { base, name, .. } => match res.member_resolutions.get(cur) {
                    // `lib.last`, of a file that's imported whole, is the same place as an imported `last`.
                    Some(ProjectMember::Shared(key)) => break PlaceRoot::of_item(key)?,
                    Some(ProjectMember::EnvVar { config, name }) => {
                        fields.push(name.clone());
                        break PlaceRoot::Item(config.clone());
                    }
                    Some(
                        ProjectMember::DbFile(_)
                        | ProjectMember::DbFunction(_)
                        | ProjectMember::Collection(_)
                        | ProjectMember::Unknown,
                    ) => return None,
                    None => {
                        fields.push(name.clone());
                        cur = *base;
                    }
                },
                Expr::Missing
                | Expr::Refused { .. }
                | Expr::Path(_)
                | Expr::Lit(_)
                | Expr::Call { .. }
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
                | Expr::Null => return None,
            }
        };
        fields.reverse();
        Some(Place { root, fields })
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
            PlaceRoot::Item(_) | PlaceRoot::SelfValue => NarrowLifetime::Immutable,
            PlaceRoot::Export { path, name } => {
                let exports = self.db.package_exports(path);
                let export = exports
                    .as_ref()
                    .and_then(|them| them.get(path, name.as_str()));
                if export.is_some_and(|export| export.can_change) {
                    NarrowLifetime::Never
                } else {
                    NarrowLifetime::Immutable
                }
            }
        }
    }

    /// What a test says where a `value` passes it that's `what`: just that, and where that's no `null`, that nothing in
    /// front of a `?.` in it is `null` either, like the `post` of `post?.author`.
    pub(super) fn says_of(&self, value: ExprId, what: Narrowed) -> Vec<(Place, Narrowed)> {
        let place_of = |step| NarrowEnv::expr_place(self.body, self.res, step);
        let Some(place) = place_of(value) else {
            return Vec::new();
        };
        let is_there = !matches!(what.ty, Ty::Nullable(_));
        let in_front = steps(self.body, value).filter_map(|step| {
            if is_there
                && let Expr::Field {
                    base,
                    optional: true,
                    ..
                } = self.body.exprs[step]
                && let tested = self.in_front_of_test(base)
                && matches!(tested.ty, Ty::Nullable(_))
            {
                Some((place_of(base)?, tested.with(self.db, &[VALUE])))
            } else {
                None
            }
        });
        std::iter::once((place, what)).chain(in_front).collect()
    }

    /// What the tests in front say of `value`, a `ty`, if it's a name or a field path that one of them saw. A test of
    /// `visitor?.plan` counts the `null` of a missing `visitor` too. Where there is a `visitor`, its `plan` is declared
    /// without a `?`, so that `null` is gone.
    pub(super) fn tested(&self, value: ExprId, ty: &Ty) -> Option<Narrowed> {
        let place = NarrowEnv::expr_place(self.body, self.res, value)?;
        let tested = self.narrow.get(&place)?;
        let may_be_null = |ty: &Ty| matches!(ty, Ty::Nullable(_));
        let is_there = may_be_null(&tested.ty) && !may_be_null(&self.unifier.resolve_deep(ty));
        Some(if is_there {
            tested.with(self.db, &[VALUE])
        } else {
            tested.clone()
        })
    }

    /// Which cases the tests in front have left of `value`, where code works on a `ty`: its own type, or the one behind
    /// its `?`.
    pub(super) fn left_of(&self, value: ExprId, ty: &Ty) -> CasesLeft {
        let tested = self.tested(value, ty);
        tested.map_or(CasesLeft::All, |tested| tested.left)
    }

    /// What `value`, whose type is known already, is in front of a test of it.
    pub(super) fn in_front_of_test(&self, value: ExprId) -> Narrowed {
        let ty = self.types.expr_ty.get(value).unwrap_or(&Ty::Unknown);
        let ty = self.unifier.resolve_deep(ty);
        let left = self.left_of(value, &ty);
        Narrowed { ty, left }
    }

    /// Takes in what a test says, for the code that it covers. A function, a lambda or an effect of a component
    /// runs later than the page is drawn, or for longer, so there it says nothing about what can change while
    /// the page is open (Language specification → Expressions → How long a narrowing lasts, rule 3).
    pub(super) fn narrow_by(&mut self, tested: &[(Place, Narrowed)]) {
        let runs_later = !matches!(self.scope.running.code, Code::Item);
        for (place, narrowed) in tested {
            let holds = match self.lifetime_of(place) {
                NarrowLifetime::Immutable | NarrowLifetime::FunctionMut => true,
                NarrowLifetime::Reactive => !runs_later,
                NarrowLifetime::Never => false,
            };
            if holds {
                self.narrow.apply(place.clone(), narrowed.clone());
            } else {
                self.narrow.end_by_handler(place.clone(), narrowed.clone());
            }
        }
    }

    /// Ends what a test said about what an assignment or an updating call `changed`, from here on.
    pub(super) fn end_narrowing_of(&mut self, changed: Option<ChangedPlace>) {
        if let Some(changed) = changed {
            self.narrow.forget(&changed);
            self.assigned.insert(changed);
        }
    }

    /// Ends what's narrowed on everything that a loop assigns in its `block`, or in the `cond` of a `while`: a round
    /// starts behind the one before it, and so does the code after the loop, where a `break` may leave it.
    pub(super) fn enter_loop(&mut self, cond: Option<ExprId>, block: BlockId) {
        let mut assigned = AssignedInARound {
            res: self.res,
            muts: &self.local_mut,
            changed: BTreeSet::new(),
        };
        if let Some(cond) = cond {
            assigned.visit_expr(self.body, cond);
        }
        assigned.visit_block(self.body, block);
        let changed = assigned.changed;
        self.narrow.forget_in_loop(&changed);
        self.assigned.extend(changed);
    }

    /// The error of `base` where a test said something about it that doesn't hold here any more, and with which it
    /// `was_right`. So `s?.length` and `shape.area()`, which the wider type has too, are no error.
    pub(super) fn mistake_of_ended_test(
        &self,
        base: ExprId,
        was_right: impl Fn(&Self, &Narrowed) -> bool,
    ) -> Option<Message> {
        let place = NarrowEnv::expr_place(self.body, self.res, base)?;
        let was_right = |before: &Narrowed| was_right(self, before);
        let name = || written_path(self.body, base);
        if self.narrow.ended_by_loop(&place).is_some_and(was_right) {
            Some(T016::NarrowingEndedByLoop { name: name()? }.into())
        } else if self.narrow.ended_by_handler(&place).is_some_and(was_right) {
            Some(T016::NarrowingEndedByHandler { name: name()? }.into())
        } else {
            None
        }
    }

    /// The error instead of a `message` at `expr` that says that a value may be `null`, where a test took the `null`
    /// away and doesn't hold here any more: "Test it first" is what the reader has done. A new message that says so
    /// goes into one of the two lists.
    pub(super) fn mistake_of_null_that_is_back(
        &self,
        expr: ExprId,
        message: &Message,
    ) -> Option<&Message> {
        let is_one_of = |rows: [&MessageRow; 3]| rows.iter().any(|row| message.is(row));
        let of_base = [
            &T014::NullableReceiver,
            &T014::NullableTarget,
            &T024::MaybeNull,
        ];
        let value = if is_one_of([&T010::MaybeNull, &T011::MaybeNullInText, &T028::MaybeNull]) {
            expr
        } else if is_one_of(of_base)
            && let Expr::Field { base, .. } | Expr::Index { base, .. } = self.body.exprs[expr]
        {
            base
        } else {
            return None;
        };
        self.null_is_back.get(&value)
    }
}

/// Collects what the code of a loop assigns in each round. A function, a lambda, a timer or an effect in there
/// has code of its own, which doesn't run as a part of the round.
struct AssignedInARound<'a> {
    res: &'a BodyResolution,
    /// The `mut` variables in front of the loop.
    muts: &'a BTreeMap<LocalId, RunningCode>,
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
        // Of anything but a `mut`, a method with such a name is the project's own, and only reads it.
        if let Expr::Call { callee, .. } = body.exprs[expr]
            && let Expr::Field { name, .. } = &body.exprs[callee]
            && LibraryFile::has_updating(name)
            && let Some(changed) = ChangedPlace::of_call(body, self.res, callee)
            && let PlaceRoot::Local(local) = changed.place.root
            && self.muts.contains_key(&local)
        {
            self.changed.insert(changed);
        }
        if !matches!(body.exprs[expr], Expr::Timer { .. }) {
            walk_expr(self, body, expr);
        }
    }

    fn visit_inner_body(&mut self, _: &Body, _: InnerBodyId) {}
}
