//! Whether some value fits two members of a union, so that nothing says which case it goes into (Language
//! specification → Types → What can be a member, rule 1; Generic unions, rule 3).

use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::iter::successors;

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::messages::T034;
use laros_diagnostics::{Arg, Message};

use crate::fits::{FitResult, FitSite, fits};
use crate::ty::{Ty, print_ty};

use super::DeclDb;
use super::type_decl::TypeDeclKind;

/// How many unions are opened inside themselves, all counted together. Generic ones can hold each other with ever bigger
/// type arguments, without an end.
const MOST_OPENED_AGAIN: u32 = 16;

/// `ty` and the types that are known to fit it: what's behind a label, and the members of a union, as deep as they go.
pub(super) fn all_that_fit(db: &dyn DeclDb, ty: &Ty) -> Vec<Ty> {
    let mut all = vec![ty.clone()];
    let mut seen = BTreeSet::from([ty.clone()]);
    // By type, the one that it's in. The first is in none.
    let mut is_in = vec![None];
    let mut opened_again = 0;
    let mut next = 0;
    while let Some(ty) = all.get(next).cloned() {
        let within = if let Ty::Pii(inner) = &ty {
            vec![(**inner).clone()]
        } else if let Ty::Adt(union) = &ty {
            let mut around = successors(is_in[next], |at| is_in[*at]);
            let is_same = |at| matches!(&all[at], Ty::Adt(other) if other.def == union.def);
            opened_again += u32::from(around.any(is_same));
            let is_opened = opened_again <= MOST_OPENED_AGAIN;
            let members = is_opened.then(|| members_of_union(db, union)).flatten();
            let members = members.into_iter().flatten();
            members.map(|(_, member)| member).collect()
        } else {
            Vec::new()
        };
        for ty in within {
            if seen.insert(ty.clone()) {
                all.push(ty);
                is_in.push(Some(next));
            }
        }
        next += 1;
    }
    all
}

/// The members of `union` that are types, if it's a union of a project: each as it's declared, and with the union's
/// type arguments in it.
fn members_of_union(db: &dyn DeclDb, union: &crate::ty::AdtTy) -> Option<Vec<(Ty, Ty)>> {
    let key = union.def.key().filter(|key| key.kind == ItemKind::Union)?;
    let decl = db.type_decl(key)?;
    let TypeDeclKind::Union { members, .. } = &decl.kind else {
        return None;
    };
    let types = members.iter().filter_map(|member| member.kind.ty());
    let with_args = types.map(|ty| (ty.clone(), ty.subst_params(&union.args)));
    Some(with_args.collect())
}

/// The type of a value that fits both `x` and `y`, where `x` or `y` is that type. A type that nobody knows says
/// nothing. What fits a union fits one of its members, and [`all_that_fit`] has those too.
pub(super) fn fits_the_other<'t>(db: &dyn DeclDb, x: &'t Ty, y: &'t Ty) -> Option<&'t Ty> {
    let is_a_union = |key: &ItemKey| key.kind == ItemKind::Union;
    let is_union = |ty: &Ty| matches!(ty, Ty::Adt(adt) if adt.def.key().is_some_and(is_a_union));
    let goes_in = |from: &Ty, to: &Ty| {
        if is_union(to) {
            return from == to && !to.contains_unknown();
        }
        let fit = fits(db, from, to, FitSite::Normal);
        fit.is_ok() && fit != FitResult::Unknown
    };
    if goes_in(x, y) {
        Some(x)
    } else {
        goes_in(y, x).then_some(y)
    }
}

/// The error of the generic union `ty` whose type arguments make two members of it overlap. None while one of them is
/// still a type parameter, and where the members overlap whatever stands for it: the declaration has that error.
pub(crate) fn overlap_in_generic(db: &dyn DeclDb, ty: &Ty) -> Option<Message> {
    let Ty::Adt(union) = ty else { return None };
    if union.args.is_empty() || ty.contains_param() || ty.contains_unknown() || ty.contains_var() {
        return None;
    }
    let members = members_of_union(db, union)?;
    let printed = |ty: &Ty| Arg::Ty(print_ty(ty));
    members
        .iter()
        .enumerate()
        .find_map(|(at, (declared, second))| {
            let found = OnceCell::new();
            for (earlier, first) in &members[..at] {
                if !declared.contains_param() && !earlier.contains_param() {
                    continue;
                }
                if first == second {
                    let (union, member) = (printed(ty), printed(first));
                    let found = member.clone();
                    return Some(
                        T034::TwoAlike {
                            union,
                            member,
                            found,
                        }
                        .into(),
                    );
                }
                let of_second = all_that_fit(db, second);
                for x in all_that_fit(db, first) {
                    if let Some(value) = of_second.iter().find_map(|y| fits_the_other(db, &x, y)) {
                        let _ = found.set(printed(value));
                        break;
                    }
                }
                if let Some(value) = found.get() {
                    let message = T034::FitsBoth {
                        ty: value.clone(),
                        union: printed(ty),
                        first: printed(first),
                        second: printed(second),
                    };
                    return Some(message.into());
                }
            }
            None
        })
}
