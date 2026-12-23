//! The type of a value that has none written, or one of any value, as far as the code of it shows:
//! for a message that writes out the declaration that's meant.

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::decls::ValueType;
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::names::is_foreign_null;
use crate::parser::foreign::type_at::TypeAt;
use crate::parser::{Parser, decls};

/// `laros`, the type `ty` of a declaration in Laros, whose value starts at lookahead token `value`.
/// For a type of any value it's the one that the value shows, or has a `…` where that doesn't tell.
/// With no value it stays an example.
pub(super) fn told_by_value(
    p: &mut Parser<'_>,
    ty: TypeAt,
    laros: LarosType,
    value: Option<usize>,
) -> LarosType {
    let Some(value) = value.filter(|_| laros.is_told_by_value()) else {
        return laros;
    };
    let start = p.nth_offset(value);
    let first = code_at(p, start);
    match decls::type_shown_by(p, first) {
        Some(ValueType::Is(shown)) => laros.meant_as(shown),
        Some(ValueType::Null) => ty.in_laros_leaving_any_out(p).allowing_null(),
        Some(ValueType::Assigns) | None => ty.in_laros_leaving_any_out(p),
    }
}

/// [`told_by_value`] for the type before the name of a function, at lookahead token `name`: what its
/// body returns tells it. With no body, it stays `laros`.
pub(crate) fn told_by_body(
    p: &mut Parser<'_>,
    ty: TypeAt,
    laros: LarosType,
    name: usize,
) -> LarosType {
    if !laros.is_told_by_value() {
        return laros;
    }
    let name = p.nth_range(name);
    match decls::type_shown_by_body(p, name) {
        Some(shown) if shown == decls::UNTOLD => ty.in_laros_leaving_any_out(p),
        Some(shown) => laros.meant_as(shown),
        None => laros,
    }
}

/// The type of the value that starts at lookahead token `n`, where its first token tells it.
pub(crate) fn type_of_value_at(p: &mut Parser<'_>, n: usize) -> Option<&'static str> {
    tells_its_type(p, n).then(|| guess_type(p, n))
}

/// Whether the value that starts at lookahead token `n` has the type that a message
/// [guesses](guess_type) from its first token, and none that only its reader knows.
fn tells_its_type(p: &mut Parser<'_>, n: usize) -> bool {
    let first = match p.nth(n) {
        SyntaxKind::L_BRACKET => n + 1,
        _ => n,
    };
    matches!(
        p.nth(first),
        SyntaxKind::NUMBER
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::MULTILINE_STRING_OPEN
            | SyntaxKind::BAD_STRING
    ) || (first == n
        && matches!(
            p.nth(n),
            SyntaxKind::MINUS
                | SyntaxKind::KW_TRUE
                | SyntaxKind::KW_FALSE
                | SyntaxKind::BANG
                | SyntaxKind::DURATION_LIT
        ))
}

/// The type of the value that starts at lookahead token `n` where its first token tells, and the
/// likeliest one where it doesn't.
pub(crate) fn guess_type(p: &mut Parser<'_>, n: usize) -> &'static str {
    match p.nth(n) {
        SyntaxKind::NUMBER | SyntaxKind::MINUS => "number",
        SyntaxKind::KW_TRUE | SyntaxKind::KW_FALSE | SyntaxKind::BANG => "boolean",
        SyntaxKind::KW_NULL => "string?",
        SyntaxKind::NAME if is_foreign_null(p.nth_text(n)) => "string?",
        SyntaxKind::DURATION_LIT => "Duration",
        SyntaxKind::L_BRACKET => match p.nth(n + 1) {
            SyntaxKind::NUMBER => "List<number>",
            _ => "List<string>",
        },
        _ => "string",
    }
}
