//! "`private function void save()`, `public static function …`, `pub`, `internal`, `default` and other
//! such words, before any declaration": "it's one error over the words, and the declaration counts as
//! declared" (Language specification → Declarations → The order of parts). So the uses of
//! its name have no error of their own.

use laros_diagnostics::words::Place;

use crate::{
    Expected, assert_declares, assert_errors, no_foreign_type, no_type, of_word, unknown_function,
};

/// The error for the words that start with `word`.
fn has_no(word: &str) -> Expected {
    let error = of_word(word, Place::Declaration);
    match word {
        "private" | "internal" => error.rewritten_with(" ", ""),
        _ => error,
    }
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
    for (declaration, used) in [
        (
            "function void save() { }",
            "function void go() { «save»() }",
        ),
        (
            "function number total() { return 1 }",
            "function number go() { return «total»() + 1 }",
        ),
        (
            "record Task { string id }",
            "function string go(«Task» one) { return one.id }",
        ),
        (
            "interface Named { function string label() }",
            "record R { string s }\nimpl «Named» for R { function string label() { return self.s } }",
        ),
        (
            "newtype Email(string)",
            "function «Email»? go() { return null }",
        ),
        (
            "component Card() { <p>a</p> }",
            "component Page() { <div><«Card» /></div> }",
        ),
    ] {
        for (words, first) in [
            ("private", "private"),
            ("public static", "public"),
            ("pub", "pub"),
            ("internal", "internal"),
        ] {
            let written = format!("«{words}» {declaration}");
            assert_declared(&written, used, has_no(first));
        }
    }
}

#[test]
fn a_constant_behind_a_word_of_another_language_is_declared() {
    for word in ["private", "pub", "internal", "default"] {
        assert_declared(
            &format!("«{word}» number limit = 3"),
            "function number go() { return «limit» + 1 }",
            has_no(word),
        );
    }
}

/// The `const` is a mistake of its own on the same line, so people see the first of the two.
#[test]
fn a_function_kept_by_a_private_constant_is_declared() {
    assert_declared(
        "«private» const f = () => 1",
        "function number go() { return «f»() + 1 }",
        has_no("private"),
    );
}

/// A mistake in what the declaration holds is an error of its own, at its place.
#[test]
fn a_mistake_inside_a_declaration_behind_such_a_word_has_its_own_error() {
    for (declaration, inside) in [
        (
            "record Task { «Ordr» id; «int» n }",
            vec![no_type("Ordr"), no_foreign_type("int")],
        ),
        (
            "interface Named { function «Ordr» label(«int» n) }",
            vec![no_type("Ordr"), no_foreign_type("int")],
        ),
        (
            "function void save() { «nope»() }",
            vec![unknown_function("nope")],
        ),
        ("newtype Email(«Ordr»)", vec![no_type("Ordr")]),
    ] {
        let mut expected = vec![has_no("private")];
        expected.extend(inside);
        let path = "lib/a.lr";
        assert_errors(&[(path, &format!("«private» {declaration}\n"))], &expected);
        // Without the word, what's inside is the only mistake.
        assert_errors(&[(path, &format!("{declaration}\n"))], &expected[1..]);
    }
}
