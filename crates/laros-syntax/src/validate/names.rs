//! The first letter of a declared name says what it names: a type, a component or a tag starts with
//! an uppercase one, and a value, a function or a field with a lowercase one or a `_` (Language
//! specification → Lexical structure → Names, rules 4 to 7).
//!
//! A name with the other letter is one error where it's declared, `S177` or `S106`, and it's
//! declared all the same. The parser itself reports a constant's, since what it says beside that
//! writes the constant out with its new name. A function kept in a constant, as in JavaScript, has
//! none: the error for the constant writes the function with its new name. So does the error for a
//! variable of `env` that's written as another language or a `.env` file has it.

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S106, S177},
};

use super::Errors;
use crate::lexer::syntax_anchor;
use crate::name_case::{fix_in_env, lowercase_fix, name_of_value, uppercase_fix};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// The letter a kind of name starts with, and what the names of that kind are called.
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
    let is_uppercase = text.starts_with(|c: char| c.is_ascii_uppercase());
    let Some(expected) = first_letter(name_def) else {
        return;
    };
    let range = name.text_range();
    let written = Arg::Quote(syntax_anchor(errors.file, range));
    let message: Message = match expected {
        FirstLetter::Uppercase(kind) if !is_uppercase => S177 {
            kind,
            fix: uppercase_fix(written, text),
        }
        .into(),
        FirstLetter::Lowercase(kind) if is_uppercase => {
            let in_env = (kind == NoteId::NamesInEnv)
                .then(|| fix_in_env(text, name_of_value(text)))
                .flatten();
            let fix = in_env.unwrap_or_else(|| lowercase_fix(written, text));
            S106 { kind, fix }.into()
        }
        FirstLetter::Uppercase(_) | FirstLetter::Lowercase(_) => return,
    };
    errors.push(message, range);
}

/// The letter that the name `name_def` starts with, by what declares it. `None` where either will
/// do, as for an import's, which its package may have spelled, and where the parser reports it.
fn first_letter(name_def: &SyntaxNode) -> Option<FirstLetter> {
    use FirstLetter::{Lowercase, Uppercase};

    let declared_by = name_def.parent()?;
    Some(match declared_by.kind() {
        SyntaxKind::RECORD_DECL => Uppercase(NoteId::RecordNames),
        SyntaxKind::UNION_DECL => Uppercase(NoteId::UnionNames),
        SyntaxKind::NEWTYPE_DECL => Uppercase(NoteId::NewtypeNames),
        SyntaxKind::INTERFACE_DECL => Uppercase(NoteId::InterfaceNames),
        SyntaxKind::COLLECTION_DECL => Uppercase(NoteId::CollectionNames),
        SyntaxKind::TYPE_PARAM => Uppercase(NoteId::TypeParameterNames),
        SyntaxKind::UNION_MEMBER => Uppercase(NoteId::CaseNames),
        SyntaxKind::COMPONENT_DECL => Uppercase(NoteId::ComponentNames),
        SyntaxKind::PAGE_DECL => Uppercase(NoteId::PageNames),
        SyntaxKind::LAYOUT_DECL => Uppercase(NoteId::LayoutNames),
        SyntaxKind::STORE_DECL => Uppercase(NoteId::StoreNames),
        SyntaxKind::TAG_DECL => Uppercase(NoteId::TagNames),
        SyntaxKind::THEME_DECL => Uppercase(NoteId::ThemeNames),

        SyntaxKind::FUNCTION_DECL if !is_kept_in_a_constant(name_def) => {
            Lowercase(NoteId::FunctionNames)
        }
        SyntaxKind::FIELD_DECL => Lowercase(NoteId::FieldNames),
        SyntaxKind::PARAM if is_field_of_a_case(&declared_by) => Lowercase(NoteId::FieldNames),
        SyntaxKind::PARAM | SyntaxKind::TIMER_EXPR => Lowercase(NoteId::ParameterNames),
        SyntaxKind::COOKIE_DECL => Lowercase(NoteId::CookieNames),
        SyntaxKind::METRIC_DECL => Lowercase(NoteId::MetricNames),
        SyntaxKind::TYPED_PAT | SyntaxKind::MARKUP_CATCH => Lowercase(NoteId::ConstantNames),
        SyntaxKind::REF_DECL | SyntaxKind::MOUNT_DECL => Lowercase(NoteId::VariableNames),
        SyntaxKind::ENV_DECL if is_in_env(&declared_by) && is_written_in_order(name_def) => {
            Lowercase(NoteId::NamesInEnv)
        }
        SyntaxKind::VALUE_DECL
            if super::has_state_modifier(&declared_by) && is_written_in_order(name_def) =>
        {
            Lowercase(NoteId::VariableNames)
        }
        SyntaxKind::FOR_STMT | SyntaxKind::MARKUP_FOR if is_written_in_order(name_def) => {
            Lowercase(NoteId::VariableNames)
        }
        _ => return None,
    })
}

/// Whether the function that `name_def` names is kept in a constant, `const add = …`: the `=` stands
/// after its name, or a `:` and the constant's type.
fn is_kept_in_a_constant(name_def: &SyntaxNode) -> bool {
    error_after(name_def)
        .and_then(|error| error.first_token())
        .is_some_and(|first| matches!(first.kind(), SyntaxKind::EQ | SyntaxKind::COLON))
}

/// Whether `param` is a field of a union's case, like `number radius` in `Circle(number radius)`.
fn is_field_of_a_case(param: &SyntaxNode) -> bool {
    param
        .parent()
        .and_then(|list| list.parent())
        .is_some_and(|owner| owner.kind() == SyntaxKind::UNION_MEMBER)
}

/// Whether the variable `env_decl` stands in the braces of an `env` block. The error for one that doesn't
/// says where it belongs.
fn is_in_env(env_decl: &SyntaxNode) -> bool {
    let block = env_decl.parent();
    block.is_some_and(|block| {
        block
            .children_with_tokens()
            .any(|part| part.kind() == SyntaxKind::L_BRACE)
    })
}

/// Whether the value, the loop's item or the variable of `env` that `name_def` names is written as
/// Laros writes one: its type, then its name. In any other order, or with no type, the parser has the
/// one error that writes it out, and reports the name's first letter with it.
fn is_written_in_order(name_def: &SyntaxNode) -> bool {
    let mut before = std::iter::successors(name_def.prev_sibling_or_token(), |element| {
        element.prev_sibling_or_token()
    })
    .filter(|element| !element.kind().is_trivia());
    let type_first = matches!(
        before.next(),
        Some(SyntaxElement::Node(ty))
            if !matches!(ty.kind(), SyntaxKind::ERROR | SyntaxKind::ATTRIBUTE)
    );
    type_first
        && before.all(|element| element.kind() != SyntaxKind::ERROR)
        && !is_followed_by_an_error(name_def)
}

/// Whether what's wrong with the declaration stands right after its name, like the `:` of
/// `name: string`.
fn is_followed_by_an_error(name_def: &SyntaxNode) -> bool {
    error_after(name_def).is_some()
}

/// The error node that stands right after the declared name.
fn error_after(name_def: &SyntaxNode) -> Option<SyntaxNode> {
    std::iter::successors(name_def.next_sibling_or_token(), |element| {
        element.next_sibling_or_token()
    })
    .find(|element| !element.kind().is_trivia())
    .and_then(SyntaxElement::into_node)
    .filter(|node| node.kind() == SyntaxKind::ERROR)
}
