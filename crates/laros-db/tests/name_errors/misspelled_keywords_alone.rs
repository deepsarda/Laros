//! "A misspelled keyword that starts a statement …, like `retrun a` or `whlie (a)`, is one compile
//! error too, which names the keyword" (Language specification → Statements → Statements of other
//! languages). One that stands alone, like `brek`, reads as a value's name, so its error is that
//! nothing declares it, and it offers the keyword.

use crate::{assert_errors, unknown};

/// The keywords that may stand alone, each with a misspelling of it.
const WORDS: [(&str, &str); 4] = [
    ("brek", "break"),
    ("contineu", "continue"),
    ("retrun", "return"),
    ("rais", "raise"),
];

/// Asserts the one error of each word in the `§` of `code`, in a function's body, which offers the
/// word's keyword where it `stands_alone`.
#[track_caller]
fn assert_offered(code: &str, stands_alone: bool) {
    for (word, keyword) in WORDS {
        let code = code.replace('§', &format!("«{word}»"));
        println!("{code}");
        let text = format!(
            "function void save() {{ }}\nfunction void go(boolean ready, Async<string> found) {{\n  {code}\n}}\n"
        );
        assert_errors(
            &[("lib/a.lr", &text)],
            &[unknown(word, stands_alone.then_some(keyword))],
        );
    }
}

#[test]
fn a_misspelled_keyword_that_is_a_whole_statement_or_all_of_an_arm_offers_the_keyword() {
    for code in [
        "§",
        "while (ready) { if (ready) { save() } else { § } }",
        "match (found) { Failed => §; _ => save() }",
        "match (found) { Failed => { § }; _ => save() }",
    ] {
        assert_offered(code, true);
    }
}

#[test]
fn a_name_that_is_a_part_of_something_offers_no_keyword() {
    for code in ["log.info(ready + §)", "if (§) { save() }", "return §.id"] {
        assert_offered(code, false);
    }
}
