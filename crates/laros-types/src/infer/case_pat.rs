//! Which case of a union a pattern like `Circle(r)` means, and what's wrong when it means none
//! (Language specification → Patterns → Pattern forms, rules 2, 6 and 8).

use laros_base::Name;
use laros_diagnostics::messages::{T012, T014, T015, T022};
use laros_diagnostics::{Arg, Message, nearest_name};
use laros_hir::{Pat, PatId, Path, Resolution};

use crate::cases::{Case, Union, is_empty_record};
use crate::fits::apply_pii;
use crate::library::facts_of_a_failed_run;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::pat::Matched;

impl InferCtx<'_> {
    /// Finds the case that `path` names in the matched union and types the patterns inside it. `input` is what
    /// the run started with whose status is matched, if it's that of a run. Gives whether the pattern is right.
    pub(super) fn check_case_pat(
        &mut self,
        pat_id: PatId,
        path: &Path,
        args: &[PatId],
        matched: &Matched,
        input: Option<&Ty>,
    ) -> bool {
        let union = Union::of(self.db, &matched.ty);
        // `Shape` in `Shape.Circle(r)`.
        let written_in = self.res.pat_resolutions.get(pat_id);
        let written_in = written_in.and_then(TypeDefId::named_by);
        let is_its_own =
            path.segments.len() == 1 || written_in.as_ref() == union.as_ref().map(Union::def);
        let name = path.segments.last();
        let found = union.as_ref().zip(name).filter(|_| is_its_own);
        let found = found.and_then(|(union, name)| {
            let (index, case) = union.case_named(name.as_str())?;
            Some((vec![(union.def().clone(), index)], case))
        });
        if union.is_none() && args.is_empty() && self.is_record_named(path, &matched.ty) {
            self.pat_cases.insert(pat_id, Vec::new());
            return true;
        }
        let Some((way, mut case)) = found else {
            self.check_inner_pats(args, []);
            if self.should_be_a_case(pat_id, matched) {
                let other = written_in.filter(|_| !is_its_own);
                let message = self.not_a_case(path, args, other.as_ref(), union.as_ref(), matched);
                self.emit_pat(pat_id, message);
            }
            return false;
        };
        if case.name.as_str() == "Failed"
            && let Some((_, facts)) = case.fields.last_mut()
            && let Some(of_a_run) = input.and_then(|it| facts_of_a_failed_run(&matched.ty, it))
        {
            *facts = of_a_run;
        }
        let fields = case.fields.iter().map(|(_, ty)| ty.clone());
        self.check_inner_pats(args, fields.map(|ty| apply_pii(ty, matched.is_labeled)));
        if let Some(message) = self.wrong_count(pat_id, &case, args.len()) {
            // `Rect(w, ` broke off, so nobody knows how many it was going to have.
            if !args.iter().any(|&arg| self.body.pats[arg] == Pat::Missing) {
                self.emit_pat(pat_id, message);
            }
            return false;
        }
        self.pat_cases.insert(pat_id, way);
        true
    }

    /// Whether `path` is the name of the record `ty`, which has no fields: the `Gone` in `Err(Gone)` of a
    /// `Result<void, Gone>`. It takes every value of the type, as its name makes one.
    fn is_record_named(&self, path: &Path, ty: &Ty) -> bool {
        let Ty::Adt(adt) = ty else { return false };
        matches!(&*path.segments, [name] if name.as_str() == adt.def.name())
            && is_empty_record(self.db, ty)
    }

    /// Whether a name that's no case of the matched type is an error of its own: not when its name has
    /// one already, when it's a package's, or when the union lost a case to an error.
    fn should_be_a_case(&self, pat_id: PatId, matched: &Matched) -> bool {
        let is_known = !matches!(
            self.res.pat_resolutions.get(pat_id),
            None | Some(Resolution::Unknown | Resolution::External(_))
        );
        is_known && !self.has_lost_part(&matched.ty)
    }

    /// What's wrong with the pattern of `path` and `args`, which is no case of the matched `union`. `other` is
    /// the union that it's written with, when that's another one.
    fn not_a_case(
        &self,
        path: &Path,
        args: &[PatId],
        other: Option<&TypeDefId>,
        union: Option<&Union>,
        matched: &Matched,
    ) -> Message {
        let whole: Vec<&str> = path.segments.iter().map(Name::as_str).collect();
        let name = whole.last().copied().unwrap_or_default();
        if let Some(message) = word_of_another_language(name) {
            return message;
        }
        let of_a_member = union
            .and_then(|union| self.case_of_a_member(name, union, Written::AsAPattern(args, other)));
        of_a_member.unwrap_or_else(|| {
            // `Other.Circle` on a `Shape`, which has a `Circle` of its own.
            let is_of_both = union.is_some_and(|union| union.case_named(name).is_some());
            let written = if is_of_both {
                whole.join(".")
            } else {
                name.to_owned()
            };
            self.not_a_member(&written, &matched.ty)
        })
    }

    /// Says that `written` is no member and no case of `ty`, with the nearest one.
    pub(super) fn not_a_member(&self, written: &str, ty: &Ty) -> Message {
        self.misspelled_case(written, ty).unwrap_or_else(|| {
            let target = Arg::Ty(written.into());
            let found = Arg::Ty(self.print_ty(ty));
            T012::NotMember { target, found }.into()
        })
    }

    /// Names the case of `ty` that `written` is nearly the name of, if there's one.
    pub(super) fn misspelled_case(&self, written: &str, ty: &Ty) -> Option<Message> {
        let union = Union::of(self.db, ty)?;
        let cases: Vec<Name> = union.cases().map(|case| case.name).collect();
        let near = nearest_name(written, cases.iter().map(Name::as_str))?;
        let near = T012::NotMemberNear {
            target: Arg::Ty(written.into()),
            found: Arg::Ty(self.print_ty(ty)),
            near: Name::new(near),
        };
        Some(near.into())
    }

    /// Says that `name` is a case of a member of `union`, and not of `union` itself (rule 8).
    pub(super) fn case_of_a_member(
        &self,
        name: &str,
        union: &Union,
        written: Written<'_>,
    ) -> Option<Message> {
        let (way, mut case) = self.member_with_case(name, union, written)?;
        let member = way.last()?.def().name().to_owned();
        let right = match written {
            Written::AsAPattern(args, _) => {
                for ((name, _), &arg) in case.fields.iter_mut().zip(args) {
                    if let Pat::Bind(local) = self.body.pats[arg] {
                        *name = self.body.locals[local].name.clone();
                    }
                }
                let reaches_down = case.member.is_some() && !case.holds_nothing(self.db);
                let case = case.as_pattern(self.db, &|ty| self.print_ty(ty));
                if reaches_down {
                    // `User u` reaches through `Account` (rule 7).
                    case
                } else {
                    let around = way.iter().rev();
                    around.fold(case, |inside, union| {
                        format!("{}({inside})", union.def().name())
                    })
                }
            }
            Written::AsAValue => {
                let case = case.as_pattern(self.db, &|ty| self.print_ty(ty));
                format!("{member}.{case}")
            }
        };
        Some(
            T012::CaseOfAMember {
                case: Name::new(name),
                member: Arg::Ty(member.into()),
                found: Arg::Ty(union.def().name().into()),
                right,
            }
            .into(),
        )
    }

    /// The nearest union below `union` with a case `name`, and the unions on the way to it. It's the one that
    /// the case is written with, if there's one.
    fn member_with_case(
        &self,
        name: &str,
        union: &Union,
        written: Written<'_>,
    ) -> Option<(Vec<Union>, Case)> {
        let is_meant = |union: &Union| match written {
            Written::AsAPattern(_, Some(def)) => def == union.def(),
            Written::AsAPattern(_, None) | Written::AsAValue => true,
        };
        let mut seen = vec![union.def().clone()];
        let mut level = vec![(Vec::new(), union.clone())];
        while !level.is_empty() {
            let mut below = Vec::new();
            for (way, union) in level {
                for member in union.cases().filter_map(|case| case.member) {
                    let Some(member) = Union::of(self.db, &member) else {
                        continue;
                    };
                    if seen.contains(member.def()) {
                        continue;
                    }
                    seen.push(member.def().clone());
                    let way: Vec<Union> = way.iter().cloned().chain([member.clone()]).collect();
                    if is_meant(&member)
                        && let Some((_, case)) = member.case_named(name)
                    {
                        return Some((way, case));
                    }
                    below.push((way, member));
                }
            }
            level = below;
        }
        None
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
            case.as_pattern(self.db, &|ty| self.print_ty(ty))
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

/// How the case of a member is written with its union.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Written<'a> {
    /// `TitleError(TooLong(m))`, with the patterns in the case, and the union it's written with already.
    AsAPattern(&'a [PatId], Option<&'a TypeDefId>),
    /// `TitleError.Empty`.
    AsAValue,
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
