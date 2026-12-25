//! "A `for` that produces markup must have a `key`" (Language specification → Statements, the
//! rules of `for`, rule 3), and an `@for` always does. One with none is one error at the `@for`,
//! whose fix writes the header with a key: the item's `id`, or the item itself when it's a
//! string, a number or a boolean, which has none. An item that may be `null`, a list or a map has
//! no key to suggest, so the fix leaves it open: `key …`. The rest of the loop reads as usual.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S065, S126},
};

use crate::recovery::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, diag};

fn no_key(input: &str, nth: usize, header: &str) -> Diag {
    diag(
        S126 {
            example: format!("@for ({header}) {{ … }}"),
        },
        at(input, "@for", nth),
        "@for",
    )
}

macro_rules! one_for_with_no_key {
    ($($(#[$note:meta])* $name:ident: $input:literal, $header:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[no_key(input, 0, $header)],
            );
        }
    )*};
}

one_for_with_no_key! {
    /// The spec's own case.
    a_for_over_records_with_no_key: "<ul>@for (Todo t of todos) { <li>@{t.title}</li> }</ul>\n",
        "Todo t of todos; key t.id";
    a_for_over_strings_with_no_key: "<ul>@for (string s of names) { <li>@{s}</li> }</ul>\n",
        "string s of names; key s";
    a_for_over_numbers_with_no_key: "<ul>@for (number n of ns) { <li>@{n}</li> }</ul>\n",
        "number n of ns; key n";
    a_for_over_a_calls_answer_with_no_key: "<ul>@for (Row r of rows(1)) { <li>a</li> }</ul>\n",
        "Row r of rows(1); key r.id";
    /// "Code it tells you to write stands there whole, up to 300 characters, since people copy it"
    /// (Compiler → 12. Diagnostics → How a message's text is put together, rule 4).
    a_for_over_a_long_list_with_no_key:
        "<ul>@for (Row r of rows.filter((Row r) => r.open && r.owner == me && !r.hidden && r.due < today)) { <li>a</li> }</ul>\n",
        "Row r of rows.filter((Row r) => r.open && r.owner == me && !r.hidden && r.due < today); key r.id";
    a_for_with_no_key_over_lines: "<ul>@for (\n  Row r of rows\n) { <li>a</li> }</ul>\n",
        "Row r of rows; key r.id";
}

// None of these has an `id`, and none is a key itself.
one_for_with_no_key! {
    a_for_over_strings_that_may_be_null_with_no_key:
        "<ul>@for (string? s of names) { <li>@{s}</li> }</ul>\n", "string? s of names; key …";
    a_for_over_records_that_may_be_null_with_no_key:
        "<ul>@for (Row? r of rows) { <li>a</li> }</ul>\n", "Row? r of rows; key …";
    a_for_over_lists_with_no_key:
        "<ul>@for (List<string> s of names) { <li>a</li> }</ul>\n",
        "List<string> s of names; key …";
    a_for_over_maps_with_no_key:
        "<ul>@for (Map<string, number> m of maps) { <li>a</li> }</ul>\n",
        "Map<string, number> m of maps; key …";
}

/// The missing block is the one mistake: with no rows written there's nothing for a key to tell
/// apart.
#[test]
fn a_for_with_neither_a_key_nor_a_block_is_only_the_missing_block() {
    for (name, input, found, nth) in [
        (
            "for_with_no_key_and_no_block_before_a_closing_tag",
            "<ul>@for (Todo t of todos)</ul>\n<p>a</p>\n",
            "<",
            1,
        ),
        (
            "for_with_no_key_and_no_block_before_an_element",
            "<ul>@for (Todo t of todos) <li>a</li></ul>\n",
            "<",
            1,
        ),
        (
            "for_with_no_key_and_no_block_before_text",
            "<ul>@for (Todo t of todos) x</ul>\n",
            "x",
            0,
        ),
    ] {
        assert_parse(
            name,
            Entry::Content,
            input,
            &[diag(
                S020 {
                    expected: NoteId::Quoted.with(["{"]),
                    found: NoteId::Quoted.with([found]),
                    fix: NoteId::AddHere.with([NoteId::Quoted.with(["{"])]),
                },
                behind_the_token_before(input, found, nth),
                "",
            )],
        );
    }
}

#[test]
fn two_fors_with_no_key_are_one_error_each() {
    let input = concat!(
        "<ul>@for (Row r of rows) { <li>a</li> }</ul>\n",
        "<ol>@for (string s of names) { <li>b</li> }</ol>\n",
    );
    assert_parse(
        "two_fors_with_no_key",
        Entry::Content,
        input,
        &[
            no_key(input, 0, "Row r of rows; key r.id"),
            no_key(input, 1, "string s of names; key s"),
        ],
    );
}

/// The `;` promises a key, so what's missing is told at its place, and only there.
#[test]
fn a_semicolon_with_no_key_after_it_is_one_error_there() {
    let input = "<ul>@for (Row r of rows;) { <li>a</li> }</ul>\n";
    assert_parse(
        "for_with_nothing_after_its_semicolon",
        Entry::Content,
        input,
        &[diag(
            S020 {
                expected: NoteId::Quoted.with(["key"]),
                found: NoteId::Quoted.with([")"]),
                fix: NoteId::AddHere.with([NoteId::Quoted.with(["key"])]),
            },
            behind_the_token_before(input, ")", 0),
            "",
        )],
    );
}

#[test]
fn a_key_with_no_value_is_one_error_behind_the_word_key() {
    let input = "<ul>@for (Row r of rows; key) { <li>a</li> }</ul>\n";
    assert_parse(
        "for_with_a_key_and_no_value",
        Entry::Content,
        input,
        &[diag(
            S065 {
                sign: "key",
                what: NoteId::MissingValue,
            },
            behind_the_token_before(input, ")", 0),
            "",
        )],
    );
}

/// A header broken before its key has its own error, and no second one for the key.
#[test]
fn a_for_whose_list_is_missing_is_only_that_error() {
    let input = "<ul>@for (Row r of) { <li>a</li> }</ul>\n";
    assert_parse(
        "for_with_no_list_and_no_key",
        Entry::Content,
        input,
        &[diag(
            S065 {
                sign: "of",
                what: NoteId::MissingValue,
            },
            behind_the_token_before(input, ")", 0),
            "",
        )],
    );
}

/// With a key of either kind, and a plain `for` in a handler, which shows no rows.
#[test]
fn fors_that_need_no_error_are_clean() {
    assert_parse(
        "fors_with_a_key",
        Entry::Content,
        concat!(
            "<ul>@for (Row r of rows; key r.id) { <li>a</li> }</ul>\n",
            "<ul>@for (\n  string s of names;\n  key s\n) { <li>b</li> }</ul>\n",
            "<button on:click=@{() => { for (Row r of rows) { save(r) } }}>c</button>\n",
        ),
        &[],
    );
}
