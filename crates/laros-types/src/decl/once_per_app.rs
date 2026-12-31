//! What an app may have only once: its session, the function that says who is signed in, a provider for each type and
//! a tag for each name (Language specification → Declarations → Other declarations, rules 1 and 2; Effects and
//! contexts → Provided values, rules 2 and 7).

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{Anchor, Arg, Diagnostic, ItemPart, Message, messages::T046};
use laros_hir::Item;

use crate::ty::{Ty, TypeDefId};

use super::provided::{Clauses, ForAGuest, Given, Provided, SignedIn, is_marked, provided_by};
use super::{DeclDb, ItemSignatureKind};

/// One thing that an app may have only once.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Once {
    Session,
    Identity,
    Provider(TypeDefId),
    Tag(Name),
}

/// What the server files of a project declare, as far as an app may have it only once.
///
/// Of two that differ neither counts, so what else is wrong never depends on the names of the files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OncePerApp {
    /// The first of each.
    first: BTreeMap<Once, ItemKey>,
    /// What the provider of each type gives.
    providers: BTreeMap<TypeDefId, Provided>,
    /// Whether there's one whose type isn't known.
    has_unknown_provider: bool,
    /// What each provider names in its clauses, in the order in which they're written.
    pub(super) clauses: Vec<Clauses>,
    /// Who is signed in, without what follows from the clauses.
    signed_in: SignedIn,
    /// The error at each further one.
    pub repeated: Vec<Diagnostic>,
}

impl OncePerApp {
    /// What the app's provider of `def` gives, or `None` if it has none.
    #[must_use]
    pub fn provided(&self, def: &TypeDefId) -> Option<Provided> {
        let unknown = self.has_unknown_provider.then_some(Provided::Unknown);
        self.providers.get(def).copied().or(unknown)
    }

    /// The app's provider of `def`, the first one if it has two.
    #[must_use]
    pub fn provider_of(&self, def: &TypeDefId) -> Option<&ItemKey> {
        self.first.get(&Once::Provider(def.clone()))
    }

    /// Who is signed in, and which provided values depend on it.
    #[must_use]
    pub fn signed_in(&self) -> SignedIn {
        let mut signed_in = self.signed_in.clone();
        signed_in.follow(&self.clauses);
        signed_in
    }

    /// Takes in the declaration `item` of a server file. Reads the signature of a session and of a provider alone.
    pub fn add(&mut self, db: &dyn DeclDb, item: &Item) {
        let key = &item.key;
        if key.kind == ItemKind::Session {
            if let ItemSignatureKind::Session { ty } = &db.signature(key).kind {
                agree(&mut self.signed_in.session, ty.clone());
            }
            self.count(Once::Session, key);
        } else if let (ItemKind::Tag, Some(name)) = (key.kind, key.name.ident()) {
            self.count(Once::Tag(name.clone()), key);
        } else if let Some(given) = provided_by(db, item) {
            self.has_unknown_provider |= matches!(given, Given::Unknown);
            let def = if let Given::Value(def, provided) = given {
                let of_type = self.providers.entry(def.clone()).or_insert(provided);
                if *of_type != provided {
                    *of_type = Provided::Unknown;
                }
                let signature = db.signature(key);
                let (requires, uses) = signature.requires_and_uses();
                self.clauses.push(Clauses {
                    provider: key.clone(),
                    of: def.clone(),
                    requires: requires.to_vec(),
                    uses: uses.to_vec(),
                });
                Some(def)
            } else {
                None
            };
            let is_identity = is_marked(item, "identity");
            if let (true, Some(def)) = (is_identity, &def) {
                agree(&mut self.signed_in.identity, Ty::adt(def.clone(), []));
                let for_a_guest = &mut self.signed_in.for_a_guest;
                for_a_guest.insert(def.clone(), ForAGuest::Null);
            }
            // A second `@identity` is often of the same type too, and one error is enough.
            if !is_identity || self.count(Once::Identity, key) {
                def.map(|def| self.count(Once::Provider(def), key));
            }
        }
    }

    /// Whether `key` is the first `what` of the app. Any other gets an error.
    fn count(&mut self, what: Once, key: &ItemKey) -> bool {
        let first = match self.first.entry(what) {
            Entry::Vacant(free) => {
                free.insert(key.clone());
                return true;
            }
            Entry::Occupied(first) => first,
        };
        // Its file has another one of its name, which is an error already.
        let is_named_twice = key.nth > 0 && key.name.ident().is_some();
        if !is_named_twice {
            let at = |item: &ItemKey| Anchor::Item {
                item: item.clone(),
                part: ItemPart::Name,
            };
            let place = Arg::At(at(first.get()));
            let error = already_there(first.key(), first.get(), key, place);
            self.repeated.push(Diagnostic::new(error, at(key)));
        }
        false
    }
}

/// The error at `second`, where `first` is `what` already, at `place`.
fn already_there(what: &Once, first: &ItemKey, second: &ItemKey, place: Arg) -> Message {
    let name = |key: &ItemKey| key.name.ident().cloned().unwrap_or_else(Name::missing);
    let (function, other) = (name(second), name(first));
    match what {
        Once::Session => T046::Session { place }.into(),
        Once::Identity => T046::Identity {
            function,
            other,
            place,
        }
        .into(),
        Once::Provider(def) => T046::Provider {
            function,
            other,
            place,
            value: def.name(),
        }
        .into(),
        Once::Tag(name) => T046::Tag {
            name: name.clone(),
            place,
        }
        .into(),
    }
}

/// Keeps `new` where there's nothing yet, and neither of two that differ.
fn agree(kept: &mut Option<Ty>, new: Ty) {
    let differs = kept.as_ref().is_some_and(|it| *it != new);
    *kept = Some(if differs { Ty::Unknown } else { new });
}
