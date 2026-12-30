//! "A `for` that produces markup must have a `key`" (Language specification → Statements, the
//! rules of `for`, rule 3), and an `@for` always does. One with none is one error at the `@for`,
//! whatever its items are. The rest of the loop reads as usual.

use laros_diagnostics::{
    NoteId,
    messages::{S065, S126},
};
use laros_syntax::SyntaxKind;

use super::{no_braces, no_braces_around};
use crate::reads_as::without_trivia;
use crate::recovery::{assert_the_first_is_shown, behind_the_token_before};
use crate::{Diag, Entry, assert_errors, assert_parse, at, check, diag};

fn no_key(input: &str, nth: usize) -> Diag {
    diag(S126 { word: "@for" }, at(input, "@for", nth), "@for")
}

fn no_key_for(input: &str) -> Diag {
    diag(S126 { word: "for" }, at(input, "for", 0), "for")
}

macro_rules! one_for_with_no_key {
    ($($(#[$note:meta])* $name:ident: $input:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(
                Entry::Content,
                input,
                &[no_key(input, 0)],
            );
        }
    )*};
}

one_for_with_no_key! {
    /// The spec's own case.
    a_for_over_records_with_no_key: "<ul>@for (Todo t of todos) { <li>@{t.title}</li> }</ul>\n";
    a_for_over_strings_with_no_key: "<ul>@for (string s of names) { <li>@{s}</li> }</ul>\n";
    a_for_with_no_key_over_lines: "<ul>@for (\n  Row r of rows\n) { <li>a</li> }</ul>\n";
}

/// "Where a block sits decides it, never what it holds" (Markup → Markup statements): the body of a component, a page or a
/// layout produces markup, and so does each branch, arm and loop directly in one. So a `for` there needs its `key` with
/// or without the `@`.
#[test]
fn a_for_directly_in_a_body_that_produces_markup_needs_a_key() {
    let bodies = [
        "for (Row r of rows) { <p>a</p> }",
        "for (Row r of rows) { r.name }",
        "for (Row r of rows) { <p>a</p> }\n  <p>b</p>",
        "if (open) { for (Row r of rows) { <p>a</p> } }",
        "if (open) { <p>b</p> } else { for (Row r of rows) { <p>a</p> } }",
        "match (plan) {\n    Free => for (Row r of rows) { <p>a</p> }\n    Pro => <p>b</p>\n  }",
        "match (plan) {\n    Free => { for (Row r of rows) { <p>a</p> } }\n    Pro => <p>b</p>\n  }",
        "<div>@if (open) { for (Row r of rows) { <p>a</p> } }</div>",
    ];
    for owner in [
        "component A(List<Row> rows)",
        "page A()",
        "layout A(Markup children)",
    ] {
        for body in bodies {
            let input = format!("{owner} {{\n  {body}\n}}\n");
            assert_errors(Entry::File, &input, &[no_key_for(&input)]);
            let mended = input.replace("of rows)", "of rows; key r.id)");
            assert_errors(Entry::File, &mended, &[]);
        }
    }
}

/// Neither the body of a function, a lambda or a `while` produces markup, nor an `if` that's used as a value.
#[test]
fn a_for_in_code_that_shows_nothing_needs_no_key() {
    for body in [
        "function void f() { for (Row r of rows) { save(r) } }\n  <p>a</p>",
        "function void f() { if (open) { for (Row r of rows) { save(r) } } }\n  <p>a</p>",
        "function void f() { while (open) { for (Row r of rows) { save(r) } } }\n  <p>a</p>",
        "effect { for (Row r of rows) { save(r) } }\n  <p>a</p>",
        "number n = if (open) {\n    mut number sum = 0\n    for (Row r of rows) { sum += r.n }\n    sum\n  } else { 0 }\n  <p>@{n}</p>",
        "<button on:click=@{() => { for (Row r of rows) { save(r) } }}>a</button>",
    ] {
        let input = format!("component A(List<Row> rows) {{\n  {body}\n}}\n");
        assert_errors(Entry::File, &input, &[]);
    }
}

/// The missing block is the one mistake: with no rows written there's nothing for a key to tell
/// apart.
#[test]
fn a_for_with_neither_a_key_nor_a_block_is_only_the_missing_block() {
    for input in [
        "<ul>@for (Todo t of todos)</ul>\n<p>a</p>\n",
        "<ul>@for (Todo t of todos) x</ul>\n",
    ] {
        let expected = [no_braces(input, "@for (Todo t of todos)", "@for")];
        assert_errors(Entry::Content, input, &expected);
    }
}

/// An element is the block, which lacks only its braces, so the loop needs a key too.
#[test]
fn a_for_with_no_key_around_an_element_with_no_braces_has_both_mistakes_and_shows_the_key() {
    let input = "<ul>@for (Todo t of todos) <li>a</li></ul>\n";
    assert_the_first_is_shown(
        "for_with_no_key_and_no_braces_around_an_element",
        Entry::Content,
        input,
        &[
            no_key(input, 0),
            no_braces_around(input, "@for (Todo t of todos)", "@for", "<li>a</li>"),
        ],
    );
}

#[test]
fn two_fors_with_no_key_are_one_error_each() {
    let input = concat!(
        "<ul>@for (Row r of rows) { <li>a</li> }</ul>\n",
        "<ol>@for (string s of names) { <li>b</li> }</ol>\n",
    );
    assert_errors(Entry::Content, input, &[no_key(input, 0), no_key(input, 1)]);
}

#[test]
fn a_key_with_no_value_is_one_error_behind_the_word_key() {
    let input = "<ul>@for (Row r of rows; key) { <li>a</li> }</ul>\n";
    assert_errors(
        Entry::Content,
        input,
        &[diag(
            S065::Value {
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
    assert_errors(
        Entry::Content,
        input,
        &[diag(
            S065::Value {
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

/// Loops with `§` for the key.
const LOOPS: [(Entry, &str); 3] = [
    (
        Entry::Content,
        "<ul>@for (Row r of rows; §) { <li>a</li> }</ul>\n<p>b</p>\n",
    ),
    (
        Entry::File,
        "component A() {\n  <ul>\n    @for (\n      Row r of rows;\n      §\n    ) {\n      <li>a</li>\n    }\n  </ul>\n}\nnumber n = 1\n",
    ),
    (Entry::Body, "for (Row r of rows; §) { a() }\nb()\n"),
];

/// `key` takes any value, so one in parentheses, and a call of a function that's named `track`.
#[test]
fn a_key_in_parentheses_and_a_call_of_a_function_named_track_are_keys() {
    for (key, meant) in [
        ("key(r.id)", "key (r.id)"),
        ("key(r).id", "key (r).id"),
        ("key track(r.id)", "key\n    track(r.id)"),
        ("key track", "key\n    track"),
        ("key track.id", "key\n    track.id"),
    ] {
        for (entry, place) in LOOPS {
            let input = place.replace('§', key);
            let checked = check(entry, &input);
            let spaced = check(entry, &place.replace('§', meant));
            assert_eq!(checked.diags, [], "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()),
                without_trivia(&spaced.root()),
                "{input:?}"
            );
            assert_eq!(checked.count(SyntaxKind::FOR_KEY), 1, "{input:?}");
        }
    }
}

#[test]
fn loops_with_a_key_and_names_like_track_and_index_have_no_error() {
    assert_parse(
        "loops_with_a_key_and_names_like_track",
        Entry::File,
        concat!(
            "component A(List<Track> tracks, Track track, number index) {\n",
            "  mut number i = index\n",
            "  Track first = track(track, index)\n",
            "  track.play()\n",
            "  <ul>@for (Track t of tracks; key t.id) { <li>@{t.name}</li> }</ul>\n",
            "  <ul>@for (Track track of tracks; key track.id) { <li>@{track.name}</li> }</ul>\n",
            "  <ul>@for (Track track of tracks; key track(track)) { <li>a</li> }</ul>\n",
            "  <ul>\n",
            "    @for (number i of List.range(0, tracks.length); key i) {\n",
            "      <li>@{tracks[i].name}</li>\n",
            "    }\n",
            "  </ul>\n",
            "  <ul>@for (number index of List.range(0, 3); key tracks[index].id) { <li>b</li> }</ul>\n",
            "}\n",
            "function void f(List<Track> tracks, Track track) {\n",
            "  for (Track t of tracks) { t.play() }\n",
            "  for (Track track of tracks; key track.id) { track.play() }\n",
            "}\n",
        ),
        &[],
    );
}
