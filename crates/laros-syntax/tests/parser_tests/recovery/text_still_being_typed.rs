//! A file that ends in the middle of a statement, a header or a pattern, as every file does while
//! it's typed. The error is at the bracket that's never closed, or where the missing token goes
//! (Compiler → 10. The front end → The parser → Recovery, items 1 and 2), and what stands there
//! already is read.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S046, S103},
};

use crate::{Entry, assert_errors, assert_parse, at, behind, diag};

#[test]
fn a_pattern_that_ends_with_the_file_is_one_error_at_its_paren() {
    for input in ["Done(", "Open => 1\nDone(", "Open => 1\nDone(string s"] {
        assert_errors(
            Entry::MatchArms,
            input,
            &[diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 0),
                "(",
            )],
        );
    }
}

#[test]
fn a_setting_that_ends_with_the_file_lacks_its_value() {
    let input = "name: \"a\"\ntarget";
    assert_errors(
        Entry::Config,
        input,
        &[diag(
            S020::Colon {
                place: NoteId::AfterWord.with(["target"]),
            },
            behind(input, "target", 0),
            "",
        )],
    );
}

/// Each bracket is open for a reason of its own, so each is an error on its line, the outer ones first.
#[test]
fn every_bracket_open_at_the_end_is_an_error_at_it() {
    let input = "function void f() {\n  g(1,";
    assert_errors(
        Entry::File,
        input,
        &[
            diag(S021::Brace {}, at(input, "{", 0), "{"),
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 1),
                "(",
            ),
        ],
    );
    let input = "function void f() {\n  g(\n    {\n      a: 1,\n      b";
    assert_errors(
        Entry::File,
        input,
        &[
            diag(S021::Brace {}, at(input, "{", 0), "{"),
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 1),
                "(",
            ),
            diag(
                S021::Bracket {
                    open: "{",
                    close: "}",
                },
                at(input, "{", 1),
                "{",
            ),
            diag(
                S020::Colon {
                    place: NoteId::AfterWord.with(["b"]),
                },
                behind(input, "b", 0),
                "",
            ),
        ],
    );
    let input = "function void f(\n  List<";
    assert_errors(
        Entry::File,
        input,
        &[
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 0),
                "(",
            ),
            diag(S021::Types {}, at(input, "<", 0), "<"),
        ],
    );
    let input = "test \"t\" {\n  mock db";
    assert_parse(
        "typed_mock",
        Entry::File,
        input,
        &[
            diag(S021::Brace {}, at(input, "{", 0), "{"),
            diag(
                S020::Bracket {
                    missing: "=>",
                    place: NoteId::AfterWord.with(["db"]),
                },
                behind(input, "db", 0),
                "",
            ),
        ],
    );
}

/// The lines above the last are whole.
#[test]
fn a_hole_that_ends_with_the_file_is_one_error_at_its_opening() {
    let input = "string a = \"x\"\nstring b = \"a @{b ";
    assert_errors(
        Entry::File,
        input,
        &[diag(S046 { sign: "@{" }, at(input, "@{", 0), "@{")],
    );
}

#[test]
fn a_tag_typed_inside_another_on_its_line_is_one_error_and_the_outer_one_closes() {
    let input = "<div><sp\n</div>\n";
    assert_errors(
        Entry::Content,
        input,
        &[diag(S021::Tag {}, at(input, "<", 1), "<")],
    );
}

/// One name says too little to know what it lacks but its type.
#[test]
fn a_line_with_a_word_and_a_name_leaves_the_declaration_below_it_whole() {
    let input = "cookie x\nrecord Below { string b }\n";
    assert_parse(
        "typed_cookie",
        Entry::File,
        input,
        &[diag(
            S103 {
                name: "x",
                what: NoteId::Type,
                fix: NoteId::WriteItBeforeTheName.with(["string x"]),
            },
            at(input, "x", 0),
            "x",
        )],
    );
}
