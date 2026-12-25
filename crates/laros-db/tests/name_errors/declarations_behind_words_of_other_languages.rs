//! "`private function void save()`, `public static function …`, `pub`, `internal`, `default` and other
//! such words, before any declaration": "it's one error over the words, and the declaration counts as
//! declared" (Language specification → Declarations → The order of parts). So the uses of
//! its name have no error of their own.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S150, S156},
};

use crate::types_of_other_languages::write_instead;
use crate::{Expected, assert_declares, assert_errors, error, no_type, unknown};

/// The error for the words `written`, which says to write `instead`.
fn has_no(written: &str, instead: impl Into<Arg>) -> Expected {
    error(S156 {
        word: written,
        fix: instead,
    })
}

/// Asserts that `declaration`, with marks around what its error is about, has the one error `expected`,
/// and that it alone declares the names marked in `used`.
#[track_caller]
fn assert_declared(declaration: &str, used: &str, expected: Expected) {
    let of_a_file = ("components/a.component.lr", "§\n¤\n");
    assert_declares(of_a_file, (declaration, ""), used, &[expected]);
}

#[test]
fn a_declaration_behind_a_word_of_another_language_is_declared() {
    for (declaration, instead, used) in [
        (
            "function void save() { }",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::TheDeclarationWithoutIt),
                Arg::from("function void save()"),
            ]),
            "function void go() { «save»() }",
        ),
        (
            "function number total() { return 1 }",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::TheDeclarationWithoutIt),
                Arg::from("function number total()"),
            ]),
            "function number go() { return «total»() + 1 }",
        ),
        (
            "record Task { string id }",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::TheDeclarationWithoutIt),
                Arg::from("record Task"),
            ]),
            "function string go(«Task» one) { return one.id }",
        ),
        (
            "interface Named { function string label() }",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::TheDeclarationWithoutIt),
                Arg::from("interface Named"),
            ]),
            "record R { string s }\nimpl «Named» for R { function string label() { return self.s } }",
        ),
        (
            "newtype Email(string)",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::TheDeclarationWithoutIt),
                Arg::from("newtype Email"),
            ]),
            "function «Email»? go() { return null }",
        ),
        (
            "component Card() { <p>a</p> }",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::TheDeclarationWithoutIt),
                Arg::from("component Card"),
            ]),
            "component Page() { <div>«<Card />»</div> }",
        ),
    ] {
        for words in ["private", "public static", "pub", "internal"] {
            let written = format!("«{words}» {declaration}");
            assert_declared(&written, used, has_no(words, instead.clone()));
        }
    }
}

/// A constant starts with its type, so that's what stands in the word's place.
#[test]
fn a_constant_behind_a_word_of_another_language_is_declared() {
    for word in ["private", "pub", "internal", "default"] {
        assert_declared(
            &format!("«{word}» number limit = 3"),
            "function number go() { return «limit» + 1 }",
            error(S150 {
                found: word,
                example: "number limit",
            }),
        );
    }
}

/// `const f = () =>` isn't Laros's either, and the one error is about it too.
#[test]
fn a_function_kept_by_a_private_constant_is_declared() {
    assert_declared(
        "«private const» f = () => 1",
        "function number go() { return «f»() + 1 }",
        has_no(
            "private const",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::AFunction),
                Arg::from("function number f() { … }"),
            ]),
        ),
    );
}

/// The advice writes the header alone, so a mistake in what the declaration holds is an error of its
/// own, at its place.
#[test]
fn a_mistake_inside_a_declaration_behind_such_a_word_has_its_own_error() {
    for (declaration, like, inside) in [
        (
            "record Task { «Ordr» id; «int» n }",
            "record Task",
            vec![no_type("Ordr"), write_instead("int", "number")],
        ),
        (
            "interface Named { function «Ordr» label(«int» n) }",
            "interface Named",
            vec![no_type("Ordr"), write_instead("int", "number")],
        ),
        (
            "function void save() { «nope»() }",
            "function void save()",
            vec![unknown("nope", None)],
        ),
        (
            "newtype Email(«Ordr»)",
            "newtype Email",
            vec![no_type("Ordr")],
        ),
    ] {
        let mut expected = vec![has_no(
            "private",
            NoteId::WriteOneLike
                .with([Arg::from(NoteId::TheDeclarationWithoutIt), Arg::from(like)]),
        )];
        expected.extend(inside);
        let path = "lib/a.lr";
        assert_errors(&[(path, &format!("«private» {declaration}\n"))], &expected);
        // Without the word, what's inside is the only mistake.
        assert_errors(&[(path, &format!("{declaration}\n"))], &expected[1..]);
    }
}
