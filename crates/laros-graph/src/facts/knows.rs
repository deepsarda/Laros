//! What the clauses of a function say, whatever its block does with the values: how it learns who its visitor is, and
//! what its caller has to have (Compiler → 13. The fact engine → Who is signed in: Knows, visitors and the zone; Needs,
//! and what covers a call).

use std::collections::BTreeSet;

use laros_base::{ItemKey, ItemKind};
use laros_types::{DeclDb, ItemSignatureKind, Provided, Ty, TypeDefId};

use crate::body_graph::{ItemGraph, Named, NodeKind, ValueNode};

use super::{Elem, ElemSet, Knowing, Need};

/// Which clauses to go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Clauses {
    /// `requires` alone, so each value is there for sure.
    Requires,
    /// `uses` too.
    All,
}

/// What `item` knows by its clauses. `reads_a_cookie` says it of a provider's own block.
pub(super) fn known_by_clauses(
    db: &dyn DeclDb,
    item: &ItemKey,
    reads_a_cookie: &dyn Fn(&ItemKey) -> bool,
) -> ElemSet<Knowing> {
    let signature = db.signature(item);
    let (requires, uses) = signature.requires_and_uses();
    if requires.is_empty() && uses.is_empty() {
        return ElemSet::default();
    }
    let signed_in = db.signed_in();
    let identity = signed_in.identity.as_ref().and_then(def_of);
    let mut known = Vec::new();
    for value in come_with(db, requires.iter().chain(uses), Clauses::All) {
        let is_identity = identity == Some(&value);
        if is_identity {
            known.push(Knowing::Session);
        }
        if is_identity || db.provider_of(&value).is_some_and(|it| reads_a_cookie(&it)) {
            known.push(Knowing::CookieVia(value.clone()));
        }
        if signed_in.for_a_guest(&Ty::adt(value.clone(), [])).is_some() {
            known.push(Knowing::Identity(value));
        }
    }
    let known = known.into_iter();
    known.map(|it| (Elem::Own(it), false)).collect()
}

/// The values that the function `item` requires, and that turn a caller away who has none.
pub(super) fn needed_by_clauses(db: &dyn DeclDb, item: &ItemKey) -> ElemSet<Need> {
    let signature = db.signature(item);
    let ItemSignatureKind::Function(function) = &signature.kind else {
        return ElemSet::default();
    };
    let required = function.requires.iter().filter_map(def_of);
    let needed = required.filter(|value| db.provided(value) == Some(Provided::OrRefusal));
    needed
        .map(|value| (Elem::Own(Need::Provider(value.clone())), false))
        .collect()
}

/// The types of `values`, and of everything that their providers name in these `clauses`, through any chain: where
/// there's an `Admin`, there's the `Viewer` that its provider requires.
pub(crate) fn come_with<'a>(
    db: &dyn DeclDb,
    values: impl IntoIterator<Item = &'a Ty>,
    clauses: Clauses,
) -> BTreeSet<TypeDefId> {
    let mut found = BTreeSet::new();
    let mut waiting: Vec<TypeDefId> = values.into_iter().filter_map(def_of).cloned().collect();
    while let Some(value) = waiting.pop() {
        if found.contains(&value) {
            continue;
        }
        if let Some(provider) = db.provider_of(&value) {
            let signature = db.signature(&provider);
            let (requires, uses) = signature.requires_and_uses();
            waiting.extend(requires.iter().filter_map(def_of).cloned());
            if clauses == Clauses::All {
                waiting.extend(uses.iter().filter_map(def_of).cloned());
            }
        }
        found.insert(value);
    }
    found
}

/// The type of a value in a clause, which stands behind its `?`.
pub(crate) fn def_of(ty: &Ty) -> Option<&TypeDefId> {
    if let Ty::Adt(value) = ty.behind_null() {
        Some(&value.def)
    } else {
        None
    }
}

/// Whether the function that `graph` is of names a cookie: `cartId.value`. Only a provider and a raw route may.
#[must_use]
pub fn reads_a_cookie(graph: &ItemGraph) -> bool {
    let mut nodes = graph.bodies.iter().flat_map(|body| &body.nodes);
    nodes.any(|node| {
        matches!(
            &node.kind,
            NodeKind::Value(ValueNode::Named(Named::Item(item))) if item.kind == ItemKind::Cookie
        )
    })
}
