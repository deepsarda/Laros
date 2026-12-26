//! Recovery skips a string as one token: a `//`, a `'` or a brace inside a string is never
//! read as code, so it gives no S003, S006 or bracket error of its own.

use laros_diagnostics::{
    Code, NoteId,
    messages::{S020, S072},
};

use crate::{Entry, assert_errors, at, check, diag};

#[test]
fn a_url_in_a_string_in_a_stray_top_level_block_is_not_a_comment() {
    let input = "{ \"see http://example.com\" }\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(S072::ToDo {}, 0..input.len() - 1, input.trim_end())],
    );
}

#[test]
fn an_apostrophe_in_a_string_in_a_stray_top_level_block_is_not_a_quote() {
    let input = "{ \"it's\" }\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(S072::ToDo {}, 0..input.len() - 1, input.trim_end())],
    );
}

#[test]
fn a_string_where_a_field_belongs_is_one_error_and_its_slashes_are_text() {
    let input = "record R {\n  number a\n  \"oops // here\"\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(
            S020::Leftover {
                found: NoteId::ThisText,
            },
            at(input, "\"oops // here\"", 0),
            "\"oops // here\"",
        )],
    );
}

/// "Writes `"` at the line's end, where nothing but the text follows": behind a bracket, a `,` or a `;`, the text
/// was meant to end before it.
#[test]
fn the_quick_fix_of_a_string_left_open_writes_its_quote_only_where_the_text_ends() {
    for (line, mended) in [
        ("s = \"a b", Some("s = \"a b\"")),
        ("s = \"a b.  ", Some("s = \"a b.\"  ")),
        ("s = \"a b <!-- c -->", Some("s = \"a b\" <!-- c -->")),
        ("s = \"", None),
        ("f(\"a b)", None),
        ("x = [\"a b]", None),
        ("x = [\"a b,", None),
        ("s = \"a b;", None),
        ("if (s == \"a b) {", None),
        ("f(() => { g(\"a b) }", None),
    ] {
        let input = format!("{line}\ny = 1\n");
        let found = check(Entry::Body, &input).found;
        let error = found.iter().find(|error| error.code == Code::S007);
        let error = error.expect("a string left open");
        let written = error.not_safe.as_deref().map(|written| {
            let over = error.over.clone().expect("a place at the line's end");
            [&line[..over.start], written, &line[over.end..]].concat()
        });
        assert_eq!(written.as_deref(), mended, "{line:?}");
    }
}
