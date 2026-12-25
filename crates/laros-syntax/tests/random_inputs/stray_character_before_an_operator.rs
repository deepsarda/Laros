//! A character that no code may hold, just before an operator of another language. The character has
//! an error of its own, and the operator's error is said again in better words once the parser has read
//! on. Those words once went to the character's error, the last one there by then: where the two take a
//! different number of arguments, that ended the program, and elsewhere the message was garbled.

use std::ops::Range;

use laros_diagnostics::{
    Code, Message, NoSource, NoteId,
    messages::{S002, S038, S039, S040},
};
use laros_test_support::fuzz::{Input, assert_passes};

use crate::check_input;
use crate::invariants::errors_in_place;

type Says = fn() -> Message;

/// Each character, and what its own error says.
const CHARACTERS: [(&str, Says); 6] = [
    ("\r", || S040 {}.into()),
    ("#", || S002 { found: "#" }.into()),
    ("\\", || S002 { found: "\\" }.into()),
    ("⟧", || S002 { found: "⟧" }.into()),
    ("\u{a0}", || {
        let what = NoteId::NonBreakingSpace;
        S039 { code: "00A0", what }.into()
    }),
    ("\u{200b}", || {
        let what = NoteId::InvisibleCharacter;
        S038 { code: "200B", what }.into()
    }),
];

/// What follows a value and the character.
const AFTER: [&str; 21] = [
    "is | S",
    "is A | S",
    "is A && c",
    "| b",
    "& b",
    "=== b",
    "!== b",
    "== b",
    "= b",
    "+ b",
    "? b : c",
    "++",
    "--",
    "and b",
    "or b",
    "in b",
    "<> b",
    "-> b",
    ":: b",
    "?? b",
    ": b",
];

/// What stands before the value ends, and after the operator.
const AROUND: [(&str, &str); 4] = [
    ("a", ""),
    ("x = a", "\n"),
    ("f(a", ")\n"),
    ("if (a", ") { b() }\n"),
];

#[test]
fn a_stray_character_has_its_own_error_and_leaves_the_operators_after_it_as_they_are() {
    let mut wrong = Vec::new();
    for (character, message) in CHARACTERS {
        let message = message();
        for after in AFTER {
            for (before, end) in AROUND {
                let text = format!("{before}{character} {after}{end}");
                assert_passes(&Input::one("body", text.as_str()), check_input);

                // The same text with spaces instead has the operator's errors in the same places.
                let spaces = " ".repeat(character.len());
                let mut expected =
                    errors_in_place("body", &format!("{before}{spaces} {after}{end}"));
                let at = before.len()..before.len() + character.len();
                expected.push((message.code(), message.text(&NoSource), at));
                let mut errors = errors_in_place("body", &text);
                let by_place = |error: &(Code, String, Range<usize>)| {
                    (error.2.start, error.2.end, error.0, error.1.clone())
                };
                expected.sort_by_key(by_place);
                errors.sort_by_key(by_place);
                if errors != expected {
                    wrong.push(format!(
                        "{text:?}\n    has      {errors:?}\n    expected {expected:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The texts that random runs found, whole or cut down.
#[test]
fn a_stray_character_before_is_with_several_types_never_ends_the_program() {
    for (entry, text) in [
        ("body", "a\ris|S"),
        ("body", "z=1#is|1"),
        ("file", "z=1#is|1"),
        ("body", "\"(⟧\nis|\""),
        (
            "body",
            "(a) { 1 => 2; _  3 }a\r is Circle | Square ? <p>x</p> : nul",
        ),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
    }
}
