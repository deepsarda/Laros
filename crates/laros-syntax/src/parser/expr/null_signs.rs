//! What other languages write behind a value that may be `null`, and Laros has nothing alike for: the `!`
//! of TypeScript's `user!.name`, which claims that there is one, and the `?.` of JavaScript's
//! `list?.[0]` and `run?.()`. Laros's own `?.` stands before a member's name and nothing else. Each has
//! its row in the table of words. A `!` before a bracket is also how Rust calls a macro.
//!
//! **Only the sign is in an error node, beside the value.** So the names in the value are looked up:
//! `println!("saved")` and `document.getElementById("root")!` have an error about `println` and `document`,
//! which says what to write instead.

use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::expr::atoms::is_primary_start;
use crate::parser::expr::parse_arg_list;
use crate::parser::expr::postfix::parse_index_suffix;
use crate::parser::{CompletedMarker, Parser};

/// Whether the `!` at the cursor stands behind `value`, which it touches. Where it touches a value after
/// it too, as in `a!b`, it's that one's. Behind an element it's text: `<b>Hi</b>!`.
pub(super) fn at_claim(p: &mut Parser<'_>, value: CompletedMarker) -> bool {
    if !p.at(SyntaxKind::BANG) || p.blank_before_current() || value.kind(p) == SyntaxKind::ELEMENT {
        return false;
    }
    let mut next = 1;
    while p.nth(next) == SyntaxKind::BANG && p.nth_is_contiguous_with_prev(next) {
        next += 1;
    }
    let goes_on = matches!(
        p.nth(next),
        SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::LT
    );
    goes_on || !is_primary_start(p.nth(next)) || !p.nth_is_contiguous_with_prev(next)
}

/// Whether a `?.` stands at the cursor with a call's or an index's bracket behind it.
pub(super) fn at_chained_bracket(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::QUESTION_DOT)
        && matches!(p.nth(1), SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET)
        && !p.nth_break_before(1)
}

/// Reads the [`!`](at_claim) at the cursor, behind `value`, and any others that touch it.
pub(super) fn parse_claim(p: &mut Parser<'_>, value: CompletedMarker) {
    // Rust's macros that Laros writes without a call.
    let macro_name = value.span(p).and_then(|name| match &p.text()[name] {
        "format" => Some(("format!", name)),
        "vec" => Some(("vec!", name)),
        _ => None,
    });
    let signs = p.start();
    let before = p.checkpoint();
    p.bump();
    while p.at(SyntaxKind::BANG) && !p.blank_before_current() {
        p.bump();
    }
    p.last_token_can_end_stmt = true;
    if let Some(sign) = p.span_since(before) {
        let opens = !p.blank_before_current();
        let (word, at) = match (p.current(), macro_name) {
            (SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET, Some((word, name))) if opens => {
                (word, name.cover(sign))
            }
            (SyntaxKind::L_PAREN, _) if opens => ("!(", sign),
            (SyntaxKind::L_BRACKET, _) if opens => ("![", sign),
            _ => ("!", sign),
        };
        p.error_of_word(word, Place::Behind, at);
    }
    signs.complete(p, SyntaxKind::ERROR);
}

/// Reads the [`?.`](at_chained_bracket) at the cursor, behind `value`, and the call's or the index's
/// brackets after it.
pub(super) fn parse_chained(p: &mut Parser<'_>, value: CompletedMarker) -> CompletedMarker {
    let at = p.current_range();
    p.bump_as_error();
    if p.at(SyntaxKind::L_PAREN) {
        p.error_of_word("?.(", Place::Behind, at);
        let call = value.precede(p);
        parse_arg_list(p);
        call.complete(p, SyntaxKind::CALL_EXPR)
    } else {
        p.error_of_word("?.[", Place::Behind, at);
        parse_index_suffix(p, value)
    }
}
