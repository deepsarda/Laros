//! A parse's errors are in the order of the text they're about. They're found in another order: a
//! character the lexer refuses when its token is read, and an opening never closed only once what it
//! holds has been, by the second parse.

use laros_diagnostics::Code;

use super::{assert_the_first_is_shown, behind_the_token_before};
use crate::{Entry, assert_parse, at, diag};

/// An error of the lexer, of the grammar and of the second parse's `{`, which starts before the
/// two it holds and is found after them.
#[test]
fn a_block_never_closed_comes_before_the_errors_inside_it_and_after_those_above_it() {
    let input = concat!(
        "component Price(Product p) {\n",
        "  string a = 'x'\n",
        "  if (open) {\n",
        "    g(a b)\n",
        "    string c = `y`\n",
        "  <button>Buy</button>\n",
        "  k(1 2)\n",
        "}\n",
    );
    assert_parse(
        "errors_of_the_lexer_the_grammar_and_the_second_parse",
        Entry::File,
        input,
        &[
            diag(
                Code::S006,
                at(input, "'x'", 0),
                "'x'",
                "strings use double quotes, and 'x' uses single ones",
                "Write \"x\". laros fix writes it.",
            )
            .safe("\"x\""),
            diag(
                Code::S021,
                at(input, "{", 1),
                "{",
                "this `{` is never closed",
                "Close it with `}` where its block ends.",
            ),
            diag(
                Code::S020,
                behind_the_token_before(input, "b", 0),
                "",
                "expected `,` or `)`, found `b`",
                "Add `,` or `)` here.",
            ),
            diag(
                Code::S006,
                at(input, "`y`", 0),
                "`y`",
                "strings use double quotes, and `y` uses backticks",
                "Write \"y\". laros fix writes it.",
            )
            .safe("\"y\""),
            diag(
                Code::S020,
                behind_the_token_before(input, "2", 0),
                "",
                "expected `,` or `)`, found `2`",
                "Add `,` or `)` here.",
            ),
        ],
    );
}

/// Two mistakes at one opening: the name missing before it, which stands first, and that it's never
/// closed.
#[test]
fn a_name_missing_before_a_brace_is_shown_before_that_the_brace_is_never_closed() {
    let input = "record {\n";
    assert_the_first_is_shown(
        "a_name_missing_before_a_brace_never_closed",
        Entry::File,
        input,
        &[
            diag(
                Code::S020,
                behind_the_token_before(input, "{", 0),
                "",
                "expected a name, found `{`",
                "Add a name here.",
            ),
            diag(
                Code::S021,
                at(input, "{", 0),
                "{",
                "this `{` is never closed",
                "Close it with `}`.",
            ),
        ],
    );
}
