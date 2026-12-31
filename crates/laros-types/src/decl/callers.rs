//! Who may call a function that a request reaches: an exposed one, or a raw route (Language specification →
//! Effects and contexts → requires, rule 1).

use laros_base::Name;
use laros_diagnostics::{Anchor, Diagnostic, ItemPart, messages::T031};
use laros_hir::{ClauseTypes, Item, METHODS, is_attribute};

use crate::ty::{Ty, print_ty};

use super::provided::Provided;
use super::signature::FnSig;
use super::written::at_type;
use super::{DeclDb, Runs};

/// Whether a request reaches the function `item` by itself: an exposed one, or a raw route.
pub(crate) fn is_reached_by_a_request(item: &Item, runs: Runs) -> bool {
    let is_method = |it: &Name| METHODS.contains(&it.as_str());
    runs == Runs::Exposed || runs == Runs::Server && item.attrs.iter().any(is_method)
}

/// Checks that the function `item` says one thing about who may call it, if a request reaches it.
pub(super) fn check_callers(
    db: &dyn DeclDb,
    item: &Item,
    function: &FnSig,
    out: &mut Vec<Diagnostic>,
) {
    let Some(name) = item.key.name.ident() else {
        return;
    };
    if !is_reached_by_a_request(item, function.runs) {
        return;
    }
    // One that Laros doesn't have, like `@pubic` or `@Authorize`, was meant to say it, and has an error of its own.
    let is_public = item.attrs.iter().any(|it| it.as_str() == "public");
    let is_said = is_public || !item.attrs.iter().all(is_attribute);
    // So has a `requires` with a name that nothing declares.
    let gives = |required: &Ty| {
        let Ty::Adt(it) = required else { return None };
        Provided::of(db, &it.def)
    };
    let lets_everyone_in = |required: &Ty| gives(required) == Some(Provided::Always);
    if !is_said && function.requires.iter().all(lets_everyone_in) {
        let error = T031::NotSaid {
            function: name.as_str(),
        };
        let at = Anchor::Item {
            item: item.key.clone(),
            part: ItemPart::Name,
        };
        out.push(Diagnostic::new(error, at));
    }
    let body = db.signature_body(&item.key);
    let written = body.signature_types.clauses.iter();
    let written = written.flat_map(|clause| match clause {
        ClauseTypes::Requires(types) => types.as_slice(),
        ClauseTypes::Uses(_) | ClauseTypes::Reports(_) | ClauseTypes::Where(_) => &[],
    });
    let mut required = function.requires.iter().zip(written);
    let turns_away = required.find(|(it, _)| gives(it) == Some(Provided::OrRefusal));
    if let (true, Some((value, &written))) = (is_public, turns_away) {
        let error = T031::Both {
            function: name.as_str(),
            value: &*print_ty(value),
        };
        out.push(at_type(&item.key, error.into(), written));
    }
}
