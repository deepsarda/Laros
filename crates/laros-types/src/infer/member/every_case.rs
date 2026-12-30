//! A field that every case of a union has, which can be read, copied with `.with(…)` and assigned without a test:
//! `who.name`, or `event.id` of a package's event (Language specification → Types → A field that every case has).

use std::collections::BTreeSet;

use laros_base::Name;
use laros_diagnostics::messages::T014;
use laros_diagnostics::{Arg, BodyNode};
use laros_hir::ExprId;

use crate::cases::Union;
use crate::decl::UnionMemberKind;
use crate::fits::{MOST_AROUND, MOST_TYPES, apply_pii};
use crate::library::{is_written_with_braces, members_of};
use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;
use super::super::assign::StepUse;
use super::super::cases_left::CasesLeft;
use super::super::result::{FieldStands, MemberRef};
use super::{Member, holder_of, written_path};

/// What `.with(…)` gives in each case: that same case.
const COPY: Ty = Ty::SelfTy;

/// What the cases of a union have by one name.
#[derive(Default)]
pub(in crate::infer) struct InCases {
    /// The first case with a field of that name, and the first one where its type differs in more than a `?`.
    has: Option<(Name, Ty)>,
    other: Option<(Name, Ty)>,
    /// The first case without one.
    none: Option<Name>,
    /// Whether a case has something else by that name: a method, or a fact of the library like `length`.
    is_no_field: bool,
    may_be_null: bool,
    /// Whether it's never `null` in one of the cases, so code can't set it to that.
    refuses_null: bool,
    /// The fields of the first case, where the cases are asked for `.with(…)`.
    fields: Vec<Name>,
    stands: Option<FieldStands>,
    /// Whether an error in a declaration leaves it open.
    pub(in crate::infer) is_open: bool,
    /// The unions that were asked, with their cases that are left. They share their members, so many ways lead to one.
    asked: BTreeSet<(Ty, CasesLeft)>,
    /// The unions around the one that's being asked.
    around: Vec<TypeDefId>,
}

impl InCases {
    /// Whether one of the cases has something by that name.
    pub(in crate::infer) const fn is_in_some(&self) -> bool {
        self.has.is_some() || self.is_no_field
    }

    /// Where the member stands and its type, if each case has it. Code can't set it to all that it may be: `null` only
    /// goes where each of them takes it.
    pub(super) fn member(&self, is_set: bool) -> Option<(FieldStands, Ty)> {
        if self.is_open || self.is_no_field || self.none.is_some() || self.other.is_some() {
            return None;
        }
        let ty = self.has.as_ref()?.1.behind_null().clone();
        let ty = if self.may_be_null && !(is_set && self.refuses_null) {
            Ty::nullable(ty)
        } else {
            ty
        };
        Some((self.stands?, ty))
    }

    /// Notes that the next case has a `.with(…)`, which takes its `fields`.
    fn note_copy<'n>(
        &mut self,
        fields: impl Iterator<Item = &'n Name>,
        stands: FieldStands,
        case: impl FnOnce() -> Name,
    ) {
        if self.has.is_none() {
            self.fields = fields.cloned().collect();
        }
        self.note(Some(COPY), stands, case);
    }

    /// Notes what the next case has: a field of the type `ty`, or none.
    fn note(&mut self, ty: Option<Ty>, stands: FieldStands, case: impl FnOnce() -> Name) {
        let Some(ty) = ty else {
            self.none.get_or_insert_with(case);
            return;
        };
        let is_as_before = self.stands.is_none_or(|before| before == stands);
        self.stands = Some(if is_as_before {
            stands
        } else {
            FieldStands::ByTag
        });
        self.is_open |= ty.contains_unknown();
        let is_nullable = matches!(ty, Ty::Nullable(_));
        self.may_be_null |= is_nullable;
        self.refuses_null |= !is_nullable;
        if let Some((_, first)) = &self.has {
            if self.other.is_none() && first.behind_null() != ty.behind_null() {
                self.other = Some((case(), ty));
            }
        } else {
            self.has = Some((case(), ty));
        }
    }
}

impl InferCtx<'_> {
    /// The member `name` of the union `ty`, if each of its `cases` that are `left` has it. The `step` reads, sets or
    /// calls it.
    pub(super) fn member_of_every_case(
        &self,
        step: ExprId,
        (ty, left): (&Ty, &CasesLeft),
        (name, is_pii): (&Name, bool),
        cases: &InCases,
    ) -> Option<Member> {
        let Ty::Adt(union) = ty else {
            return None;
        };
        let union_def = union.def.clone();
        let is_set = self.target_steps.get(&step) == Some(&StepUse::Set);
        let (stands, of_member) = cases.member(is_set)?;
        if of_member == COPY {
            let fields = cases.fields.iter().filter_map(|name| {
                let field = self.in_every_case(ty, left, name, false);
                Some((name.clone(), field.member(true)?.1))
            });
            return Some(Member::With {
                member: MemberRef::WithOfEveryCase { union_def, stands },
                ty: apply_pii(ty.clone(), is_pii),
                fields: fields.collect(),
            });
        }
        let name = name.clone();
        let member = MemberRef::FieldOfEveryCase {
            union_def,
            name,
            stands,
        };
        let ty = of_member;
        Some(Member::Value { member, ty })
    }

    /// What the cases of `base` have by the `name`, a value of the type `ty`, as far as the tests in front of it have
    /// left them.
    pub(in crate::infer) fn in_cases_left(&self, base: ExprId, ty: &Ty, name: &Name) -> InCases {
        let left = self.left_of(base, ty);
        self.in_every_case(holder_of(ty).0, &left, name, false)
    }

    /// What the cases that are `left` of a `ty` have by the `name`, where the value may stand behind a `Pii`. Nothing,
    /// if it's no union.
    pub(super) fn in_every_case(
        &self,
        ty: &Ty,
        left: &CasesLeft,
        name: &Name,
        is_pii: bool,
    ) -> InCases {
        let mut cases = InCases::default();
        self.ask_cases((ty, left), name, is_pii, &mut cases);
        cases
    }

    /// Asks each case that's `left` of a `ty`. One that's a union itself has what its own cases have, and a generic one
    /// that holds itself has the same further inside.
    fn ask_cases(
        &self,
        (ty, left): (&Ty, &CasesLeft),
        name: &Name,
        is_pii: bool,
        cases: &mut InCases,
    ) {
        let union = Union::of(self.db, ty);
        let Some(union) = union.filter(|_| cases.asked.insert((ty.clone(), left.clone()))) else {
            return;
        };
        cases.is_open |= cases.asked.len() > MOST_TYPES || self.has_lost_part(ty);
        let times = cases.around.iter().filter(|it| *it == union.def()).count();
        if cases.is_open || times >= MOST_AROUND {
            return;
        }
        cases.around.push(union.def().clone());
        let is_copy = name.as_str() == "with" && !ty.is_live();
        for (index, member) in union.declared().iter().enumerate() {
            let Some(left_inside) = left.at(&[index]) else {
                continue;
            };
            let case = || match &member.kind {
                UnionMemberKind::NewCase { name, .. }
                | UnionMemberKind::TaggedObject { name, .. } => name.clone(),
                UnionMemberKind::TypeCase { ty } => {
                    Name::new(&self.print_ty(&ty.subst_params(union.args())))
                }
            };
            if union.is_for_the_rest(member) {
                // It has what all the listed ones have, so it says nothing new unless a test has ruled some of them out.
                if *left != CasesLeft::All {
                    let of_all = self.in_every_case(ty, &CasesLeft::All, name, is_pii);
                    let (stands, ty) = of_all.member(false).unzip();
                    cases.note(ty, stands.unwrap_or(FieldStands::ByTag), case);
                }
                continue;
            }
            let ty = match &member.kind {
                UnionMemberKind::NewCase { fields, .. } => {
                    let field = fields.iter().find(|field| field.name == *name);
                    let ty = field.map(|field| field.ty.subst_params(union.args()));
                    let ty = ty.map(|ty| apply_pii(ty, is_pii));
                    if is_copy && ty.is_none() {
                        let fields = fields.iter().map(|field| &field.name);
                        cases.note_copy(fields, FieldStands::InCase, case);
                    } else {
                        cases.note(ty, FieldStands::InCase, case);
                    }
                    continue;
                }
                UnionMemberKind::TypeCase { ty } | UnionMemberKind::TaggedObject { ty, .. } => {
                    ty.subst_params(union.args())
                }
            };
            let (value, is_labeled) = holder_of(&ty);
            let is_pii = is_pii || is_labeled;
            let own = members_of(value).and_then(|(def, args)| {
                self.declared_member(&def, args, &CasesLeft::All, name, is_pii)
            });
            if let Some(Member::Value { member, ty }) = &own
                && matches!(member, MemberRef::Field { owner, .. } if is_written_with_braces(owner))
            {
                cases.note(Some(ty.clone()), FieldStands::InValue, case);
            } else if let Some(Member::With { fields, .. }) = &own {
                let fields = fields.iter().map(|(name, _)| name);
                cases.note_copy(fields, FieldStands::InValue, case);
            } else if self.has_own_member(value, &CasesLeft::All, name) {
                cases.is_no_field = true;
            } else if Union::of(self.db, value).is_some() {
                laros_base::maybe_grow(|| {
                    self.ask_cases((value, left_inside), name, is_pii, cases);
                });
                cases.stands = Some(FieldStands::ByTag);
            } else {
                cases.is_open |= value.is_unknown() || self.has_lost_part(value);
                cases.note(None, FieldStands::InValue, case);
            }
        }
        cases.around.pop();
    }

    /// Says at `node` why the union `ty` that `base` is has no `name`, though one of its `cases` has.
    pub(in crate::infer) fn report_in_cases(
        &mut self,
        node: BodyNode,
        base: ExprId,
        ty: &Ty,
        name: &Name,
        cases: InCases,
    ) {
        let (name, r#type) = (name.clone(), Arg::Ty(self.print_ty(ty)));
        // A test counts for a name. The value of a call has to get one first.
        let value = written_path(self.body, base).unwrap_or_else(|| "value".to_owned());
        let has = cases.has.filter(|_| !cases.is_no_field);
        match (has, cases.none, cases.other) {
            (Some((case, _)), Some(none), _) => {
                let error = T014::FieldNotInEachCase {
                    r#type,
                    name,
                    none,
                    value,
                    case,
                };
                self.emit_at_node(node, error);
            }
            (Some((case, first)), None, Some((other, second))) => {
                let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                let error = T014::FieldOfTwoTypes {
                    r#type,
                    name,
                    first,
                    case,
                    second,
                    other,
                    value,
                };
                self.emit_at_node(node, error);
            }
            _ => self.emit_at_node(node, T014::FieldNotOnUnion { r#type, name }),
        }
    }
}
