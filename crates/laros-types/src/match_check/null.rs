//! The names of a `match` that can't be `null`, because the arms above take every `null` at their place
//! (Language specification → Patterns → Pattern forms, rule 11).

use std::collections::BTreeMap;

use laros_base::Name;
use laros_hir::{Body, LocalId, MatchArm, Pat, PatId};

use crate::decl::{DeclDb, can_have_a_value};
use crate::infer::{BodyTypes, CasesLeft};
use crate::ty::Ty;

use super::lower::Lowering;
use super::pats_in;
use super::walk::{STEPS, cover};

/// The names in `arms` whose type is a `T?`, but which can only be a `T`: the `u` of
/// `Done(null) => …; Done(u) => …`. `matched` is the type of the matched value, and what
/// tests have `left` of it.
///
/// It asks the check of the `match` whether the arm could still match if `null` stood there instead of the name. An
/// arm above that has an error takes nothing.
pub(crate) fn names_behind_a_null(
    db: &dyn DeclDb,
    body: &Body,
    inferred: &BodyTypes,
    (matched, left): (&Ty, &CasesLeft),
    arms: &[MatchArm],
) -> Vec<(PatId, LocalId)> {
    let mut found = Vec::new();
    let may_be_null = |&pat: &PatId| {
        let is_name = matches!(body.pats[pat], Pat::Bind(_));
        is_name && matches!(inferred.pat_ty.get(pat), Some(Ty::Nullable(_)))
    };
    let mut all = arms.iter().flat_map(|arm| pats_in(body, arm.pat));
    if !all.any(|pat| may_be_null(&pat)) || !can_have_a_value(db, matched) {
        return found;
    }
    let mut lowering = Lowering::new(db, body, inferred, arms);
    let matched = lowering.number(matched, left);
    let mut above = Vec::with_capacity(arms.len());
    for arm in arms {
        // Each side of a `|` has a name's own place.
        let mut names: BTreeMap<&Name, Vec<(PatId, LocalId)>> = BTreeMap::new();
        for pat in pats_in(body, arm.pat) {
            if let Pat::Bind(local) = body.pats[pat] {
                let places = names.entry(&body.locals[local].name).or_default();
                places.push((pat, local));
            }
        }
        names.retain(|_, places| places.iter().any(|(pat, _)| may_be_null(pat)));
        for (name, places) in names {
            let Some(with_null) = lowering.shape_with_null(arm.pat, matched, name) else {
                break;
            };
            above.push(with_null);
            let coverage = cover(&lowering.values, matched, &above, STEPS);
            above.pop();
            if coverage.is_ok_and(|it| it.never_match.contains(&above.len())) {
                found.extend(places);
            }
        }
        above.extend(lowering.shape(arm.pat, matched));
    }
    found
}
