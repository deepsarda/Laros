//! A parse's errors are in the order of the text they're about. They're found in another order: a
//! character the lexer refuses when its token is read, and an opening never closed only once what it
//! holds has been, by the second parse.

use laros_diagnostics::{
    NoteId,
    messages::{S006, S020, S021},
};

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
                S006 {
                    found: "'x'",
                    words: NoteId::SingleQuotes,
                    right: "\"x\"",
                },
                at(input, "'x'", 0),
                "'x'",
            )
            .safe("\"x\""),
            diag(
                S021 {
                    open: "{",
                    close: NoteId::CloseBlock,
                },
                at(input, "{", 1),
                "{",
            ),
            diag(
                S020 {
                    expected: NoteId::EitherQuoted.with([",", ")"]),
                    found: NoteId::Quoted.with(["b"]),
                    fix: NoteId::AddHere.with([NoteId::EitherQuoted.with([",", ")"])]),
                },
                behind_the_token_before(input, "b", 0),
                "",
            ),
            diag(
                S006 {
                    found: "`y`",
                    words: NoteId::Backticks,
                    right: "\"y\"",
                },
                at(input, "`y`", 0),
                "`y`",
            )
            .safe("\"y\""),
            diag(
                S020 {
                    expected: NoteId::EitherQuoted.with([",", ")"]),
                    found: NoteId::Quoted.with(["2"]),
                    fix: NoteId::AddHere.with([NoteId::EitherQuoted.with([",", ")"])]),
                },
                behind_the_token_before(input, "2", 0),
                "",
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
                S020 {
                    expected: NoteId::AName,
                    found: NoteId::Quoted.with(["{"]),
                    fix: NoteId::AddHere.with([NoteId::AName]),
                },
                behind_the_token_before(input, "{", 0),
                "",
            ),
            diag(
                S021 {
                    open: "{",
                    close: NoteId::Quoted.with(["}"]),
                },
                at(input, "{", 0),
                "{",
            ),
        ],
    );
}
