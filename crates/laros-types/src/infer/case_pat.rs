//! Which case of a union a pattern like `Circle(r)` means, and what's wrong when it means none
//! (Language specification → Patterns → Pattern forms, rules 2, 6 and 8).

use laros_base::Name;
use laros_diagnostics::messages::{T012, T014, T015, T022};
use laros_diagnostics::{Arg, Message, NoteId, nearest_name};
use laros_hir::{ExprId, Pat, PatId, Path, Resolution, StdId, TypeRef, TypeRefId};

use crate::cases::{Case, Union, is_empty_record, member_declared_as};
use crate::decl::join_segments;
use crate::fits::apply_pii;
use crate::library::{facts_of_a_failed_run, type_of_the_language};
use crate::packages::{imported_type, is_of_a_package, type_of_browser};
use crate::ty::{Ty, TypeDefId, TypeParamId};

use super::InferCtx;
use super::narrow::NarrowEnv;
use super::pat::{Held, Matched};

impl InferCtx<'_> {
    /// Finds the case that `path` names in the matched union and types the patterns inside it. A name alone has no
    /// `args`, and takes the case whatever it holds. Gives the type of the pattern, if it's right: the one that `User u`
    /// has for `User` alone, and otherwise that of the value it's `held` against.
    pub(super) fn check_case_pat(
        &mut self,
        pat_id: PatId,
        path: &Path,
        args: Option<&[PatId]>,
        held: Held<'_>,
        matched: &Matched,
    ) -> Option<Ty> {
        let inside = args.unwrap_or_default();
        let means = self.res.pat_resolutions.get(pat_id);
        if let Some(message) = self.names_two_things(path, means, &matched.ty) {
            self.check_inner_pats(inside, []);
            self.emit_pat(pat_id, message);
            return None;
        }
        let union = Union::of(self.db, &matched.ty);
        let found = union.as_ref();
        let found = found.and_then(|union| self.own_case(union, means, path));
        // `Chart.Bar(b)`, where the package's type is a member.
        let imported = self.type_of_a_package(means, path);
        let is_it = |case: &Case| {
            let both = (&case.member, &imported);
            matches!(both, (Some(Ty::Adt(of)), Some(Ty::Adt(is))) if of.def == is.def)
        };
        let found = found.or_else(|| {
            let mut cases = union.as_ref()?.cases().enumerate();
            cases.find(|(_, case)| is_it(case))
        });
        if union.is_none() && inside.is_empty() && self.is_record_named(path, &matched.ty) {
            self.types.pat_cases.insert(pat_id, Vec::new());
            return Some(held.ty.clone());
        }
        let Some((index, mut case)) = found else {
            self.check_inner_pats(inside, []);
            // `Shape` in `Shape.Circle(r)`.
            let written_in = self.type_in_front(means, path);
            let is_known = written_in.is_some() || imported.is_some();
            if self.should_be_a_case(pat_id, is_known, matched) {
                let own = union.as_ref().map(Union::def);
                let other = written_in.filter(|written_in| Some(written_in) != own);
                let message = self.not_a_case(path, args, other.as_ref(), matched);
                self.emit_pat(pat_id, message);
            }
            return None;
        };
        if case.name.as_str() == "Failed"
            && let Some((_, facts)) = case.fields.last_mut()
            && let Some(input) = held.input
            && let Some(of_a_run) = facts_of_a_failed_run(&matched.ty, input)
        {
            *facts = of_a_run;
        }
        let fields = case.fields.iter().map(|(_, ty)| ty.clone());
        self.check_inner_pats(inside, fields.map(|ty| apply_pii(ty, matched.is_labeled)));
        if let Some(message) = args.and_then(|args| self.wrong_count(pat_id, &case, args.len())) {
            // Its declaration may have broken off, so nobody knows how many it was going to have.
            if !self.broke_off(&matched.ty) {
                self.emit_pat(pat_id, message);
            }
            return None;
        }
        let way = union.map(|union| (union.def().clone(), index));
        self.types
            .pat_cases
            .insert(pat_id, way.into_iter().collect());
        let is_a_type_alone = args.is_none() && case.is_a_type();
        let own = case.member.filter(|_| is_a_type_alone);
        Some(own.unwrap_or_else(|| held.ty.clone()))
    }

    /// The case of the `union` itself that `path` names, whose first name `means` this: `Circle`, or `Shape.Circle`.
    pub(super) fn own_case(
        &self,
        union: &Union,
        means: Option<&Resolution>,
        path: &Path,
    ) -> Option<(usize, Case)> {
        let is_its_own = path.segments.len() == 1
            || self.type_in_front(means, path).as_ref() == Some(union.def());
        let name = path.segments.last().filter(|_| is_its_own)?;
        union.case_named(name.as_str())
    }

    /// The type that `path` says alone of a `matched` value, where its first name `means` this: `User`, and `Page<Todo>`
    /// for `Page`. `None` where a case of the matched union itself has the name.
    pub(super) fn type_by_name(
        &self,
        means: Option<&Resolution>,
        path: &Path,
        matched: &Ty,
    ) -> Option<Ty> {
        let union = Union::of(self.db, matched);
        if union.is_some_and(|union| self.own_case(&union, means, path).is_some()) {
            return None;
        }
        // Only what's inside another value has to be imported.
        if is_called(path, matched) {
            return Some(matched.clone());
        }
        let ty = if let Some(ty) = self.type_of_a_package(means, path) {
            ty
        } else if path.segments.len() > 1 {
            return None;
        } else if let Resolution::TypeParam(name) = means? {
            let params = &self.around.type_params;
            let index = params.iter().rposition(|param| param == name)?;
            Ty::Param(TypeParamId(index as u32))
        } else {
            let def = TypeDefId::named_by(means?)?;
            let own = match &def {
                TypeDefId::Std(id) => type_of_the_language(*id),
                TypeDefId::Item(key) if !key.kind.is_type() => return None,
                TypeDefId::Item(_) | TypeDefId::Currency(_) => None,
            };
            own.unwrap_or_else(|| Ty::adt(def, []))
        };
        let declared = if let Ty::Adt(named) = &ty {
            member_declared_as(self.db, matched, &named.def)
        } else {
            None
        };
        Some(declared.unwrap_or(ty))
    }

    /// The type of a package or of the browser that `path` names, whose first name `means` this: `Chart.Bar`.
    pub(super) fn type_of_a_package(&self, means: Option<&Resolution>, path: &Path) -> Option<Ty> {
        let (_, behind) = path.segments.split_first()?;
        let ty = if let Resolution::External(binding) = means? {
            imported_type(self.db, binding, behind)?
        } else if matches!(means?, Resolution::Std(StdId::DOM)) {
            type_of_browser(self.db, &join_segments(behind), Vec::new())?
        } else {
            return None;
        };
        (matches!(ty, Ty::Adt(_)) && !ty.contains_unknown()).then_some(ty)
    }

    /// What's wrong with `path` where a `ty` goes, if it's the bare name of a case of that package's union, and `means`
    /// a type of the project too (Types → What can be a member, rule 6).
    pub(super) fn names_two_things(
        &self,
        path: &Path,
        means: Option<&Resolution>,
        ty: &Ty,
    ) -> Option<Message> {
        let is_type = matches!(means, Some(Resolution::Item(key)) if key.kind.is_type());
        let [name] = &*path.segments else { return None };
        let union = Union::of(self.db, ty).filter(|it| is_type && is_of_a_package(it.def()))?;
        let (index, _) = union.case_named(name.as_str())?;
        let (case, found) = (name.clone(), Arg::Ty(self.print_ty(ty)));
        Some(if let Some(text) = union.text_at(index) {
            let text = format!("{text:?}");
            T012::NamesTwoThings { case, found, text }.into()
        } else {
            T012::NamesTwoThingsWithoutText { case, found }.into()
        })
    }

    /// The same for a type that's `written`: the `Small` of `size is Small`, or the `Circle` of `Circle c => …`.
    pub(super) fn type_names_two_things(&self, written: TypeRefId, ty: &Ty) -> Option<Message> {
        let TypeRef::Named { path, .. } = &self.body.types[written] else {
            return None;
        };
        self.names_two_things(path, self.res.type_resolutions.get(written), ty)
    }

    /// Whether `path` is the name of the record `ty`, which has no fields: the `Gone` in `Err(Gone)` of a
    /// `Result<void, Gone>`. It takes every value of the type, as its name makes one.
    fn is_record_named(&self, path: &Path, ty: &Ty) -> bool {
        is_called(path, ty) && is_empty_record(self.db, ty)
    }

    /// Whether a name that's no case of the matched type is an error of its own: not when its name has
    /// one already, when it's a package's and nobody knows a type for it, or when an error leaves open which
    /// cases there are.
    fn should_be_a_case(&self, pat_id: PatId, is_known: bool, matched: &Matched) -> bool {
        let is_the_projects = !matches!(
            self.res.pat_resolutions.get(pat_id),
            None | Some(Resolution::Unknown | Resolution::External(_))
        );
        (is_the_projects || is_known) && !self.has_lost_part(&matched.ty)
    }

    /// What's wrong with the pattern of `path` and `args`, which is no case of the matched union. `other` is
    /// the union that it's written with, when that's another one.
    fn not_a_case(
        &self,
        path: &Path,
        args: Option<&[PatId]>,
        other: Option<&TypeDefId>,
        matched: &Matched,
    ) -> Message {
        let name = path.segments.last().map_or("", Name::as_str);
        if let Some(message) = word_of_another_language(name) {
            return message;
        }
        // `User(it)` on a `User?`, which is right on a union with a `type User`.
        if let ([alone], Some(args)) = (&*path.segments, args)
            && *alone == Case::of_type(matched.ty.clone()).name
        {
            let named = if let [arg] = args
                && let Pat::Bind(local) = self.body.pats[*arg]
            {
                self.body.locals[local].name.as_str()
            } else {
                "value"
            };
            let name = alone.clone();
            let example = format!("{} {named}", self.print_ty(&matched.ty));
            return T012::TypeOfTheValue { name, example }.into();
        }
        let front = names_in_front(path);
        let other = other.map(|other| (other, front.as_str()));
        self.not_a_member(name, &matched.ty, Written::AsAPattern(args, other))
    }

    /// Says that `name` is no member and no case of `ty`, with the one that it probably means.
    pub(super) fn not_a_member(&self, name: &str, ty: &Ty, written: Written<'_>) -> Message {
        // `Other.Circle` on a `Shape`, which has a `Circle` of its own.
        let is_of_both = Union::of(self.db, ty).is_some_and(|it| it.case_named(name).is_some());
        let other = written.with().filter(|_| is_of_both);
        let whole = other.map(|(_, front)| format!("{front}.{name}"));
        let name = whole.as_deref().unwrap_or(name);
        self.mistaken_case(name, ty, written).unwrap_or_else(|| {
            let target = Arg::Ty(name.into());
            let found = Arg::Ty(self.print_ty(ty));
            T012::NotMember { target, found }.into()
        })
    }

    /// What `name`, which is no case of `ty`, probably means: a case further inside, or one with nearly this name.
    pub(super) fn mistaken_case(
        &self,
        name: &str,
        ty: &Ty,
        written: Written<'_>,
    ) -> Option<Message> {
        let union = Union::of(self.db, ty)?;
        let inside = self.case_of_a_member(name.rsplit('.').next()?, &union, written);
        if inside.is_some() {
            return inside;
        }
        let cases: Vec<Name> = union.cases().map(|case| case.name).collect();
        let near = nearest_name(name, cases.iter().map(Name::as_str))?;
        let near = T012::NotMemberNear {
            target: Arg::Ty(name.into()),
            found: Arg::Ty(self.print_ty(ty)),
            near: Name::new(near),
        };
        Some(near.into())
    }

    /// Says that `name` isn't in `union` itself, but further inside: a case of a member (rule 8), or of the one value
    /// that a case holds, like the `Full` in `App(Full)`.
    fn case_of_a_member(&self, name: &str, union: &Union, written: Written<'_>) -> Option<Message> {
        let ways = self.ways_to_case(name, union, written);
        let (way, inner) = ways.first()?;
        let held = Matched::of(&way.last()?.fields.first()?.1).ty;
        let is_itself = inner.member.as_ref() == Some(&held);
        let case = Name::new(name);
        let found = Arg::Ty(union.def().name().into());
        let mut rights = ways
            .iter()
            .map(|(way, case)| self.with_way(way, case, written));
        Some(if is_itself || ways.len() > 1 {
            let ways = NoteId::Lines.with(rights.map(|right| NoteId::WriteThis.with([right])));
            T012::InsideACase { case, found, ways }.into()
        } else {
            let member = Arg::Ty(self.print_ty(&held));
            let right = rights.next()?;
            T012::CaseOfAMember {
                case,
                member,
                found,
                right,
            }
            .into()
        })
    }

    /// The same where `value`, of the type `ty`, is compared with a `union`: the `NotFound` of `e == NotFound`, or the
    /// `SaveError.Full` of `e == SaveError.Full`.
    pub(super) fn compared_case(&self, value: ExprId, ty: &Ty, union: &Ty) -> Option<Message> {
        let named = self.types.cases.get(&value);
        let record = is_empty_record(self.db, ty).then(|| Case::of_type(ty.clone()));
        let case = record.or_else(|| Union::of(self.db, ty)?.case(named?.1))?;
        let written = Written::AsAValue(named.map(|(with, _)| (with, with.name())));
        self.case_of_a_member(case.name.as_str(), &Union::of(self.db, union)?, written)
    }

    /// `case` with the cases on the `way` to it around it, as in `App(Full)`. A value of a member says only whose case it
    /// is, `TitleError.Empty`. Neither can stand behind an `is`, so there it's a test that works.
    fn with_way(&self, way: &[Case], case: &Case, written: Written<'_>) -> Arg {
        let holds_nothing = case.holds_nothing(self.db);
        let mut case = case.clone();
        match written {
            Written::AsAPattern(None, _) => case.fields.clear(),
            Written::AsAPattern(Some(args), _) => {
                for ((name, _), &arg) in case.fields.iter_mut().zip(args) {
                    if let Pat::Bind(local) = self.body.pats[arg] {
                        *name = self.body.locals[local].name.clone();
                    }
                }
            }
            Written::AsAValue(_) => {}
            Written::BehindIs(value, _) => {
                let tested = self.quote(value);
                // Only what has a name can be tested twice.
                let has_name = NarrowEnv::expr_place(self.body, self.res, value).is_some();
                if let ([outer], true, false) = (way, has_name, holds_nothing)
                    && let [(field, held)] = &outer.fields[..]
                {
                    let around = outer.name.clone().into();
                    if case.member.as_ref() == Some(&Matched::of(held).ty) {
                        return NoteId::Tested.with([tested, around]);
                    }
                    let member = outer.member.as_ref();
                    let field = member.map_or_else(|| format!(".{field}"), |_| String::new());
                    let inside = case.name.into();
                    return NoteId::TestedInside.with([tested, around, field.into(), inside]);
                }
                let (test, inside) = if holds_nothing {
                    (NoteId::ComparedWithAll, Written::AsAValue(None))
                } else {
                    (NoteId::LookedInside, Written::AsAPattern(Some(&[]), None))
                };
                return test.with([tested, self.with_way(way, &case, inside)]);
            }
        }
        let inside = case.as_pattern(self.db, |ty| self.print_ty(ty));
        let is_value = matches!(written, Written::AsAValue(_));
        let is_bare = !is_value || case.member.is_none() || holds_nothing;
        let around = way.iter().rev();
        let (right, _) = around.fold((inside, is_bare), |(inside, is_bare), outer| {
            match (&outer.member, is_bare) {
                (Some(_), false) => (inside, false),
                (Some(_), true) if is_value => (format!("{}.{inside}", outer.name), false),
                _ => (format!("{}({inside})", outer.name), true),
            }
        });
        right.into()
    }

    /// The nearest places below `union` with a case `name`, each with the cases on the way to it. They're in the union
    /// that the case is written with, if there's one. A record that a case holds counts too: the `NotFound` in
    /// `App(NotFound)`.
    fn ways_to_case(
        &self,
        name: &str,
        union: &Union,
        written: Written<'_>,
    ) -> Vec<(Vec<Case>, Case)> {
        let is_meant = |inner: &&Union| written.with().is_none_or(|(with, _)| with == inner.def());
        let mut found = Vec::new();
        let mut seen = vec![union.def().clone()];
        let mut level = vec![(Vec::new(), union.clone())];
        while found.is_empty() && !level.is_empty() {
            for (way, union) in std::mem::take(&mut level) {
                for outer in union.cases() {
                    let [(_, held)] = &outer.fields[..] else {
                        continue;
                    };
                    let itself = Case::of_type(Matched::of(held).ty);
                    let inner = itself.member.as_ref().and_then(|ty| Union::of(self.db, ty));
                    let is_itself = outer.member.is_none() && itself.name.as_str() == name;
                    let way: Vec<Case> = way.iter().cloned().chain([outer]).collect();
                    let of_inner = inner.as_ref().filter(is_meant);
                    let of_inner = of_inner.and_then(|inner| Some(inner.case_named(name)?.1));
                    if let Some(case) = of_inner.or(is_itself.then_some(itself)) {
                        found.push((way, case));
                    } else if let Some(inner) = inner.filter(|it| !seen.contains(it.def())) {
                        seen.push(inner.def().clone());
                        level.push((way, inner));
                    }
                }
            }
        }
        found
    }

    /// What's wrong with the pattern `pat_id` of a `case`, if it doesn't have as many patterns in it as the case has
    /// values, but `found`.
    fn wrong_count(&self, pat_id: PatId, case: &Case, found: usize) -> Option<Message> {
        let holds = case.fields.len();
        if found == holds
            || (found < holds && case.is_state)
            || (found == 0 && case.holds_nothing(self.db))
        {
            return None;
        }
        if case.fields.is_empty() {
            let case = case.name.clone();
            return Some(T015::FieldlessCaseCall { case }.into());
        }
        let found = match found {
            0 => String::from("none"),
            _ => found.to_string(),
        };
        // The sides of a `|` make the same names, so there the example makes none.
        let mut pats = self.body.pats.iter();
        let is_beside_another =
            pats.any(|(_, pat)| matches!(pat, Pat::Or(sides) if sides.contains(&pat_id)));
        let example = if is_beside_another {
            format!("{}({})", case.name, vec!["_"; holds].join(", "))
        } else {
            case.as_pattern(self.db, |ty| self.print_ty(ty))
        };
        let is_member = case.member.is_some();
        let case = case.name.clone();
        Some(if is_member && !is_beside_another {
            T015::UnnamedMember {
                case,
                found,
                example,
            }
            .into()
        } else {
            let holds = match holds {
                1 => String::from("1 value"),
                _ => format!("{holds} values"),
            };
            T015::WrongValueCount {
                case,
                holds,
                found,
                example,
            }
            .into()
        })
    }
}

/// Whether `path` is the name of the type `ty`.
fn is_called(path: &Path, ty: &Ty) -> bool {
    matches!((&*path.segments, ty), ([name], Ty::Adt(adt)) if name.as_str() == adt.def.name())
}

/// What stands in front of the last name of `path`: `shop.Size` in `shop.Size.Small`.
pub(super) fn names_in_front(path: &Path) -> String {
    let front = path.segments.split_last().map(|(_, front)| front);
    join_segments(front.unwrap_or_default())
}

/// The union that stands in front of a case, and how it's written there: `shop.Size`.
pub(super) type InFront<'a> = (&'a TypeDefId, &'a str);

/// How the case of a member is written with its union.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Written<'a> {
    /// `TitleError(TooLong(m))`, with the patterns in the case, if it isn't its name alone, and the union it's written
    /// with already.
    AsAPattern(Option<&'a [PatId]>, Option<InFront<'a>>),
    /// `TitleError.Empty`, with the union that it's written with, if there's one.
    AsAValue(Option<InFront<'a>>),
    /// Behind the `is` that tests this value, where nothing but a name can stand, and the union it's written with.
    BehindIs(ExprId, Option<InFront<'a>>),
}

impl<'a> Written<'a> {
    /// The other union that it's written with: `Inner` in `Inner.Dot`.
    const fn with(self) -> Option<InFront<'a>> {
        match self {
            Self::AsAPattern(_, with) | Self::AsAValue(with) | Self::BehindIs(_, with) => with,
        }
    }
}

/// What to say about a name that other languages have for something else of Laros's: `None` and `Some` for `null`, and
/// `True`.
pub(super) fn word_of_another_language(case: &str) -> Option<Message> {
    match case {
        "None" => Some(T022::NoneOnNullable {}.into()),
        "Some" => Some(T014::UseSomeNull {}.into()),
        "True" => Some(T022::TrueCapitalized {}.into()),
        _ => None,
    }
}
