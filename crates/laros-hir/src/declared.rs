//! What a name already declared is, for the redeclaration error: "`title` is already declared:
//! it's a parameter of `add`." (Language specification → Declarations → Scope, rule 3, and the
//! error under it). The clause after "it's" is a note naming the first declaration's kind and,
//! where the spec's message names one, its place.
//!
//! And what a declaration whose name starts with the wrong letter is to be called. **It's declared
//! by the name it has, and whatever declares it notes the other**, as one an error refuses: a use
//! that has it already is no second error ([`FileScope`](crate::scope::FileScope),
//! [`FileExports`](crate::exports::FileExports) and a body's scopes). A message that offers a
//! declaration's name offers that one (Lexical structure → Names, rule 7).

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{Anchor, Arg, BodyRef, ItemPart, NoteId};

use crate::body::{Body, LocalId, LocalOrigin};
use crate::resolve::ResolveAnchor;

/// The note naming what each kind of declaration is: "a function", "a record", ...
#[must_use]
pub(crate) const fn kind_note(kind: ItemKind) -> NoteId {
    match kind {
        ItemKind::Function => NoteId::AFunction,
        ItemKind::Component => NoteId::AComponent,
        ItemKind::Page => NoteId::APage,
        ItemKind::Layout => NoteId::ALayout,
        ItemKind::Store => NoteId::AStore,
        ItemKind::Record => NoteId::ARecord,
        ItemKind::Union => NoteId::AUnion,
        ItemKind::Newtype => NoteId::ANewtype,
        ItemKind::Interface => NoteId::AnInterface,
        ItemKind::Collection => NoteId::ACollection,
        ItemKind::Tag => NoteId::ATag,
        ItemKind::Cookie => NoteId::ACookie,
        ItemKind::Metric => NoteId::AMetric,
        ItemKind::Constant => NoteId::AConstant,
        // These declare no name of the file's scope, so no redeclaration names one.
        ItemKind::Impl
        | ItemKind::Session
        | ItemKind::Config
        | ItemKind::Tokens
        | ItemKind::Theme
        | ItemKind::Test
        | ItemKind::Setup => NoteId::ADeclaration,
    }
}

/// Whether the name of a declaration of `kind` starts with a capital letter (Lexical structure →
/// Names, rules 4 and 5).
pub(crate) const fn is_named_capitalized(kind: ItemKind) -> bool {
    match kind {
        ItemKind::Function | ItemKind::Constant | ItemKind::Cookie | ItemKind::Metric => false,
        ItemKind::Component
        | ItemKind::Page
        | ItemKind::Layout
        | ItemKind::Store
        | ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Collection
        | ItemKind::Tag
        | ItemKind::Theme => true,
        // None of these has a name.
        ItemKind::Impl
        | ItemKind::Session
        | ItemKind::Config
        | ItemKind::Tokens
        | ItemKind::Test
        | ItemKind::Setup => false,
    }
}

/// The name that a declaration called `name` is to have when it starts with the wrong letter for
/// its kind, whose names start with a capital letter or don't (`capitalized`): the one its error
/// gives it. `None` for one that starts as it should, or whose error gives no name.
pub(crate) fn right_name(name: &Name, capitalized: bool) -> Option<Name> {
    laros_syntax::right_name(name.as_str(), capitalized).map(|right| Name::new(&right))
}

/// What a declaration called `name` is called once its first letter is right: its
/// [`right_name`], or `name` itself.
pub(crate) fn as_renamed(name: &Name, capitalized: bool) -> Name {
    right_name(name, capitalized).unwrap_or_else(|| name.clone())
}

/// Whether one of the declarations called `names`, of a kind whose names start with a capital
/// letter or don't (`capitalized`), is to be called `name`.
pub(crate) fn is_to_be_called<'n>(
    name: &Name,
    names: impl IntoIterator<Item = &'n Name>,
    capitalized: bool,
) -> bool {
    let mut others = names.into_iter();
    others.any(|other| right_name(other, capitalized).as_ref() == Some(name))
}

/// What the declaration `key` is: "a record declared at users.lr:3".
#[must_use]
pub(crate) fn item_declared(key: &ItemKey) -> Arg {
    declared_at(
        kind_note(key.kind),
        Anchor::Item {
            item: key.clone(),
            part: ItemPart::Name,
        },
    )
}

/// What a name an import brings in is, with the place of its name in the import:
/// `imported from "./todos.server" at routes/page.lr:1`.
#[must_use]
pub(crate) fn imported_from(path: &str, at: Anchor) -> Arg {
    Arg::Note(
        NoteId::ImportedFrom,
        Box::new([Arg::Text(path.into()), Arg::At(at)]),
    )
}

/// What `local`, a declaration of the body `at`, is: a parameter of the declaration or of a
/// named function, a field of a record, or a value, a ref, a loop variable, a function or a
/// pattern's name, with the place it's declared. `function` is the named function inside the body
/// that `local` is a parameter of, if it's one's.
#[must_use]
pub(crate) fn local_declared(
    body: &Body,
    at: &BodyRef,
    local: LocalId,
    function: Option<&Name>,
) -> Arg {
    let place = ResolveAnchor::Local(local).in_body(at);
    let owner = at.item.name.ident().cloned();
    match &body.locals[local].origin {
        LocalOrigin::Field => declared_in(NoteId::FieldOf, owner.as_ref(), NoteId::AField, place),
        LocalOrigin::Param | LocalOrigin::LostParam { .. } => {
            let function = if body.params.contains(&local) {
                owner
            } else {
                function.cloned()
            };
            match function.filter(|name| !name.is_missing()) {
                Some(function) => Arg::Note(NoteId::ParameterOf, Box::new([Arg::Name(function)])),
                None => Arg::Note(NoteId::ParameterAt, Box::new([Arg::At(place)])),
            }
        }
        LocalOrigin::Value(_) | LocalOrigin::Mount => declared_at(NoteId::AValue, place),
        LocalOrigin::Ref => declared_at(NoteId::ARef, place),
        LocalOrigin::ForItem => declared_at(NoteId::ALoopVariable, place),
        LocalOrigin::Function => declared_at(NoteId::AFunction, place),
        LocalOrigin::PatternBind => Arg::Note(NoteId::BoundByPatternAt, Box::new([Arg::At(place)])),
        LocalOrigin::CatchBind => Arg::Note(NoteId::BoundByCatchAt, Box::new([Arg::At(place)])),
    }
}

/// What a name in a list of the declaration or the case `owner` is: `of`, a note naming that
/// owner ("a case of Shape"), or, when error recovery lost the owner's name, "{what} declared at
/// {place}".
#[must_use]
pub(crate) fn declared_in(of: NoteId, owner: Option<&Name>, what: NoteId, place: Anchor) -> Arg {
    match owner.filter(|name| !name.is_missing()) {
        Some(owner) => Arg::Note(of, Box::new([Arg::Name(owner.clone())])),
        None => declared_at(what, place),
    }
}

/// "{what} declared at {place}".
#[must_use]
pub(crate) fn declared_at(what: NoteId, place: Anchor) -> Arg {
    Arg::Note(
        NoteId::DeclaredAt,
        Box::new([Arg::Note(what, Box::new([])), Arg::At(place)]),
    )
}
