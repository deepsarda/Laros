//! The first letter of a declared name says what it names: a type, a component or a tag starts with
//! an uppercase one, and a value, a function or a field with a lowercase one or a `_` (Language
//! specification → Lexical structure → Names, rules 4 to 7).
//!
//! A name with the other letter is one error where it's declared, `S106`, and it's declared all the
//! same.

use laros_base::FilePath;
use laros_diagnostics::words::{self, Place};
use laros_diagnostics::{Message, NoteId};

use super::Errors;
use crate::name_case::{needs_lowercase, needs_uppercase, starts_uppercase};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// The letter that a name starts with, and what it's the name of.
enum FirstLetter {
    Uppercase(NoteId),
    Lowercase(NoteId),
}

/// Checks the first letter of the name that `name_def` declares.
pub(super) fn validate_first_letter(name_def: &SyntaxNode, errors: &mut Errors<'_>) {
    let Some(name) = name_def
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .find(|token| token.kind() == SyntaxKind::NAME)
    else {
        return;
    };
    let text = name.text();
    if !text.is_ascii() {
        return; // the lexer reports a letter that no name has
    }
    let is_uppercase = starts_uppercase(text);
    let Some(expected) = first_letter(name_def) else {
        return;
    };
    let message = match expected {
        FirstLetter::Lowercase(kind) if makes_the_type_of(errors.file, kind, text) => return,
        FirstLetter::Uppercase(kind) if !is_uppercase => needs_uppercase(kind, text),
        FirstLetter::Lowercase(kind) if is_uppercase => method_of_a_route(errors.file, kind, text)
            .unwrap_or_else(|| needs_lowercase(kind, text)),
        FirstLetter::Uppercase(_) | FirstLetter::Lowercase(_) => return,
    };
    errors.push(message, name.text_range());
}

/// Whether `name` is that of a function in the library which makes a value of the type that `file` is about:
/// `Set("rust", "web")`, in `Set.lr`.
fn makes_the_type_of(file: &FilePath, kind: NoteId, name: &str) -> bool {
    let library = file.in_library().and_then(|it| it.strip_suffix(".lr"));
    kind == NoteId::AFunction && library == Some(name)
}

/// The error of `GET` and the like as the name of a function in a `route.server.lr`, where Next.js answers
/// requests by that name.
fn method_of_a_route(file: &FilePath, kind: NoteId, name: &str) -> Option<Message> {
    let is_one = kind == NoteId::AFunction && file.file_name() == "route.server.lr";
    let row = words::row(name, Place::Declaration).filter(|_| is_one)?;
    Some(Message::of_word(row, name))
}

/// The letter that the name `name_def` starts with, by what declares it. `None` where either will
/// do, as for an import's, which its package may have spelled.
fn first_letter(name_def: &SyntaxNode) -> Option<FirstLetter> {
    use FirstLetter::{Lowercase, Uppercase};

    let declared_by = name_def.parent()?;
    Some(match declared_by.kind() {
        SyntaxKind::RECORD_DECL => Uppercase(NoteId::ARecord),
        SyntaxKind::UNION_DECL => Uppercase(NoteId::AUnion),
        SyntaxKind::NEWTYPE_DECL => Uppercase(NoteId::ANewtype),
        SyntaxKind::INTERFACE_DECL => Uppercase(NoteId::AnInterface),
        SyntaxKind::COLLECTION_DECL => Uppercase(NoteId::ACollection),
        SyntaxKind::TYPE_PARAM => Uppercase(NoteId::ATypeParameter),
        SyntaxKind::UNION_MEMBER => Uppercase(NoteId::ACase),
        SyntaxKind::COMPONENT_DECL => Uppercase(NoteId::AComponent),
        SyntaxKind::PAGE_DECL => Uppercase(NoteId::APage),
        SyntaxKind::LAYOUT_DECL => Uppercase(NoteId::ALayout),
        SyntaxKind::STORE_DECL => Uppercase(NoteId::AStore),
        SyntaxKind::TAG_DECL => Uppercase(NoteId::ATag),
        SyntaxKind::THEME_DECL => Uppercase(NoteId::ATheme),

        SyntaxKind::FUNCTION_DECL => Lowercase(NoteId::AFunction),
        SyntaxKind::FIELD_DECL => Lowercase(NoteId::AField),
        SyntaxKind::PARAM if is_field_of_a_case(&declared_by) => Lowercase(NoteId::AField),
        SyntaxKind::PARAM | SyntaxKind::TIMER_EXPR => Lowercase(NoteId::AParameter),
        SyntaxKind::COOKIE_DECL => Lowercase(NoteId::ACookie),
        SyntaxKind::METRIC_DECL => Lowercase(NoteId::AMetric),
        SyntaxKind::TYPED_PAT | SyntaxKind::MARKUP_CATCH => Lowercase(NoteId::AVariable),
        SyntaxKind::REF_DECL | SyntaxKind::MOUNT_DECL => Lowercase(NoteId::AVariable),
        SyntaxKind::ENV_DECL => Lowercase(NoteId::AVariable),
        SyntaxKind::VALUE_DECL | SyntaxKind::FOR_STMT | SyntaxKind::MARKUP_FOR => {
            Lowercase(NoteId::AVariable)
        }
        _ => return None,
    })
}

/// Whether `param` is a field of a union's case, like `number radius` in `Circle(number radius)`.
fn is_field_of_a_case(param: &SyntaxNode) -> bool {
    param
        .parent()
        .and_then(|list| list.parent())
        .is_some_and(|owner| owner.kind() == SyntaxKind::UNION_MEMBER)
}
