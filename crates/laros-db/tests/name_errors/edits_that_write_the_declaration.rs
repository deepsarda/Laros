//! What `laros fix` writes for a declaration with a slip leaves it with no error of that slip.
//! "The compiler never quietly changes what you wrote. Where it knows the fix, it's a compile error,
//! and `laros fix` writes the fix into your file": so an edit that does only a part of the advice,
//! and leaves a line with another error, isn't there.

use laros_diagnostics::words::Place::Between;
use laros_diagnostics::{
    NoteId,
    messages::{S006, S012, S174},
};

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
                    Over::InFront(_) | Over::TheMarkFrom(_) | Over::Behind => None,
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

fn twice(name: &str, declaration: &str) -> Expected {
    error(S174 {
        name,
        fix: NoteId::WriteType.with([declaration]),
    })
}

fn single_quotes() -> Expected {
    error(S006::Quotes {
        words: NoteId::SingleQuotes,
    })
    .rewritten_as("\"a\"")
}

/// `undefined` has an edit of its own behind a `:=`, so that each of the two errors says what mends it. The
/// line shows the first.
#[test]
fn undefined_is_written_as_null_together_with_the_sign_or_the_type_before_it() {
    for name in ["undefined", "nil"] {
        let of_the_sign = no_colon().rewritten_with(&format!(" {name}"), "= null");
        let errors = [of_the_sign, use_null(name)];
        let written = format!("string? c «:=» «{name}»");
        assert_errors(&[(PATH, &format!("{written}\n"))], &errors);
        let inside = format!("function void go() {{\n  {written}\n}}\n");
        assert_errors(&[(PATH, &inside)], &errors);
        assert_mended_in(&[
            (
                &format!("«string? e: string?» = {name}"),
                vec![
                    twice("e", "string? e = null")
                        .rewritten_with(&format!(" = {name}"), "string? e = null"),
                ],
            ),
            ("string? e = null", vec![]),
        ]);
    }
}

/// The value's own error writes the value, so the declaration's waits until that's done.
#[test]
fn a_value_with_an_edit_of_its_own_is_mended_before_its_declaration() {
    assert_mended_in(&[
        (
            "string f «:=»\n    «'a'»",
            vec![no_colon(), single_quotes()],
        ),
        (
            "string f «:=»\n    \"a\"",
            vec![no_colon().rewritten_as("=")],
        ),
        ("string f =\n    \"a\"", vec![]),
    ]);
    assert_mended_in(&[
        (
            "«string i: string» =\n    «'a'»",
            vec![twice("i", "string i = \"a\""), single_quotes()],
        ),
        (
            "«string i: string» =\n    \"a\"",
            vec![twice("i", "string i = \"a\"").rewritten_as("string i")],
        ),
        ("string i =\n    \"a\"", vec![]),
    ]);
}

/// Writing `=` alone would leave the value with an error, or the type without its `?`.
#[test]
fn a_declaration_that_one_edit_cant_mend_has_none() {
    let half = error(S012::NoDigitInFront { found: ".5" }).rewritten_as("0.5");
    assert_mended_in(&[
        ("number g «:=»\n    «.5»", vec![no_colon(), half]),
        ("number g «:=»\n    0.5", vec![no_colon().rewritten_as("=")]),
        ("number g =\n    0.5", vec![]),
    ]);
    for name in ["undefined", "nil"] {
        let both = [no_colon(), use_null(name)];
        assert_errors(&[(PATH, &format!("string c «:=» «{name}»\n"))], &both);
        assert_mended_in(&[(
            &format!("«string c: string» = {name}"),
            vec![twice("c", "string? c = null")],
        )]);
    }
}

#[test]
fn a_sign_or_a_type_that_is_the_only_mistake_is_mended_alone() {
    assert_mended_in(&[
        ("string j «:=» \"a\"", vec![no_colon().rewritten_as("=")]),
        ("string j = \"a\"", vec![]),
    ]);
    assert_mended_in(&[
        (
            "«string? k: string?» = \"a\"",
            vec![twice("k", "string? k = \"a\"").rewritten_as("string? k")],
        ),
        ("string? k = \"a\"", vec![]),
    ]);
}
