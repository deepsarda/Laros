//! `function` with a character in it that isn't part of the word. "A misspelled keyword that starts
//! a statement or a declaration … is one compile error too, which names the keyword" (Language
//! specification → Statements → Statements of other languages), and `functi_on` and `function_` are
//! as misspelled as `funct1on`: a `_` may stand in a name, so nothing else reports it. "An invisible
//! character like a non-breaking space" may not (Lexical structure → Source text): it "is a compile
//! error" of its own, and removing it makes the word whole, so that's the one error.

use laros_diagnostics::{
    NoteId,
    messages::{S038, S159},
};

use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Places a function is declared in, each with `§` where its first word goes.
const PLACES: [(Entry, &str); 6] = [
    (Entry::File, "§ TYPE g() { a() }\nrecord R { string s }\n"),
    (
        Entry::File,
        "export § TYPE g() { a() }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "store S {\n  § TYPE g() { a() }\n  mut number n = 1\n}\n",
    ),
    (
        Entry::File,
        "impl I for R {\n  § TYPE g() { a() }\n  function void h() { }\n}\n",
    ),
    (
        Entry::File,
        "interface I {\n  § TYPE g()\n  function void h()\n}\n",
    ),
    (Entry::Body, "b()\n§ TYPE g() { a() }\nc()\n"),
];

/// Return types: the language's own, and one of the project's.
const TYPES: [&str; 5] = ["void", "string", "number?", "List<string>", "Todo"];

/// The error at `word`, written for `function`. "It's a guess, so `laros fix` leaves it to you."
fn misspelled(input: &str, word: &str) -> Diag {
    diag(
        S159 {
            word,
            fix: NoteId::DidYouMeanTheKeyword.with(["function"]),
        },
        at(input, word, 0),
        word,
    )
}

/// The error at the `nth` zero-width space of `input`.
fn invisible(input: &str, nth: usize) -> Diag {
    diag(
        S038 {
            code: "200B",
            what: NoteId::InvisibleCharacter,
        },
        at(input, "\u{200B}", nth),
        "\u{200B}",
    )
}

/// Asserts that `word` in place of `function` has the errors `expected` gives, in every place and
/// before every type.
#[track_caller]
fn assert_everywhere(word: &str, expected: impl Fn(&str) -> Vec<Diag>) {
    let mut wrong = Vec::new();
    for (entry, place) in PLACES {
        for ty in TYPES {
            let text = place.replace("TYPE", ty);
            let whole = text.replace('§', "function");
            assert_eq!(check(entry, &whole).diags, [], "{whole:?}");
            let input = text.replace('§', word);
            let checked = check(entry, &input);
            if checked.diags != expected(&input) {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_letter_a_digit_or_an_underscore_too_many_is_one_error_at_the_word() {
    for word in [
        "functi_on",
        "_function",
        "function_",
        "func_tion",
        "funct1on",
        "functionn",
    ] {
        assert_everywhere(word, |input| vec![misspelled(input, word)]);
    }
}

#[test]
fn an_invisible_character_in_the_word_is_the_one_error() {
    for word in ["func\u{200B}tion", "f\u{200B}unction", "functio\u{200B}n"] {
        assert_everywhere(word, |input| vec![invisible(input, 0)]);
    }
}

/// Each character is a mistake of its own, and none makes the word a wrong one. A line shows its first
/// (docs/errors.md → One error for a line), and the next run shows the other.
#[test]
fn two_invisible_characters_in_the_word_are_the_error_of_the_first_and_no_other() {
    for word in ["fu\u{200B}nct\u{200B}ion", "func\u{200B}\u{200B}tion"] {
        assert_everywhere(word, |input| vec![invisible(input, 0)]);
        assert_everywhere(&word.replacen('\u{200B}', "", 1), |input| {
            vec![invisible(input, 0)]
        });
    }
}

#[test]
fn the_tree_of_functions_with_an_underscore_or_an_invisible_character_in_their_word() {
    let input = concat!(
        "functi_on void a() { b() }\n",
        "func\u{200B}tion void c() { d() }\n",
        "store S {\n",
        "  function_ string e() { return \"f\" }\n",
        "  mut number n = 1\n",
        "}\n",
    );
    assert_parse(
        "functions_with_a_character_too_many_in_their_word",
        Entry::File,
        input,
        &[
            misspelled(input, "functi_on"),
            invisible(input, 0),
            misspelled(input, "function_"),
        ],
    );
}
