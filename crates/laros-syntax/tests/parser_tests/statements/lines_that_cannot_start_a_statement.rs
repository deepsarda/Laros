//! A line that starts with a token that only goes on from what came before, with nothing for it
//! to go on from: the `;` above ended the statement, the left side was deleted, or the call above
//! is closed (Language specification → Lexical structure → Statements and line breaks, rule 2). It's one error over the text up to where the next statement can start.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over `text`, whose first line is `shown`.
fn cannot_start(input: &str, text: &str, shown: &str) -> Diag {
    diag(
        Code::S077,
        at(input, text, 0),
        text,
        &format!("`{shown}` can't start a statement"),
        "Remove it, or complete the statement it belongs to.",
    )
}

#[test]
fn a_chain_goes_on_from_nothing_below_a_semicolon() {
    for (name, input, text) in [
        (
            "link_below_a_semicolon",
            "users;\n.map(f);\nc()\n",
            ".map(f)",
        ),
        (
            "links_below_a_semicolon",
            "x = users;\n  .map(f)\n  .first()\nc()\n",
            ".map(f)\n  .first()",
        ),
    ] {
        assert_parse(
            name,
            Entry::Body,
            input,
            &[cannot_start(input, text, ".map(f)")],
        );
    }
}

#[test]
fn a_value_whose_left_side_was_deleted_is_one_error_over_all_of_it() {
    for (name, input, text, shown) in [
        (
            "assignment_without_its_target",
            "= load()\n  .first()\nsave()\n",
            "= load()\n  .first()",
            "= load()",
        ),
        (
            "lambda_without_its_target",
            "= (number n) => n\nsave()\n",
            "= (number n) => n",
            "= (number n) => n",
        ),
    ] {
        assert_parse(
            name,
            Entry::Body,
            input,
            &[cannot_start(input, text, shown)],
        );
    }
}

/// "In a list over lines a comma ends an item's line", but the call's `)` ended the list.
#[test]
fn an_argument_below_a_call_that_is_closed_is_one_error() {
    let input = "f(a)\n  , b)\nc()\n";
    assert_parse(
        "argument_below_a_closed_call",
        Entry::Body,
        input,
        &[cannot_start(input, ", b)", ", b)")],
    );
}
