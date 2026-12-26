//! The operators of assignments, `=`, `+=` and the like, and those that Laros has none of, like `??=` and
//! `<<=`, which have their rows in the table of words (Language specification → Lexical structure →
//! Operators and punctuation).

use laros_base::TextRange;
use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::Parser;

/// Whether an assignment's operator starts at lookahead token `n`: `=`, `+=` and the like, or one
/// that Laros has none of, as `^=`.
pub(crate) fn at_assign_op(p: &mut Parser<'_>, n: usize) -> bool {
    match p.nth(n) {
        SyntaxKind::EQ
        | SyntaxKind::PLUS_EQ
        | SyntaxKind::MINUS_EQ
        | SyntaxKind::STAR_EQ
        | SyntaxKind::SLASH_EQ
        | SyntaxKind::PERCENT_EQ
        | SyntaxKind::REFUSED_ASSIGN => true,
        _ => shift_assign_len(p, n).is_some(),
    }
}

/// How many tokens the `<<=`, `>>=` or `>>>=` at lookahead token `n` is. The lexer can't join them,
/// since a `>` may close type arguments.
fn shift_assign_len(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let mut touches = |at: usize, kind| p.nth(at) == kind && p.nth_is_contiguous_with_prev(at);
    if touches(n + 1, SyntaxKind::LT_EQ) {
        return (p.nth(n) == SyntaxKind::LT).then_some(2);
    }
    if !touches(n + 1, SyntaxKind::GT) {
        return None;
    }
    let len = if touches(n + 2, SyntaxKind::GT) { 4 } else { 3 };
    (touches(n + len - 1, SyntaxKind::EQ) && p.nth(n) == SyntaxKind::GT).then_some(len)
}

/// An assignment's operator, as one token.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AssignOp<'a> {
    pub(crate) text: &'a str,
    /// Where it stands.
    pub(super) range: Option<TextRange>,
    /// Whether Laros has none of it, so that it has its error.
    pub(super) is_refused: bool,
}

impl AssignOp<'_> {
    /// The `:=` that stands at `range`.
    pub(super) const fn colon_eq(range: Option<TextRange>) -> Self {
        Self {
            text: ":=",
            range,
            is_refused: false,
        }
    }
}

/// Takes the assignment's operator at the cursor, as one token, and reports one that Laros has none of.
pub(crate) fn bump_assign_op<'a>(p: &mut Parser<'a>) -> AssignOp<'a> {
    let before = p.checkpoint();
    let shift = shift_assign_len(p, 0);
    let is_refused = shift.is_some() || p.at(SyntaxKind::REFUSED_ASSIGN);
    let first = p.current_text();
    if let Some(len) = shift {
        p.bump_joined(SyntaxKind::REFUSED_ASSIGN, len);
    } else {
        p.bump();
    }
    let range = p.span_since(before);
    let text = range.map_or(first, |range| &p.text()[range]);
    if let Some(at) = range.filter(|_| is_refused) {
        p.error_of_word(text, Place::Between, at);
    }
    AssignOp {
        text,
        range,
        is_refused,
    }
}
