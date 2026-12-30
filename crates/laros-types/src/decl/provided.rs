//! Provided values, and the clauses that name them (Language specification → Effects and contexts → Clauses,
//! Provided values).

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{Anchor, BodyNode, Diagnostic, ItemPart, Message, messages::T033};
use laros_hir::{Body, ClauseTypes, Item, Shared, TypeRef, TypeRefId, gets_a_clause};

use crate::fits::as_result_ty;
use crate::library::provided_type;
use crate::ty::{Ty, TypeDefId, print_ty};

use super::lower_signature::resolve_def;
use super::lower_ty::signature_body_ref;
use super::signature::FnSig;
use super::{DeclDb, ItemSignatureKind};

/// What code gets that names a store, or a type with a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Provided {
    /// A value each time.
    Always,
    /// A value, or `null` where there's none, which turns nobody away.
    OrNone,
    /// A value, or the caller is turned away.
    OrRefusal,
    /// Nothing provides it by its name, but what one of the providers gives isn't known.
    Unknown,
}

impl Provided {
    /// What the name `def` gives, or `None` for a type that nothing provides.
    pub(crate) fn of(db: &dyn DeclDb, def: &TypeDefId) -> Option<Self> {
        match def {
            TypeDefId::Item(key) if key.kind == ItemKind::Store => Some(Self::Always),
            TypeDefId::Item(_) => db.provided(def),
            TypeDefId::Std(id) => provided_type(*id).map(|_| Self::Always),
            TypeDefId::Currency(_) => None,
        }
    }
}

pub(crate) fn is_marked(item: &Item, with: &str) -> bool {
    item.attrs.iter().any(|attr| attr.as_str() == with)
}

/// The type that the function `item` provides, and how. `None` if it's no provider. A type that isn't known is
/// `None`, and [`Provided::Unknown`].
#[must_use]
pub fn provided_by(db: &dyn DeclDb, item: &Item) -> Option<(Option<TypeDefId>, Provided)> {
    let is_identity = is_marked(item, "identity");
    if !is_identity && !is_marked(item, "provides") {
        return None;
    }
    let signature = db.signature(&item.key);
    let ItemSignatureKind::Function(function) = &signature.kind else {
        return None;
    };
    let returned = &function.return_ty;
    let value = without_failure(returned);
    let Ty::Adt(provided) = value.behind_null() else {
        return Some((None, Provided::Unknown));
    };
    let answer = if is_identity || value != returned || !function.requires.is_empty() {
        Provided::OrRefusal
    } else if matches!(value, Ty::Nullable(_)) {
        Provided::OrNone
    } else {
        Provided::Always
    };
    Some((Some(provided.def.clone()), answer))
}

/// What a function that gives `returned` gives where nothing goes wrong.
pub(crate) fn without_failure(returned: &Ty) -> &Ty {
    as_result_ty(returned).map_or(returned, |(value, _)| value)
}

/// Who is signed in, as a project declares it. `None` for what it doesn't declare.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SignedIn {
    /// The record that its `session T` holds.
    pub session: Option<Ty>,
    /// What its `@identity` provider gives.
    pub identity: Option<Ty>,
}

impl SignedIn {
    /// Takes in the declaration `item` of a server file. The first of each kind counts.
    pub fn add(&mut self, db: &dyn DeclDb, item: &Item) {
        if item.kind() == ItemKind::Session {
            if let ItemSignatureKind::Session { ty } = &db.signature(&item.key).kind {
                self.session.get_or_insert_with(|| ty.clone());
            }
        } else if is_marked(item, "identity")
            && let Some((Some(def), _)) = provided_by(db, item)
        {
            self.identity.get_or_insert_with(|| Ty::adt(def, []));
        }
    }
}

/// What a page, a layout or a component is called. They never read who is signed in.
pub(crate) fn shown_as(kind: ItemKind) -> Option<&'static str> {
    let names = [
        (ItemKind::Page, "page"),
        (ItemKind::Layout, "layout"),
        (ItemKind::Component, "component"),
    ];
    names.into_iter().find(|it| it.0 == kind).map(|it| it.1)
}

/// Whether the function `item` may have a `uses` (Clauses, the table): an exposed function, a raw route and a
/// provider. Any other takes what it needs as a parameter.
pub(crate) fn may_use(item: &Item) -> bool {
    item.shared == Shared::Expose || item.attrs.iter().any(|it| gets_a_clause(it.as_str()))
}

/// Checks what each `requires` and `uses` of `key` names, and whether its `?` fits (Clauses → requires; uses,
/// rules 3 to 5).
pub(super) fn check_provided_values(db: &dyn DeclDb, key: &ItemKey, out: &mut Vec<Diagnostic>) {
    let body = db.signature_body(key);
    let resolution = db.signature_resolution(key);
    let named = body.signature_types.clauses.iter().flat_map(|clause| {
        let (is_required, types) = match clause {
            ClauseTypes::Requires(types) => (true, types.as_slice()),
            ClauseTypes::Uses(types) => (false, types.as_slice()),
            ClauseTypes::Reports(_) | ClauseTypes::Where(_) => (false, &[][..]),
        };
        types.iter().map(move |&ty| (is_required, ty))
    });
    for (is_required, written) in named {
        let behind_null = match body.types[written] {
            TypeRef::Nullable(inner) => Some(inner),
            TypeRef::Named { .. } | TypeRef::Function { .. } | TypeRef::Missing => None,
        };
        let may_be_null = behind_null.is_some();
        let def = resolve_def(db, &body, &resolution, behind_null.unwrap_or(written));
        let Some(def) = def else { continue };
        let (value, answer) = (def.name(), Provided::of(db, &def));
        let error: Message = match (answer, shown_as(key.kind)) {
            // The library's own types can't have a provider, so the advice to write one wouldn't help.
            (None, _) if !matches!(def, TypeDefId::Item(_)) => continue,
            (None, _) => nothing_provides(db, value),
            // `Location`, the one that the library provides (API reference → 13.1).
            (Some(_), None) if !is_required && matches!(def, TypeDefId::Std(_)) => {
                T033::OnlyWhereItsShown { value }.into()
            }
            (Some(Provided::OrNone), _) if is_required && !may_be_null => {
                let function = key.name.ident().cloned().unwrap_or_else(Name::missing);
                T033::NeverRefuses { function, value }.into()
            }
            _ if is_required => continue,
            (Some(Provided::OrRefusal), Some("component")) => {
                T033::VisitorOnAComponent { value }.into()
            }
            (Some(Provided::OrRefusal), Some(place)) => {
                T033::VisitorOnAPage { place, value }.into()
            }
            (Some(Provided::OrRefusal), None) if !may_be_null => {
                let requires = clause_with(&body, "requires", value);
                T033::MayBeMissing { value, requires }.into()
            }
            (Some(Provided::OrNone), _) if !may_be_null => {
                T033::MayBeMissingNoGate { value }.into()
            }
            (Some(Provided::Always), _) if may_be_null => T033::AlwaysThere { value }.into(),
            _ => continue,
        };
        out.push(Diagnostic::new(error, at_type(key, written)));
    }
}

/// The clause `word` of the declaration with this `signature`, with `added` behind all that it names already:
/// `requires Admin, Viewer`. A help that named `Viewer` alone would let everyone in who takes it for the whole clause.
pub(crate) fn clause_with(signature: &Body, word: &str, added: &str) -> String {
    let named = signature.signature_types.clauses.iter();
    let named = named.flat_map(|clause| match clause {
        ClauseTypes::Requires(types) if word == "requires" => types.as_slice(),
        ClauseTypes::Uses(types) if word == "uses" => types.as_slice(),
        ClauseTypes::Requires(_)
        | ClauseTypes::Uses(_)
        | ClauseTypes::Reports(_)
        | ClauseTypes::Where(_) => &[],
    });
    let mut names: Vec<String> = named.filter_map(|&ty| signature.written_type(ty)).collect();
    names.retain(|it| it != added);
    names.push(added.to_owned());
    format!("{word} {}", names.join(", "))
}

/// The error for a `value` without a provider. Where a `session` has no `@identity` yet, that may be what's missing.
fn nothing_provides(db: &dyn DeclDb, value: &str) -> Message {
    let signed_in = db.signed_in();
    match &signed_in.session {
        Some(session @ Ty::Adt(_)) if signed_in.identity.is_none() => {
            T033::NothingProvidesNorIdentifies {
                value,
                session: &*print_ty(session),
            }
            .into()
        }
        _ => T033::NothingProvides { value }.into(),
    }
}

/// Checks that the function that says who the visitor is takes the session's data alone, and can say that
/// nobody is signed in (Provided values, rule 7).
pub(super) fn check_identity(
    db: &dyn DeclDb,
    item: &Item,
    function: &FnSig,
    out: &mut Vec<Diagnostic>,
) {
    let key = &item.key;
    let (true, Some(name)) = (is_marked(item, "identity"), key.name.ident()) else {
        return;
    };
    let name = name.as_str();
    let has_lost_one = function.params.iter().any(|param| param.is_lost);
    let part = match function.params.len() {
        _ if has_lost_one => None,
        0 => Some(ItemPart::Name),
        1 => None,
        _ => Some(ItemPart::Param(1)),
    };
    if let Some(part) = part {
        let error = T033::IdentityTakesTheSession { function: name };
        let item = key.clone();
        out.push(Diagnostic::new(error, Anchor::Item { item, part }));
    }
    let body = db.signature_body(key);
    let taken = &body.signature_types.params;
    if let ([param], [written], Some(session)) =
        (&function.params[..], &taken[..], &db.signed_in().session)
        && !param.ty.contains_unknown()
        && !session.contains_unknown()
        && param.ty.behind_null() != session
    {
        let error = T033::IdentityTakesAnother {
            function: name,
            session: &*print_ty(session),
        };
        out.push(Diagnostic::new(error, at_type(key, *written)));
    }
    let returned = &function.return_ty;
    let turns_away = as_result_ty(returned).is_some_and(
        |(_, error)| !matches!(error, Ty::Adt(error) if !error.def.is_std_named("Denial")),
    );
    let written = body.signature_types.returns;
    if let (Ty::Adt(value), Some(written), false) = (without_failure(returned), written, turns_away)
    {
        let error = T033::IdentityLetsEverybodyIn {
            function: name,
            returned: &*print_ty(returned),
            value: value.def.name(),
        };
        out.push(Diagnostic::new(error, at_type(key, written)));
    }
}

/// The type `written` in the first line of `key`.
fn at_type(key: &ItemKey, written: TypeRefId) -> Anchor {
    Anchor::Body {
        body: signature_body_ref(key),
        node: BodyNode::Type(written.into_raw()),
    }
}
