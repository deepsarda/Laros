//! What a pattern of a `match` gives its names (Language specification → Patterns → Pattern forms).
//! A pattern that can't be right has an error and the type `Unknown`, so that the check of the
//! whole `match` stays silent about it.

use laros_base::Name;
use laros_diagnostics::messages::{T002, T010, T012, T025};
use laros_diagnostics::{Arg, BodyNode};
use laros_hir::{
    Expr, ExprId, Literal, LocalId, MatchArm, Pat, PatId, Path, Resolution, TypeRef, TypeRefId,
};

use crate::cases::{Case, Union, Way, as_held_in, way_to};
use crate::decl::join_segments;
use crate::fits::{Border, across, apply_pii, is_of_javascript, std_adt_named, without_label};
use crate::match_check::{names_behind_a_null, pats_in};
use crate::packages::{class_of_a_package, is_of_a_package, is_told_by_javascript};
use crate::ty::Ty;

use super::InferCtx;
use super::case_pat::Written;
use super::cases_left::CasesLeft;
use super::narrow::NarrowLifetime;

/// What a bare `Failed` names where an arm begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BareFailed {
    /// The case of the matched union.
    Case,
    /// The platform's failure of the matched call (Errors → The ? operator, rule 4). Whether the call does
    /// fail is a fact of the graph, so the check of the whole `match` waits for it.
    OfTheCall,
}

/// The value that a pattern is held against.
#[derive(Clone, Copy)]
pub(super) struct Held<'t> {
    pub(super) ty: &'t Ty,
    failed: BareFailed,
    /// What the run started with whose status it is, if it's that of a run.
    pub(super) input: Option<&'t Ty>,
}

/// The type a pattern is held against, without what it looks through: `?`, `Owned` and the label
/// `Pii`, which the names it binds keep.
pub(super) struct Matched {
    pub(super) ty: Ty,
    pub(super) is_labeled: bool,
}

impl Matched {
    pub(super) fn of(ty: &Ty) -> Self {
        let mut inner = ty;
        let mut is_labeled = false;
        while let Ty::Nullable(next) | Ty::Owned(next) | Ty::Pii(next) = inner {
            is_labeled |= matches!(inner, Ty::Pii(_));
            inner = next;
        }
        let ty = inner.clone();
        Self { ty, is_labeled }
    }

    /// Whether its values aren't known here: an error came before, or they're a package's.
    pub(super) const fn is_unknown(&self) -> bool {
        matches!(
            self.ty,
            Ty::Unknown | Ty::Var(_) | Ty::JsValue | Ty::CatchErr(_)
        )
    }
}

impl InferCtx<'_> {
    /// Types the patterns of the `arms` that `value`, of the type `scrutinee_ty`, is held against. Says of each
    /// whether it's a `Failed` arm, where a `raise` on its own passes the failure on.
    pub(super) fn check_arm_pats(
        &mut self,
        value: ExprId,
        scrutinee_ty: &Ty,
        arms: &[MatchArm],
    ) -> Vec<bool> {
        let ty = &self.unifier.resolve_deep(scrutinee_ty);
        let matched = Matched::of(ty);
        let is_live = matched.ty.is_live();
        let failed = if !is_live && self.may_fail(value) {
            BareFailed::OfTheCall
        } else {
            BareFailed::Case
        };
        let input = self.input_of_run(value).filter(|_| is_live);
        let input = input.as_ref();
        for arm in arms {
            self.check_pat(arm.pat, Held { ty, failed, input });
        }
        let left = self.left_of(value, ty);
        let matched = (ty, &left);
        for (pat, local) in names_behind_a_null(self.db, self.body, &self.types, matched, arms) {
            let value = self.declared_ty(local).behind_null().clone();
            self.types.pat_ty.insert(pat, value.clone());
            self.types.local_ty.insert(local, value);
        }
        // The value may have been read before, by another type.
        self.types.cases_left.remove(&value);
        if left != CasesLeft::All {
            self.types.cases_left.insert(value, left);
        }
        // One with a wrong name on a side has the type `Unknown`.
        for pat in arms.iter().flat_map(|arm| pats_in(self.body, arm.pat)) {
            if let Pat::Or(sides) = &self.body.pats[pat]
                && !self.names_have_one_type(sides)
            {
                self.types.pat_ty.insert(pat, Ty::Unknown);
            }
        }
        arms.iter().map(|arm| self.is_failed_arm(arm.pat)).collect()
    }

    /// What the runs start with whose status `value` is: `Todo` for `adding.status` and `adding.for(id)`, where
    /// `adding` is an `Action<Todo, …>` or a `Form<Todo, …>`.
    fn input_of_run(&self, value: ExprId) -> Option<Ty> {
        let member = if let Expr::Call { callee, .. } = self.body.exprs[value] {
            callee
        } else {
            value
        };
        let Expr::Field { base, .. } = self.body.exprs[member] else {
            return None;
        };
        let Ty::Adt(runs) = self.unifier.resolve_deep(self.types.expr_ty.get(base)?) else {
            return None;
        };
        let has_runs = ["Action", "Form"]
            .iter()
            .any(|name| runs.def.is_std_named(name));
        runs.args.first().filter(|_| has_runs).cloned()
    }

    /// Whether every way into the arm is a `Failed` that's no case of a union of the project's.
    fn is_failed_arm(&self, pat_id: PatId) -> bool {
        laros_base::maybe_grow(|| match &self.body.pats[pat_id] {
            Pat::Or(alternatives) => alternatives.iter().all(|&alt| self.is_failed_arm(alt)),
            Pat::Case { path, .. } => match self.types.pat_cases.get(&pat_id) {
                Some(way) => {
                    let of_the_project =
                        way.first().is_some_and(|(def, _)| def.as_item().is_some());
                    is_bare_failed(path) && !of_the_project
                }
                None => true,
            },
            Pat::Missing => true,
            Pat::Wildcard | Pat::Bind(_) | Pat::Typed { .. } | Pat::Lit(_) | Pat::Null => false,
        })
    }

    fn check_pat(&mut self, pat_id: PatId, held: Held<'_>) {
        laros_base::maybe_grow(|| {
            let ty = self.type_pat(pat_id, held);
            self.types.pat_ty.insert(pat_id, ty.unwrap_or(Ty::Unknown));
        });
    }

    /// Types the patterns inside another one, each against the type at its place. One without a place has
    /// none.
    pub(super) fn check_inner_pats(&mut self, pats: &[PatId], tys: impl IntoIterator<Item = Ty>) {
        let mut tys = tys.into_iter();
        for &pat in pats {
            let ty = &self
                .unifier
                .resolve_deep(&tys.next().unwrap_or(Ty::Unknown));
            let held = Held {
                ty,
                failed: BareFailed::Case,
                input: None,
            };
            self.check_pat(pat, held);
        }
    }

    /// The type of a pattern: its own for `User u` and `42`, and otherwise the matched one. `None`
    /// when it can't be right or isn't known.
    fn type_pat(&mut self, pat_id: PatId, held: Held<'_>) -> Option<Ty> {
        let body = self.body;
        let scrutinee = held.ty;
        match &body.pats[pat_id] {
            Pat::Missing => None,
            Pat::Wildcard => Some(scrutinee.clone()),
            Pat::Null => self.type_null_pat(pat_id, scrutinee),
            Pat::Bind(local) => {
                self.bind(*local, scrutinee.clone());
                Some(scrutinee.clone())
            }
            Pat::Typed { ty, local } => self.type_typed_pat(pat_id, *ty, *local, scrutinee),
            Pat::Lit(literal) => self.type_literal_pat(pat_id, literal, scrutinee),
            Pat::Case { path, args } => self.type_case_pat(pat_id, path, args.as_deref(), held),
            Pat::Or(alternatives) => {
                for &alternative in alternatives {
                    self.check_pat(alternative, held);
                }
                Some(scrutinee.clone())
            }
        }
    }

    /// Gives `local`, which a pattern or the header of a `for` declares, the type `ty`. In what's drawn, its value is
    /// another one as soon as that of the pattern or the list is.
    pub(super) fn bind(&mut self, local: LocalId, ty: Ty) {
        self.types.local_ty.insert(local, ty);
        let lifetime = if self.scope.holds_state() {
            NarrowLifetime::Reactive
        } else {
            NarrowLifetime::Immutable
        };
        self.local_lifetime.insert(local, lifetime);
    }

    /// `Circle(r)`, or a name alone, `Circle` and `User`, which has no `args`.
    fn type_case_pat(
        &mut self,
        pat_id: PatId,
        path: &Path,
        args: Option<&[PatId]>,
        held: Held<'_>,
    ) -> Option<Ty> {
        let inside = args.unwrap_or_default();
        if held.failed == BareFailed::OfTheCall && is_bare_failed(path) {
            self.check_inner_pats(inside, [std_adt_named("RequestError", [Ty::Never])]);
            return None;
        }
        let matched = Matched::of(held.ty);
        let means = self.res.pat_resolutions.get(pat_id);
        if args.is_none()
            && let Some(ty) = self.type_by_name(means, path, &matched.ty)
            && self.takes(pat_id, &ty, held.ty, &matched)?
        {
            self.types.pat_cases.entry(pat_id).or_default();
            return Some(ty);
        }
        let class = self.type_of_a_package(means, path);
        if let Some(class) = class.filter(|class| self.is_class_of(class, &matched.ty)) {
            return self.type_class_pat(pat_id, class, inside, &matched.ty);
        }
        if matched.is_unknown() {
            self.check_inner_pats(inside, []);
            return None;
        }
        self.check_case_pat(pat_id, path, args, held, &matched)
    }

    /// `User u`: the value itself, without its `null`, or a member of it as far down as a fit reaches.
    fn type_typed_pat(
        &mut self,
        pat_id: PatId,
        written: TypeRefId,
        local: LocalId,
        scrutinee: &Ty,
    ) -> Option<Ty> {
        let matched = Matched::of(scrutinee);
        if let Some((case, mut held)) = self.case_as_a_type(written, &matched.ty) {
            if let [(name, _)] = held.fields.as_mut_slice() {
                *name = self.body.locals[local].name.clone();
            }
            let pattern = held.as_pattern(self.db, |ty| self.print_ty(ty));
            self.emit_pat(pat_id, T002::CaseInAPattern { case, pattern });
            self.bind(local, Ty::Unknown);
            return None;
        }
        let mut ty = self.lower_type_ref(written);
        if matched.is_labeled && ty != *scrutinee {
            // It may be written with the value's label, as behind `is`.
            ty = without_label(&ty).0;
        }
        ty = as_held_in(self.db, &matched.ty, ty);
        self.bind(local, apply_pii(ty.clone(), matched.is_labeled));
        let is_member = self.takes(pat_id, &ty, scrutinee, &matched)?;
        if !is_member {
            let two = self.type_names_two_things(written, &matched.ty);
            let message = two.unwrap_or_else(|| {
                let named = self.print_ty(&ty);
                self.not_a_member(&named, &matched.ty, Written::AsAPattern(Some(&[]), None))
            });
            self.emit_pat(pat_id, message);
            self.bind(local, Ty::Unknown);
        }
        is_member.then_some(ty)
    }

    /// Whether a pattern that says the type `ty`, as in `User u` and `User`, takes something of the `scrutinee`: the
    /// value itself, without its `null`, or a member of it as far down as a fit reaches, to which it keeps the way.
    /// `None` when that isn't known.
    fn takes(&mut self, pat_id: PatId, ty: &Ty, scrutinee: &Ty, matched: &Matched) -> Option<bool> {
        if ty == scrutinee {
            return Some(true);
        }
        if ty.contains_unknown() || matched.ty.contains_unknown() {
            return None;
        }
        if self.is_class_of(ty, &matched.ty) {
            return Some(true);
        }
        if matched.is_unknown() {
            return None;
        }
        // What a package gave is decoded where a pattern holds it too: `Ok(List<Doctor> found)`.
        let border = self.border_between(&matched.ty, ty, false);
        if !is_of_javascript(ty) && across(self.db, &matched.ty, ty, border).is_ok() {
            return Some(true);
        }
        self.record_way(pat_id, &matched.ty, ty)
    }

    /// Whether `ty` is a class of a package that an object of the type `matched` may be of. It fits by what it has.
    fn is_class_of(&self, ty: &Ty, matched: &Ty) -> bool {
        is_told_by_javascript(self.db, matched)
            && class_of_a_package(self.db, ty).is_some()
            && across(self.db, ty, matched, Border::Anywhere).is_ok()
    }

    /// `RateError(_)`: a `class` of a package, as `RateError` says it alone. Nothing else goes in the parentheses.
    fn type_class_pat(
        &mut self,
        pat_id: PatId,
        class: Ty,
        args: &[PatId],
        matched: &Ty,
    ) -> Option<Ty> {
        let body = self.body;
        let is_right = matches!(args, [arg] if body.pats[*arg] == Pat::Wildcard);
        self.check_inner_pats(args, is_right.then(|| class.clone()));
        if is_right {
            self.types.pat_cases.insert(pat_id, Vec::new());
            return Some(class);
        }
        let name = self.print_ty(&class);
        let near = T012::NotMemberNear {
            near: Name::new(&format!("{name} value")),
            target: Arg::Ty(name),
            found: Arg::Ty(self.print_ty(matched)),
        };
        self.emit_pat(pat_id, near);
        None
    }

    /// The case that a pattern has as a type, with a name behind it, and how it's written there: `OrderError.Expired x`,
    /// or `Slow x` where the `matched` union has that case and no type is called that. The `F034` of the name gives way
    /// to its error, which is about more of the line.
    fn case_as_a_type(&self, written: TypeRefId, matched: &Ty) -> Option<(String, Case)> {
        let TypeRef::Named { path, .. } = &self.body.types[written] else {
            return None;
        };
        let union = match (self.res.type_resolutions.get(written)?, path.segments.len()) {
            (Resolution::Unknown, 1) => Union::of(self.db, matched)?,
            (_, 1) => return None,
            (of, _) => Union::of(self.db, &Ty::adt(self.type_in_front(Some(of), path)?, []))?,
        };
        let (_, mut case) = union.case_named(path.segments.last()?.as_str())?;
        let written = join_segments(&path.segments);
        if path.segments.len() > 1 && is_of_a_package(union.def()) {
            // A type of the project may have the case's name too, so the union stays in front.
            (case.name, case.member) = (Name::new(&written), None);
        }
        (!case.is_a_type()).then_some((written, case))
    }

    fn type_null_pat(&mut self, pat_id: PatId, scrutinee: &Ty) -> Option<Ty> {
        let mut inner = scrutinee;
        while let Ty::Owned(next) | Ty::Pii(next) = inner {
            inner = next;
        }
        if matches!(inner, Ty::Nullable(_)) {
            return Some(scrutinee.clone());
        }
        let matched = Matched::of(scrutinee);
        if !matched.is_unknown() && !matched.ty.contains_unknown() {
            let expected = Arg::Ty(self.print_ty(&matched.ty));
            self.emit_pat(pat_id, T010::NullNotTaken { expected });
        }
        None
    }

    /// `42`: a value of the matched type, or of a member of it.
    fn type_literal_pat(&mut self, pat_id: PatId, literal: &Literal, scrutinee: &Ty) -> Option<Ty> {
        let matched = Matched::of(scrutinee);
        let ty = self.type_lit(literal, Some(&matched.ty));
        if matched.is_unknown() || matched.ty.contains_unknown() {
            return None;
        }
        let is_member = self.record_way(pat_id, &matched.ty, &ty)?;
        let as_text = self.case_as_text(literal, &matched.ty, BodyNode::Pat(pat_id.into_raw()));
        if let Some(error) = as_text.filter(|_| !is_member) {
            self.diagnostics.push(error);
        } else if !is_member {
            let mismatch = T010::Mismatch {
                found: Arg::Ty(self.print_ty(&ty)),
                expected: Arg::Ty(self.print_ty(&matched.ty)),
            };
            self.emit_pat(pat_id, mismatch);
        }
        is_member.then_some(ty)
    }

    /// Keeps the way from `matched` to its member `ty`. Gives whether there's one, and `None` when an
    /// error in a declaration leaves it open.
    fn record_way(&mut self, pat_id: PatId, matched: &Ty, ty: &Ty) -> Option<bool> {
        match way_to(self.db, matched, ty) {
            Way::Of(way) => {
                if !way.is_empty() {
                    self.types.pat_cases.insert(pat_id, way);
                }
                Some(true)
            }
            Way::NoMember if self.has_lost_part(matched) => None,
            Way::NoMember => Some(false),
            Way::Unknown => None,
        }
    }

    /// Whether each side of a `|` makes the same names, each with the same type (rule 3). Other names
    /// have their error already (`F011`).
    fn names_have_one_type(&mut self, alternatives: &[PatId]) -> bool {
        let Some((&first, others)) = alternatives.split_first() else {
            return true;
        };
        let first = self.names_of(first);
        let mut is_right = true;
        for &alternative in others {
            let names = self.names_of(alternative);
            is_right &= names.len() == first.len();
            for (name, local, pat_id) in names {
                let Some((_, same, _)) = first.iter().find(|(other, ..)| *other == name) else {
                    is_right = false;
                    continue;
                };
                let (first, second) = (self.declared_ty(*same), self.declared_ty(local));
                if first == second || first.contains_unknown() || second.contains_unknown() {
                    continue;
                }
                is_right = false;
                let two_types = T025::TwoTypes {
                    name,
                    first: Arg::Ty(self.print_ty(&first)),
                    second: Arg::Ty(self.print_ty(&second)),
                };
                self.emit_pat(pat_id, two_types);
            }
        }
        is_right
    }

    /// The names a pattern makes, each with its own pattern. A `|` in it has those of its first side.
    fn names_of(&self, pat_id: PatId) -> Vec<(Name, LocalId, PatId)> {
        let mut names = Vec::new();
        let mut pats = vec![pat_id];
        while let Some(pat) = pats.pop() {
            match &self.body.pats[pat] {
                Pat::Bind(local) | Pat::Typed { local, .. } => {
                    names.push((self.body.locals[*local].name.clone(), *local, pat));
                }
                case @ Pat::Case { .. } => pats.extend(case.inside().iter().rev()),
                Pat::Or(alternatives) => pats.extend(alternatives.first()),
                Pat::Missing | Pat::Wildcard | Pat::Lit(_) | Pat::Null => {}
            }
        }
        names
    }
}

fn is_bare_failed(path: &Path) -> bool {
    matches!(&*path.segments, [name] if name.as_str() == "Failed")
}
