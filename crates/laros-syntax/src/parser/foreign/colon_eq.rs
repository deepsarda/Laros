//! `:=`, which Go and Python write where Laros has a `=`: a row of the table of words.
//!
//! Before a value it declares a name in Go, and gives an existing one a value in Python. What stands before
//! it tells which: behind a type or a member, `number total := 5` and `user.name := "a"`, a `=` is all
//! that's to be written, and the quick fix writes it.

use laros_base::TextRange;
use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::pair::Pair;
use crate::parser::foreign::report::edit_as_advised;
use crate::parser::foreign::stands::Stands;
use crate::parser::foreign::type_at::tokens_range;

/// Whether a `:=` stands at lookahead token `n`. No valid code has one after a value.
pub(crate) fn at_colon_eq(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::COLON
        && !p.nth_break_before(n)
        && p.nth(n + 1) == SyntaxKind::EQ
        && p.nth_is_contiguous_with_prev(n + 1)
}

/// Reports the `:=` at `at`, with the quick fix `edit`: a text in place of that of a range.
fn report(p: &mut Parser<'_>, at: TextRange, edit: Option<(TextRange, String)>) {
    match edit {
        Some(change) => p.error_of_word_with_changes(":=", Place::Between, at, [change]),
        None => p.error_of_word(":=", Place::Between, at),
    }
}

/// Takes the `:` of a `:=` at the cursor, if one stands there after an assignment's target, with its
/// error, and leaves the `=`. One that declares a new name is part of a [`Pair`].
pub(crate) fn refuse_colon_of_assignment(p: &mut Parser<'_>) {
    refuse_colon_of_statement(p, Stands::Freely);
}

/// [`refuse_colon_of_assignment`] in a statement that `stands` there.
pub(crate) fn refuse_colon_of_statement(p: &mut Parser<'_>, stands: Stands) {
    if !at_colon_eq(p, 0) {
        return;
    }
    let sign = tokens_range(p, 0, 2);
    match stands {
        Stands::Freely => report(p, sign, Some((sign, "=".to_owned()))),
        // An arm holds an assignment only in braces, so a `=` alone isn't enough.
        Stands::InAnArm => report(p, sign, None),
        // Markup's code changes no variable, however that's written: the grammar's check reports the
        // whole assignment (`S031`).
        Stands::InAnInsertion => {}
    }
    let colon = p.start();
    p.bump();
    colon.complete(p, SyntaxKind::ERROR);
}

/// Reports the `:=` of `pair`, whose type in Laros is `ty` and which `example` writes up to its name.
/// `may_stand` is whether the declaration may stand where it's written.
pub(super) fn report_colon_value(
    p: &mut Parser<'_>,
    pair: Pair,
    ty: Option<&LarosType>,
    example: &str,
    may_stand: bool,
) {
    let sign = tokens_range(p, pair.name + 1, pair.name + 3);
    // With a `=` alone it's right only with a type and a value that are written as in Laros.
    let is_told = may_stand && ty.is_some_and(|ty| !ty.changed) && !example.contains(" = ");
    let edit = if is_told {
        edit_as_advised(p, pair, sign, "=")
    } else {
        None
    };
    report(p, sign, edit);
}
