//! The type of a value that has none written, as far as its first token shows it: for a message that
//! writes out the declaration that's meant.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::names::is_foreign_null;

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
