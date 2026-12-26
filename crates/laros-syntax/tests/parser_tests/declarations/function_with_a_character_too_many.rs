//! `function` with a character in it that isn't part of the word. "A misspelled keyword that starts
//! a statement or a declaration … is one compile error too, which names the keyword" (Language
//! specification → Statements → Statements of other languages), and `functi_on` and `function_` are
//! as misspelled as `funct1on`: a `_` may stand in a name, so nothing else reports it.

use laros_diagnostics::messages::S189;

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
        S189 {
            found: word,
            near: "function",
        },
        at(input, word, 0),
        word,
    )
    .not_safe("function")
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
fn the_tree_of_functions_with_an_underscore_in_their_word() {
    let input = concat!(
        "functi_on void a() { b() }\n",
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
            misspelled(input, "function_"),
        ],
    );
}
