//! `:=`, which Go and Python write where Laros has a `=`: a row of the table of words.
//!
//! Before a value it declares a name in Go, and gives an existing one a value in Python. What stands before
//! it tells which: behind a type or a member, `number total := 5` and `user.name := "a"`, a `=` is all
//! that's to be written, and the quick fix writes it.

use laros_base::TextRange;
use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::pair::Pair;
use crate::parser::foreign::type_at::tokens_range;

/// Whether a `:=` stands at lookahead token `n`. No valid code has one after a value.
pub(crate) fn at_colon_eq(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::COLON
        && !p.nth_break_before(n)
        && p.nth(n + 1) == SyntaxKind::EQ
        && p.nth_is_contiguous_with_prev(n + 1)
}

/// Reports the `:=` at `at`. With a `=` alone, the line is right only where `has_type` or an assignment.
fn report(p: &mut Parser<'_>, at: TextRange, has_type: bool) {
    if has_type {
        p.error_of_word_with_changes(":=", Place::Between, at, [(at, "=".to_owned())]);
    } else {
        p.error_of_word(":=", Place::Between, at);
    }
}

/// Takes the `:` of a `:=` at the cursor, if one stands there after an assignment's target, with its
/// error, and leaves the `=`. One that declares a new name is part of a [`Pair`].
pub(crate) fn refuse_colon_of_assignment(p: &mut Parser<'_>) {
    if !at_colon_eq(p, 0) {
        return;
    }
    let sign = tokens_range(p, 0, 2);
    report(p, sign, true);
    let colon = p.start();
    p.bump();
    colon.complete(p, SyntaxKind::ERROR);
}

/// Reports the `:=` of `pair`.
pub(super) fn report_colon_value(p: &mut Parser<'_>, pair: Pair) {
    let sign = tokens_range(p, pair.name + 1, pair.name + 3);
    report(p, sign, pair.ty.is_some());
}
