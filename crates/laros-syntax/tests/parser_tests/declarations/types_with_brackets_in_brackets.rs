//! What stands after `let a:` may be any type of TypeScript's, or one that's half written, with
//! brackets and strings of its own inside. The parser reads it to its end, however its brackets
//! lie: "a tree of the whole file, an error node where the text breaks off, and everything around
//! it intact" (Compiler → 10. The front end → The parser → Recovery).

use std::panic::catch_unwind;

use laros_diagnostics::{NoteId, messages::S153};

use crate::around::assert_none;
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

/// Fields with parameters. The message says to write each as one whose type is a function's, so it has
/// the field's type, the `§`, once more.
const WITH_PARAMETERS: [&str; 4] = [
    "record{§ l(",
    "record R { § a(number v) }\nrecord Below { string s }\n",
    "collection P from \"x/*.md\" { § a(number v) }\n",
    "interface I { § a(number v) }\n",
];

/// Asserts that a field may have each of `types`, written with a space between their parts: that's
/// an error, no text is lost, and the parser doesn't crash.
#[track_caller]
fn assert_fields_types(types: &[String]) {
    let mut wrong = Vec::new();
    for place in WITH_PARAMETERS {
        for ty in types {
            let input = place.replace('§', ty);
            match catch_unwind(|| check(Entry::File, &input).diags) {
                Ok(diags) if diags.is_empty() => wrong.push(format!("no error: {input:?}")),
                Ok(_) => {}
                Err(_) => wrong.push(format!("it crashes, or loses text: {input:?}")),
            }
        }
    }
    assert_none(&wrong, WITH_PARAMETERS.len() * types.len());
}

/// `( [ )` is one of them: its `)` closes the `(`, and not the `[` that's still open.
#[test]
fn the_type_of_a_field_with_parameters_may_have_any_brackets() {
    const PARTS: [&str; 14] = [
        "(", ")", "[", "]", "{", "}", "<", ">", ";", ",", "=>", "|", "Foo", "Array",
    ];
    let one = PARTS.map(str::to_owned).to_vec();
    let longer = |runs: &[String]| -> Vec<String> {
        let with_each = |run: &String| PARTS.map(|part| format!("{run} {part}"));
        runs.iter().flat_map(with_each).collect()
    };
    let two = longer(&one);
    let three = longer(&two);
    let types = [one, two, three].concat();
    assert_eq!(types.len(), 14 + 14 * 14 + 14 * 14 * 14);
    assert!(types.contains(&"( [ )".to_owned()));
    assert_fields_types(&types);
}

/// The type before the bracket isn't the first one in it: `( Foo ( ; Bar )`.
#[test]
fn a_bracket_may_stand_right_behind_a_type() {
    let mut types: Vec<String> = [
        "( a: readonly Optional ( ; User > { & } ) => p",
        "( Optional ( ; User > ) => p",
        "( ( => ( ; \"x\" ) )",
    ]
    .map(str::to_owned)
    .to_vec();
    for outer in ["(", "[", "{", "<"] {
        for before in ["Foo", "Optional", "string", "\"x\"", "=>"] {
            for inner in ["(", "[", "{", "<"] {
                for end in [";", ",", "|"] {
                    for within in ["Foo", "Array", "\"x\"", "&"] {
                        for close in [")", "]", "}", ">", "> ) => p"] {
                            types.push(format!("{outer} {before} {inner} {end} {within} {close}"));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(types.len(), 3 + 4 * 5 * 4 * 3 * 4 * 5);
    assert!(types.contains(&"( => ( ; & )".to_owned()));
    assert_fields_types(&types);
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
            S153 {
                found: "Foo<\"a\\q\"> & 'b'",
                why: NoteId::NoTypeOutOfAnother,
                fix: NoteId::DeclareRecordWithItsFields,
            },
            0..written.len(),
            written,
        )],
    );
}
