//! Every contextual keyword next to every other: two words that would start something together,
//! were they keywords, as the two names of one form.

use laros_test_support::fuzz::is_long_run;

use super::words::contextual_keywords;
use super::{Expected, Form, Mistakes};

const PLACE: &str = "a function's body";

const FORMS: &[&str] = &[
    "WORD\n    OTHER",
    "WORD\n    OTHER(Pro)",
    "WORD\n    OTHER.x()",
    "WORD\n    OTHER = { \"a\": 1 }",
    "WORD(Pro)\n    OTHER(Pro)",
    "WORD(a)\n    OTHER = 1",
    "WORD = OTHER",
    "WORD = OTHER(Pro)",
    "WORD = OTHER.x",
    "WORD = OTHER == Todo { a: 1 }",
    "WORD = (Todo OTHER) => WORD",
    "WORD.OTHER",
    "WORD.OTHER = Todo { a: 1 }",
    "WORD\n      .OTHER",
    "WORD(OTHER)",
    "WORD(OTHER: 1)",
    "WORD == OTHER",
    "WORD < OTHER",
    "Todo WORD = OTHER",
    "for (Todo WORD of OTHER; key WORD.OTHER) { OTHER }",
    "match (WORD) { OTHER => WORD }",
];

/// One pair in this many is tried in a normal run, each word in several of them on either side.
const SHARES: usize = 8;

/// Each form before a line that starts with a type and a name, which a declaration could take.
#[test]
fn next_to_each_other() {
    let forms: Vec<Form> = FORMS
        .iter()
        .map(|form| Form {
            place: PLACE,
            form: (*form).to_owned(),
            file: format!("function void f() {{\n    {form}\n    Todo x = 1\n}}\n"),
        })
        .collect();
    let expected = Expected::of(forms.iter());
    let words = contextual_keywords();
    let mut mistakes = Mistakes::default();
    for (at, word) in words.iter().enumerate() {
        for (at_other, other) in words.iter().enumerate() {
            if !is_long_run() && (at + at_other) % SHARES != 0 {
                continue;
            }
            let words = format!("{word} and {other}");
            mistakes.add(&words, expected.mistakes(word, other));
        }
    }
    mistakes.assert_none();
}
