//! What has a name already, for the redeclaration error: "There's already something called `title`: the
//! parameter of `add`." (Language specification → Declarations → Scope, rule 3, and the error under
//! it). What follows the colon is a note naming the first declaration's kind and its place.
//!
//! And what a declaration of a file whose name starts with the wrong letter is to be called. **It's
//! declared by the name it has, and the file notes the other**, as one an error refuses: a use that has
//! it already is no second error ([`FileScope`](crate::scope::FileScope) and
//! [`FileExports`](crate::exports::FileExports)).

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{Anchor, Arg, BodyRef, ItemPart, Message, NoteId, messages::F005};

use crate::body::{Body, LocalId, LocalOrigin};
use crate::resolve::ResolveAnchor;

/// The note naming what each kind of declaration is: "the function", "the record", ...
#[must_use]
pub(crate) const fn kind_note(kind: ItemKind) -> NoteId {
    match kind {
        ItemKind::Function => NoteId::TheNamedFunction,
        ItemKind::Component => NoteId::TheComponent,
        ItemKind::Page => NoteId::ThePage,
        ItemKind::Layout => NoteId::TheLayout,
        ItemKind::Store => NoteId::TheStore,
        ItemKind::Record => NoteId::TheRecord,
        ItemKind::Union => NoteId::TheUnion,
        ItemKind::Newtype => NoteId::TheNewtype,
        ItemKind::Interface => NoteId::TheInterface,
        ItemKind::Collection => NoteId::TheCollection,
        ItemKind::Tag => NoteId::TheTag,
        ItemKind::Cookie => NoteId::TheCookie,
        ItemKind::Metric => NoteId::TheMetric,
        ItemKind::Constant => NoteId::TheVariable,
        // These declare no name of the file's scope, so no redeclaration names one.
        ItemKind::Impl
        | ItemKind::Session
        | ItemKind::Config
        | ItemKind::Tokens
        | ItemKind::Theme
        | ItemKind::Test
        | ItemKind::Setup => NoteId::TheDeclaration,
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

/// What the declaration `key` is: "the record on line 3".
#[must_use]
pub(crate) fn item_declared(key: &ItemKey) -> Arg {
    let at = Anchor::Item {
        item: key.clone(),
        part: ItemPart::Name,
    };
    on_line(kind_note(key.kind), at)
}

/// The same for one of another file: "the collection in `content/recipes.content.lr`".
#[must_use]
pub(crate) fn declared_elsewhere(key: &ItemKey) -> Arg {
    let file = Arg::At(Anchor::File(key.file.clone()));
    NoteId::InTheFile.with([kind_note(key.kind).into(), file])
}

/// The error at a declaration of `name` that a declaration or an import of the file has, which stands at
/// `first`. `by_import` when it's an import that declares it again.
#[must_use]
pub(crate) fn taken_in_file(name: &Name, first: &Anchor, by_import: bool) -> Message {
    let name = name.clone();
    if let Anchor::Item { item, .. } = first {
        let first = item_declared(item);
        if by_import {
            F005::Import { name, first }.into()
        } else {
            F005::AnythingElse { name, first }.into()
        }
    } else {
        let first = on_line(NoteId::TheImport, first.clone());
        F005::Import { name, first }.into()
    }
}

/// What `local`, a declaration of the body `at`, is: a parameter of the declaration or of a
/// named function, a field of a record, or a variable, a ref, a function or a pattern's name, with
/// the line it's declared on. `function` is the named function inside the body that `local` is a
/// parameter of, if it's one's.
#[must_use]
pub(crate) fn local_declared(
    body: &Body,
    at: &BodyRef,
    local: LocalId,
    function: Option<&Name>,
) -> Arg {
    let place = ResolveAnchor::Local(local).in_body(at);
    let what = match &body.locals[local].origin {
        LocalOrigin::Field => NoteId::TheField,
        LocalOrigin::Param | LocalOrigin::LostParam { .. } => {
            let function = if body.params.contains(&local) {
                at.item.name.ident()
            } else {
                function
            };
            return declared_in(
                NoteId::TheParameterOf,
                function,
                NoteId::TheParameter,
                place,
            );
        }
        LocalOrigin::Value(_) | LocalOrigin::Mount => NoteId::TheVariable,
        LocalOrigin::Ref => NoteId::TheRef,
        LocalOrigin::ForItem => NoteId::TheLoopVariable,
        LocalOrigin::Function => NoteId::TheNamedFunction,
        LocalOrigin::PatternBind => NoteId::ThePatternsName,
        LocalOrigin::CatchBind => NoteId::TheCaughtName,
    };
    on_line(what, place)
}

/// What a name in a list of the declaration `owner` is: `of`, a note naming that owner ("the parameter
/// of `add`"), or, when it has no name or error recovery lost it, `what` with its line.
#[must_use]
pub(crate) fn declared_in(of: NoteId, owner: Option<&Name>, what: NoteId, place: Anchor) -> Arg {
    match owner.filter(|name| !name.is_missing()) {
        Some(owner) => of.with([owner.clone()]),
        None => on_line(what, place),
    }
}

/// "{what} on line {line of the place}".
#[must_use]
pub(crate) fn on_line(what: NoteId, place: Anchor) -> Arg {
    NoteId::OnLine.with([what.into(), Arg::Line(place)])
}
