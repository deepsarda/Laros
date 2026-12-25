//! A string left open ends at its line, with what it swallowed there (Compiler → 10. The front
//! end → The parser → Recovery, item 3), and the lines below are read as they'd be without it.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S021, S156},
};

use crate::recovery::open_strings_in_brackets::left_open;
use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_call_in_a_hole_swallows_the_closing_tag_of_its_line_and_the_component_stays_whole() {
    let input = "component A() {\n  <p>@{f(\"abc)}</p>\n}\nrecord R { string s }\n";
    assert_parse(
        "open_string_in_the_last_hole_of_a_component",
        Entry::File,
        input,
        &[left_open(input, 0)],
    );
}

#[test]
fn a_pages_title_still_being_typed_leaves_the_page_its_brace() {
    let input = "page P() {\n  head { title: \"\n}\nrecord R { string s }\n";
    assert_parse(
        "typed_title_of_a_page",
        Entry::File,
        input,
        &[left_open(input, 0)],
    );
}

/// The `(` of the first line is the string's; the second line's is its own mistake.
#[test]
fn a_call_left_open_on_the_line_below_is_a_mistake_of_its_own() {
    let input = "f(\"abc\nx = g(b, c\nd()\n";
    assert_parse(
        "open_call_below_an_open_string",
        Entry::Body,
        input,
        &[
            left_open(input, 0),
            diag(
                S021 {
                    open: "(",
                    close: NoteId::Quoted.with([")"]),
                },
                at(input, "(", 1),
                "(",
            ),
        ],
    );
}

/// The word of JavaScript and the open string are two mistakes.
#[test]
fn a_let_with_an_open_string_leaves_the_declaration_below_it() {
    let input = "let a =\n  \"x\nstring? ok = null\n";
    assert_parse(
        "let_with_an_open_string",
        Entry::File,
        input,
        &[
            diag(
                S156 {
                    word: "let",
                    fix: NoteId::WriteOneLike
                        .with([Arg::from(NoteId::AType), Arg::from("string a")]),
                },
                at(input, "let", 0),
                "let",
            ),
            left_open(input, 0),
        ],
    );
}
