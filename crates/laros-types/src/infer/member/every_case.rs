//! A field that every case of a union has, which can be read without a test: `who.name`, or `event.id` of a package's
//! event (Language specification → Types → A field that every case has).

use std::collections::BTreeSet;

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T014;
use laros_hir::{Expr, ExprId};

use crate::cases::Union;
use crate::decl::UnionMemberKind;
use crate::fits::apply_pii;
use crate::library::{is_written_with_braces, members_of};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::cases_left::CasesLeft;
use super::super::result::{FieldStands, MemberRef};
use super::{Member, holder_of, written_path};

/// How many unions may be inside of one. A generic union that holds itself has no end.
const MOST_UNIONS: usize = 1_000;

/// What the cases of a union have by one name.
#[derive(Default)]
pub(super) struct InCases {
    /// The first case with a field of that name, and the first one where its type differs in more than a `?`.
    has: Option<(Name, Ty)>,
    other: Option<(Name, Ty)>,
    /// The first case without one.
    none: Option<Name>,
    /// Whether a case has something else by that name: a method, or a fact of the library like `length`.
    is_no_field: bool,
    may_be_null: bool,
    stands: Option<FieldStands>,
    /// Whether an error in a declaration leaves it open.
    pub(super) is_open: bool,
    /// The unions that were asked, with their cases that are left. They share their members, so many ways lead to one.
    asked: BTreeSet<(Ty, CasesLeft)>,
}

impl InCases {
    /// Whether one of the cases has something by that name.
    pub(super) const fn is_in_some(&self) -> bool {
        self.has.is_some() || self.is_no_field
    }

    /// The field `name` of the union `ty`, if each of its cases has it.
    pub(super) fn as_member(&self, ty: &Ty, name: &Name) -> Option<Member> {
        let (Ty::Adt(union), Some((stands, ty))) = (ty, self.field()) else {
            return None;
        };
        let member = MemberRef::FieldOfEveryCase {
            union_def: union.def.clone(),
            name: name.clone(),
            stands,
        };
        Some(Member::Value { member, ty })
    }

    /// Where the field stands and its type, if each case has it.
    fn field(&self) -> Option<(FieldStands, Ty)> {
        if self.is_open || self.is_no_field || self.none.is_some() || self.other.is_some() {
            return None;
        }
        let ty = self.has.as_ref()?.1.behind_null().clone();
        let ty = if self.may_be_null {
            Ty::nullable(ty)
        } else {
            ty
        };
        Some((self.stands?, ty))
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
        self.may_be_null |= matches!(ty, Ty::Nullable(_));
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

    /// Asks each case that's `left` of a `ty`. One that's a union itself has what its own cases have.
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
        cases.is_open |= cases.asked.len() > MOST_UNIONS || self.has_lost_part(ty);
        if cases.is_open {
            return;
        }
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
                    let (stands, ty) = of_all.field().unzip();
                    cases.note(ty, stands.unwrap_or(FieldStands::ByTag), case);
                }
                continue;
            }
            let ty = match &member.kind {
                UnionMemberKind::NewCase { fields, .. } => {
                    let field = fields.iter().find(|field| field.name == *name);
                    let ty = field.map(|field| field.ty.subst_params(union.args()));
                    let ty = ty.map(|ty| apply_pii(ty, is_pii));
                    cases.note(ty, FieldStands::InCase, case);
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
            if let Some(Member::Value { member, ty }) = own
                && matches!(&member, MemberRef::Field { owner, .. } if is_written_with_braces(owner))
            {
                cases.note(Some(ty), FieldStands::InValue, case);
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
    }

    /// Says at `expr_id` why the union `ty` that `base` is has no `name`, though one of its `cases` has.
    pub(super) fn report_in_cases(
        &mut self,
        expr_id: ExprId,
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
                self.emit_expr(expr_id, error);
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
                self.emit_expr(expr_id, error);
            }
            _ => self.emit_expr(expr_id, T014::FieldNotOnUnion { r#type, name }),
        }
    }

    /// Reports that the `step` of a target is a field of every case, which can only be read.
    pub(in crate::infer) fn emit_change_in_every_case(&mut self, step: ExprId) {
        let Expr::Field { base, name, .. } = &self.body.exprs[step] else {
            return;
        };
        let ty = self.types.expr_ty.get(*base).cloned();
        let ty = self.unifier.resolve_deep(&ty.unwrap_or(Ty::Unknown));
        let r#type = Arg::Ty(self.print_ty(holder_of(ty.behind_null()).0));
        let name = name.clone();
        self.emit_expr(step, T014::FieldNotOnUnion { r#type, name });
    }
}
