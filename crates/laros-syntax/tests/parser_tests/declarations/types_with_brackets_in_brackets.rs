//! What stands after `let a:` may be any type of TypeScript's, or one that's half written, with
//! brackets and strings of its own inside. The parser reads it to its end, however its brackets
//! lie: "a tree of the whole file, an error node where the text breaks off, and everything around
//! it intact" (Compiler → 10. The front end → The parser → Recovery).

use laros_diagnostics::Code;

use crate::{Entry, assert_parse, check, diag};

/// Parts of a type: each bracket, strings whose text no Laros string has, and what joins types.
const PIECES: [&str; 13] = [
    "<", ">", "(", ")", "[", "]", "{", "}", "\"a\\q\"", "'b'", "&", "|", "Foo",
];

/// `check` asserts that no text is lost. Each of these is a `let`, so none is without an error.
#[test]
fn a_type_with_any_brackets_and_strings_is_read_to_its_end() {
    let mut runs = vec![String::new()];
    let mut last = runs.clone();
    for _ in 0..3 {
        last = last
            .iter()
            .flat_map(|run| PIECES.iter().map(move |piece| format!("{run}{piece}")))
            .collect();
        runs.extend(last.iter().cloned());
    }
    assert_eq!(runs.len(), 1 + 13 + 13 * 13 + 13 * 13 * 13);
    for (entry, text) in [
        (Entry::Body, "let a: § = 1\ny = 2\n"),
        (Entry::Body, "let a: Foo<§> = 1\ny = 2\n"),
        (Entry::File, "const { a }: § = b\nrecord R { string s }\n"),
        (Entry::Content, "<p title=\"@{let a: §}\">x</p>\n<b>y</b>\n"),
    ] {
        for run in &runs {
            let input = text.replace('§', run);
            assert_ne!(check(entry, &input).diags, [], "{input:?}");
        }
    }
}

#[test]
fn a_type_with_very_many_brackets_in_brackets_is_read_to_its_end() {
    let many = 10_000;
    for (open, close) in [
        ("<", ">"),
        ("(", ")"),
        ("[", "]"),
        ("{", "}"),
        ("([{<", ">}])"),
    ] {
        for closed in [many, many / 2, 0] {
            let ty = format!("{}\"a\\q\"{}", open.repeat(many), close.repeat(closed));
            for input in [
                format!("let a: {ty} = 1\ny = 2\n"),
                format!("let a: Foo<{ty}> & 'b' = 1\ny = 2\n"),
            ] {
                assert_ne!(
                    check(Entry::Body, &input).diags,
                    [],
                    "{open:?}, {closed} closed"
                );
            }
        }
    }
}

/// The advice replaces the whole type, so the strings in it have no errors of their own.
#[test]
fn a_type_joined_to_a_string_is_one_error_and_the_line_below_stays() {
    let input = "let a: Foo<\"a\\q\"> & 'b' = 1\ny = 2\n";
    let written = "let a: Foo<\"a\\q\"> & 'b'";
    assert_parse(
        "type_with_strings_joined_by_an_ampersand",
        Entry::Body,
        input,
        &[diag(
            Code::S153,
            0..written.len(),
            written,
            "`Foo<\"a\\q\"> & 'b'` isn't a type: Laros doesn't make one type out of another",
            "Declare a record with the fields it has.",
        )],
    );
}
