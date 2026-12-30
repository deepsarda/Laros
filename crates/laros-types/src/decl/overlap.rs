//! Whether some value fits two members of a union, so that nothing says which case it goes into (Language
//! specification → Types → What can be a member, rule 1; Generic unions, rule 3).

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use laros_base::ItemKind;
use laros_diagnostics::messages::T034;
use laros_diagnostics::{Arg, Message};

use crate::fits::{FitResult, FitSite, fits};
use crate::ty::{Ty, print_ty};

use super::DeclDb;
use super::type_decl::TypeDeclKind;

/// How often one declaration's members are opened, with other type arguments each time.
const MOST_OF_ONE_UNION: u32 = 16;

/// `ty` and the types that are known to fit it: what's behind a label, and the members of a union, as deep as they go.
pub(super) fn all_that_fit(db: &dyn DeclDb, ty: &Ty) -> Vec<Ty> {
    let mut all = vec![ty.clone()];
    let mut seen = BTreeSet::from([ty.clone()]);
    // A generic union may hold itself with ever bigger type arguments, so each is opened a few times only.
    let mut opened = BTreeMap::new();
    let mut next = 0;
    while let Some(ty) = all.get(next).cloned() {
        next += 1;
        let within = if let Ty::Pii(inner) = &ty {
            vec![(**inner).clone()]
        } else if let Ty::Adt(union) = &ty {
            let times = opened.entry(union.def.clone()).or_insert(0);
            *times += 1;
            let members = (*times <= MOST_OF_ONE_UNION).then(|| members_of_union(db, union));
            let members = members.flatten().into_iter().flatten();
            members.map(|(_, member)| member).collect()
        } else {
            Vec::new()
        };
        for ty in within {
            if seen.insert(ty.clone()) {
                all.push(ty);
            }
        }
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
/// nothing.
pub(super) fn fits_the_other<'t>(db: &dyn DeclDb, x: &'t Ty, y: &'t Ty) -> Option<&'t Ty> {
    let goes_in = |from: &Ty, to: &Ty| {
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
