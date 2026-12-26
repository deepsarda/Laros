//! Python's `a if b else c`, with the condition between the two values. Laros has it first, in parentheses:
//! `if (b) a else c` (Language specification → Expressions → Grammar). It's one error at the `if`, by its
//! row of the table of words.
//!
//! **An `if` straight after a value goes on with nothing in Laros**, but it may be the next statement
//! with nothing between them, as in `x = 1 if (b) { g() }`. So the [`else` tells](at_if_after_value),
//! with no brace before it.

use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::expr::pratt::{ReadExpr, parse_operators};
use crate::parser::expr::{missing_value_after, missing_value_at_line_end};
use crate::parser::tag_starts::TagStarts;

/// Whether the `if` of Python's conditional stands at the cursor, straight after a value, with its `else` on
/// the same line.
pub(super) fn at_if_after_value(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::KW_IF) || p.current_break_before() {
        return false;
    }
    let mut at = p.current_range().end().into();
    let mut tags = TagStarts::after(SyntaxKind::KW_IF);
    loop {
        let token = code_at(p, at);
        if token.break_before
            || matches!(
                token.kind,
                SyntaxKind::KW_IF
                    | SyntaxKind::L_BRACE
                    | SyntaxKind::R_BRACE
                    | SyntaxKind::R_PAREN
                    | SyntaxKind::R_BRACKET
                    | SyntaxKind::COMMA
                    | SyntaxKind::SEMI
                    | SyntaxKind::STRING_OPEN
                    | SyntaxKind::EOF
            )
        {
            return false;
        }
        if token.kind == SyntaxKind::KW_ELSE {
            return true;
        }
        at = p.pass_unit(token, &mut tags);
    }
}

/// Reads the rest of Python's conditional at its [`if`](at_if_after_value), after `first`, the value it has
/// when the condition holds. In `a if b else c if d else e` the last value is another one, and all of them
/// are one mistake.
pub(super) fn parse_if_after_value(p: &mut Parser<'_>, first: ReadExpr) -> ReadExpr {
    let word = p.current_range();
    p.error_of_word("if", Place::Between, word);
    let whole = first.whole.precede(p);
    while at_if_after_value(p) {
        p.bump(); // `if`
        read_part_after(p, "if");
        if !p.eat(SyntaxKind::KW_ELSE) {
            break;
        }
        read_part_after(p, "else");
    }
    ReadExpr::operand(whole.complete(p, SyntaxKind::ERROR))
}

/// The value after the word `after`, with its operators, or nothing and an error. An `if` after it is the
/// caller's.
fn read_part_after(p: &mut Parser<'_>, after: &str) {
    if !missing_value_at_line_end(p, after)
        && laros_base::maybe_grow(|| parse_operators(p, 0)).is_none()
    {
        missing_value_after(p, after);
    }
}
