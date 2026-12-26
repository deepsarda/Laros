//! A line that starts with a token that only goes on from what came before, with nothing for it
//! to go on from: the `;` above ended the statement, the left side was deleted, or the call above
//! is closed (Language specification → Lexical structure → Statements and line breaks, rule 2). It's one error over the text up to where the next statement can start.

use laros_diagnostics::{NoteId, messages::S020};

use crate::{Diag, Entry, assert_errors, at, diag};

/// The error over `text`. Its quick fix takes that out, with the spaces in front of it on its line. Over several
/// lines there's none.
fn cannot_start(input: &str, text: &str) -> Diag {
    let place = at(input, text, 0);
    let from = input[..place.start].trim_end_matches(' ').len();
    let found = NoteId::This;
    let error = diag(S020::Leftover { found }, place.clone(), text);
    if text.contains('\n') {
        return error;
    }
    if from == place.start {
        error.not_safe("")
    } else {
        error.not_safe_over(from..place.end, "")
    }
}

#[test]
fn a_chain_goes_on_from_nothing_below_a_semicolon() {
    for (input, text) in [
        ("users;\n.map(f);\nc()\n", ".map(f)"),
        (
            "x = users;\n  .map(f)\n  .first()\nc()\n",
            ".map(f)\n  .first()",
        ),
    ] {
        assert_errors(Entry::Body, input, &[cannot_start(input, text)]);
    }
}

#[test]
fn a_value_whose_left_side_was_deleted_is_one_error_over_all_of_it() {
    for (input, text) in [
        ("= load()\n  .first()\nsave()\n", "= load()\n  .first()"),
        ("= (number n) => n\nsave()\n", "= (number n) => n"),
    ] {
        assert_errors(Entry::Body, input, &[cannot_start(input, text)]);
    }
}

/// "In a list over lines a comma ends an item's line", but the call's `)` ended the list.
#[test]
fn an_argument_below_a_call_that_is_closed_is_one_error() {
    let input = "f(a)\n  , b)\nc()\n";
    assert_errors(Entry::Body, input, &[cannot_start(input, ", b)")]);
}
