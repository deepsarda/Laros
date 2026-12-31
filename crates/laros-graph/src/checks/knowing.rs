//! Providers that learn who is signed in without saying so (Language specification → Effects and contexts → Provided
//! values, rules 2 and 3; The graph → Facts → Knows).

use laros_base::ItemKey;
use laros_diagnostics::Diagnostic;
use laros_diagnostics::messages::A003;
use laros_hir::Item;
use laros_types::decl::{clause_with, is_marked, without_failure};
use laros_types::{DeclDb, ItemSignatureKind, Provided, TypeDefId};

use crate::facts::{Elem, Knowing, def_of};

use super::App;
use super::providers::{NeedOfACall, at_call, calls, name_of};

/// The errors of the calls by which the `@provides` function `item` learns who is signed in, and none of its clauses says
/// so. One that's in `needs`, whose tests are left out already, has its error, unless it calls another provider: then this error is the right one, and
/// the call is taken out of `needs`.
#[must_use]
pub fn known_through_calls(
    app: &App<'_>,
    item: &Item,
    needs: &mut Vec<NeedOfACall>,
) -> Vec<Diagnostic> {
    if !is_marked(item, "provides") {
        return Vec::new();
    }
    let signed_in = app.db.signed_in();
    let identity = signed_in.identity.as_ref().and_then(def_of);
    let known = (app.known)(&item.key);
    let own = &known.facts.written.knows;
    let errors = calls(&known).filter_map(|call| {
        let learned = call.facts.knows.iter().filter_map(|(knowing, _)| {
            let is_new = own.via_unknown(knowing).is_none();
            if let Elem::Own(Knowing::Identity(value)) = knowing {
                is_new.then_some(value)
            } else {
                None
            }
        });
        // The one of `@identity` lets the most people in.
        let learned = learned.min_by_key(|value| identity != Some(*value))?;
        let provided = provided_by(app.db, call.callee);
        if provided.is_some() {
            needs.retain(|need| need.node != call.node);
        } else if needs.iter().any(|need| need.node == call.node) {
            return None;
        }
        let signature = app.db.signature_body(&item.key);
        let value = provided.as_ref().unwrap_or(learned).name();
        let error = A003::Provider {
            function: name_of(&item.key),
            callee: name_of(call.callee),
            requires: clause_with(&signature, "requires", value),
            uses: clause_with(&signature, "uses", &format!("{value}?")),
            value,
        };
        Some(at_call(&item.key, call.expr, error.into()))
    });
    errors.collect()
}

/// The type whose value `function` provides, if it's a provider that can turn a caller away.
fn provided_by(db: &dyn DeclDb, function: &ItemKey) -> Option<TypeDefId> {
    let signature = db.signature(function);
    let ItemSignatureKind::Function(it) = &signature.kind else {
        return None;
    };
    let value = def_of(without_failure(&it.return_ty))?;
    let turns_away = db.provided(value) == Some(Provided::OrRefusal);
    (turns_away && db.provider_of(value).as_ref() == Some(function)).then(|| value.clone())
}

/// The errors of the calls in the `@identity` function `item` of a function that names a provided value.
#[must_use]
pub fn clauses_behind_identity(app: &App<'_>, item: &Item) -> Vec<Diagnostic> {
    // First, so that no other declaration depends on who is signed in.
    if !is_marked(item, "identity") {
        return Vec::new();
    }
    let signed_in = app.db.signed_in();
    let Some(viewer) = signed_in.identity.as_ref().and_then(def_of) else {
        return Vec::new();
    };
    let known = (app.known)(&item.key);
    let errors = calls(&known).filter_map(|call| {
        let signature = app.db.signature(call.callee);
        let (requires, uses) = signature.requires_and_uses();
        let error = A003::Identity {
            function: name_of(&item.key),
            callee: name_of(call.callee),
            value: requires.iter().chain(uses).find_map(def_of)?.name(),
            viewer: viewer.name(),
        };
        Some(at_call(&item.key, call.expr, error.into()))
    });
    errors.collect()
}
