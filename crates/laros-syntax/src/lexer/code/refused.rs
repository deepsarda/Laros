//! The errors of the operators that JavaScript has and Laros doesn't, each from its row in the table of
//! words (Language specification → Lexical structure → Operators and punctuation).

use laros_diagnostics::Diagnostic;
use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::lexer::Src;

/// The error of the operator of kind `op` that stands from byte `start` to byte `end`. `None` for one of
/// Laros's, and for a `|`, which only the parser can tell from Laros's own.
pub(super) fn error_of(
    src: Src<'_>,
    op: SyntaxKind,
    (start, end): (usize, usize),
) -> Option<Diagnostic> {
    let (sign, place) = row_of(op, &src.text[start..end])?;
    let error = Diagnostic::of_known_word(sign, place, src.at(start, end));
    Some(error)
}

/// The operator `written` as the table has it, however many `=` were typed for a `===`, and the place that
/// it's a word of.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other kind is one of Laros's, or no operator"
)]
fn row_of(op: SyntaxKind, written: &str) -> Option<(&'static str, Place)> {
    Some(match op {
        SyntaxKind::REFUSED_EQ_EQ_EQ => ("===", Place::Between),
        SyntaxKind::REFUSED_BANG_EQ_EQ if written == "~=" => ("~=", Place::Between),
        SyntaxKind::REFUSED_BANG_EQ_EQ => ("!==", Place::Between),
        SyntaxKind::REFUSED_STAR_STAR => ("**", Place::Between),
        // Between two values. Elsewhere the parser reads it as Laros's.
        SyntaxKind::REFUSED_BIT_AND => ("&", Place::Between),
        SyntaxKind::REFUSED_BIT_XOR => ("^", Place::Between),
        SyntaxKind::REFUSED_BIT_NOT => ("~", Place::Before),
        // Before a value one does the same.
        SyntaxKind::REFUSED_PLUS_PLUS => ("++", Place::Behind),
        SyntaxKind::REFUSED_MINUS_MINUS => ("--", Place::Behind),
        _ => return None,
    })
}
