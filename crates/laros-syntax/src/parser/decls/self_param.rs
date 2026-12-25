//! A `self` in the list of a function's parameters, as in Python and Rust: `hey(self)`,
//! `hey(&mut self)` (`S188`).
//!
//! A method of an `impl` has its `self` without one (Language specification → Types → Interfaces,
//! rule 2), and a call gives none, so it's an error node of its own that is no parameter's place.

use laros_diagnostics::messages::S188;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::parse_type_in_a_mistake;

/// How many tokens the `self` parameter at the cursor is, to its `self`: that alone, or after a
/// `&`, a `mut` or both. `None` where none stands there, or where more than its type follows.
fn self_param_len(p: &mut Parser<'_>) -> Option<usize> {
    let mut n = usize::from(p.current_text() == "&");
    n += usize::from(p.nth(n) == SyntaxKind::KW_MUT);
    let is_whole = matches!(
        p.nth(n + 1),
        SyntaxKind::COMMA | SyntaxKind::R_PAREN | SyntaxKind::COLON
    );
    (p.nth(n) == SyntaxKind::KW_SELF && is_whole).then_some(n + 1)
}

/// Reads the `self` parameter at the cursor with its one error, if one stands there.
pub(super) fn eat_self_param(p: &mut Parser<'_>) -> bool {
    let Some(len) = self_param_len(p) else {
        return false;
    };
    let from = p.checkpoint();
    let err = p.start();
    for _ in 0..len {
        p.bump();
    }
    // The `&` has an error of its own.
    p.cover_since(from);
    if p.eat(SyntaxKind::COLON) {
        parse_type_in_a_mistake(p);
    }
    err.complete(p, SyntaxKind::ERROR);
    if let Some(written) = p.span_since(from) {
        let quote = p.quote(written);
        p.error_at(S188 { found: quote }, written);
    }
    true
}
