//! What an arm of a `match` says of the matched value, as an `is` with its case does: `who.role` behind `Staff =>`
//! (Language specification → Patterns → Pattern forms, rule 11).

use laros_hir::{ExprId, Literal, MatchArm, Pat, PatId};

use crate::cases::Union;
use crate::fits::{apply_pii, without_label};
use crate::packages::{class_of_a_package, is_told_by_javascript};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::cases_left::{NULL, Narrowed, VALUE};
use super::super::narrow::{NarrowEnv, Place};

impl InferCtx<'_> {
    /// What each of the `arms` says of `value`, whose patterns are typed already. They say nothing of a live one
    /// (Expressions → is, rule 7), nor of one whose type isn't known yet.
    pub(super) fn said_by_arms(
        &mut self,
        value: ExprId,
        arms: &[MatchArm],
    ) -> Vec<Vec<(Place, Narrowed)>> {
        let whole = self.in_front_of_test(value);
        let (matched, _) = without_label(whole.ty.behind_null());
        let is_waiting = matches!(matched, Ty::Unknown | Ty::Var(_) | Ty::CatchErr(_));
        let place = NarrowEnv::expr_place(self.body, self.res, value);
        let Some(place) = place.filter(|_| !is_waiting && !matched.is_live()) else {
            return vec![Vec::new(); arms.len()];
        };
        self.note_tested(&place, value);

        // What the arms above leave. Behind a wrong pattern nobody knows, so that no other error follows from it.
        let mut rest = whole.clone();
        let mut is_known = true;
        let said = arms.iter().map(|arm| {
            let mut sides = vec![arm.pat];
            let mut says: Option<Narrowed> = None;
            while let Some(side) = sides.pop() {
                if let Pat::Or(inner) = &self.body.pats[side] {
                    sides.extend(inner.iter().rev());
                    continue;
                }
                let one = self.said_by_side(side, &mut rest, is_known);
                says = Some(match says {
                    Some(says) => {
                        let one = says.or(&one, self.db, &whole.ty);
                        one.unwrap_or_else(|| whole.clone())
                    }
                    None => one,
                });
            }
            let says = says.filter(|says| *says != whole);
            is_known &= says.as_ref().is_none_or(|says| !says.ty.is_unknown());
            says.map(|says| self.says_of(value, says))
                .unwrap_or_default()
        });
        said.collect()
    }

    /// What the pattern `pat`, which has no `|`, says of a value that the arms above leave this `rest` of, if that
    /// `is_known`. It takes from that the case that it takes whole.
    fn said_by_side(&self, pat: PatId, rest: &mut Narrowed, is_known: bool) -> Narrowed {
        let pattern = &self.body.pats[pat];
        let takes_anything =
            |pat: PatId| matches!(self.body.pats[pat], Pat::Wildcard | Pat::Bind(_));
        if takes_anything(pat) {
            return if is_known {
                rest.with(self.db, &[])
            } else {
                Narrowed::UNKNOWN
            };
        }
        let ty = self.types.pat_ty.get(pat).filter(|ty| !ty.is_unknown());
        let may_be_null = matches!(rest.ty, Ty::Nullable(_));
        let (matched, is_labeled) = without_label(rest.ty.behind_null());
        let is_null = *pattern == Pat::Null;
        let mut way = Vec::from_iter(may_be_null.then_some(if is_null { NULL } else { VALUE }));
        let mut takes_all = true;
        if is_told_by_javascript(self.db, &matched) {
            // JavaScript's test finds no case, but a type, and another class can hold for the same value.
            if let Some(class) = ty.filter(|ty| class_of_a_package(self.db, ty).is_some()) {
                return Narrowed::to(apply_pii(class.clone(), is_labeled));
            }
            takes_all = is_null;
        } else if let Some(ty) = ty {
            let cases = self.types.pat_cases.get(&pat).into_iter().flatten();
            way.extend(cases.map(|(_, case)| case));
            if let Pat::Lit(literal) = pattern {
                let case = if let Literal::String(text) = literal {
                    Union::of(self.db, ty).and_then(|union| union.case_of_text(text))
                } else {
                    None
                };
                takes_all = case.is_some();
                way.extend(case);
            }
            takes_all &= pattern.inside().iter().all(|&inner| takes_anything(inner));
        } else {
            return Narrowed::UNKNOWN;
        }
        let says = rest.with(self.db, &way);
        let (ty, _) = without_label(&rest.ty);
        if takes_all && let Some(left) = rest.left.without(self.db, &ty, &way) {
            rest.left = left;
        }
        says
    }
}
