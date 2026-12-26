//! What `laros fix` writes for a declaration with a slip leaves it with no error of that slip.
//! "The compiler never quietly changes what you wrote. Where it knows the fix, it's a compile error,
//! and `laros fix` writes the fix into your file".

use laros_diagnostics::{NoteId, messages::S006, words::Place::Between};

use crate::{Expected, Over, assert_errors, error, not_laros, of_word};

const PATH: &str = "lib/a.lr";

/// `marked` once `laros fix` has written what the errors at its marks say.
fn after_the_edits(marked: &str, errors: &[Expected]) -> String {
    let mut parts = marked.split('«');
    let mut text = String::from(parts.next().expect("a first part"));
    for (part, e) in parts.zip(errors) {
        let (at, rest) = part.split_once('»').expect("a mark that's closed");
        match &e.rewrite {
            Some(new) => {
                text.push_str(new);
                let behind = match &e.over {
                    Over::TheMark => Some(rest),
                    Over::TheMarkAnd(beside) => rest.strip_prefix(beside),
                    Over::InFront(_)
                    | Over::TheMarkFrom(_)
                    | Over::Around(..)
                    | Over::TheEnd(_)
                    | Over::Behind => None,
                };
                text.push_str(behind.expect("what it replaces, from the mark on"));
            }
            None => {
                text.push_str(at);
                text.push_str(rest);
            }
        }
    }
    text
}

/// Asserts that each of `steps`, a declaration and its errors, is what `laros fix` writes for the
/// one before it, as a file's constant and in a function, and that nothing is left for it after the
/// last.
#[track_caller]
fn assert_mended_in(steps: &[(&str, Vec<Expected>)]) {
    for (n, (written, errors)) in steps.iter().enumerate() {
        println!("{written}");
        assert_errors(&[(PATH, &format!("{written}\n"))], errors);
        let inside = format!("function void go() {{\n  {written}\n}}\n");
        assert_errors(&[(PATH, &inside)], errors);
        let mended = after_the_edits(written, errors);
        match steps.get(n + 1) {
            Some((next, _)) => assert_eq!(mended, next.replace(['«', '»'], "")),
            None => assert_eq!(mended, written.replace(['«', '»'], ""), "one more step"),
        }
    }
}

fn no_colon() -> Expected {
    of_word(":=", Between)
}

fn use_null(name: &str) -> Expected {
    not_laros(name).rewritten_as("null")
}

fn single_quotes() -> Expected {
    error(S006::Quotes {
        words: NoteId::SingleQuotes,
    })
    .rewritten_as("\"a\"")
}

/// `undefined` and `nil` have an error of their own behind a `:=`, and each quick fix mends its own.
#[test]
fn undefined_behind_the_sign_is_written_as_null_by_a_quick_fix_of_its_own() {
    for name in ["undefined", "nil"] {
        let errors = vec![no_colon().rewritten_as("="), use_null(name)];
        let written = format!("string? c «:=» «{name}»");
        assert_mended_in(&[(&written, errors), ("string? c = null", vec![])]);
    }
}

#[test]
fn a_value_with_an_edit_of_its_own_is_mended_together_with_the_sign_before_it() {
    assert_mended_in(&[
        (
            "string f «:=»\n    «'a'»",
            vec![no_colon().rewritten_as("="), single_quotes()],
        ),
        ("string f =\n    \"a\"", vec![]),
    ]);
}

#[test]
fn a_sign_that_is_the_only_mistake_is_mended_alone() {
    assert_mended_in(&[
        ("string j «:=» \"a\"", vec![no_colon().rewritten_as("=")]),
        ("string j = \"a\"", vec![]),
    ]);
}
