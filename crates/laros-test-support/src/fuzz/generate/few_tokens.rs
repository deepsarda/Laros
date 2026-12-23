//! A few tokens of any kind beside each other, for a text so short that one mistake is all of it.

use crate::fuzz::Rng;
use crate::fuzz::words::{
    BINARY_OPS, KEYWORDS, NUMBERS, OUT_OF_PLACE, REFUSED_OPS, SPICE, TYPE_NAMES, VALUE_NAMES,
};

/// Brackets, separators and strings, whole and left open.
const MARKS: &[&str] = &[
    "\"\\q\"",
    "\"\\u{}\"",
    "(",
    ")",
    "{",
    "}",
    "[",
    "]",
    "<",
    ">",
    "()",
    "{}",
    "[]",
    ",",
    ";",
    ":",
    "=",
    ".",
    "?",
    "@",
    "|",
    "@{",
    "@{x}",
    "\"",
    "\"a\"",
    "\"${",
    "\"${x}\"",
    "\"\"\"",
    "'a'",
    "`a`",
    "<p>",
    "</p>",
    "<p />",
    "<br>",
];

/// Words of other alphabets, which no name of Laros is written in.
const FOREIGN_WORDS: &[&str] = &["名s", "名", "é", "naïve", "données", "Ünit", "x名"];

const KINDS: [&[&str]; 10] = [
    BINARY_OPS,
    KEYWORDS,
    NUMBERS,
    OUT_OF_PLACE,
    REFUSED_OPS,
    SPICE,
    TYPE_NAMES,
    VALUE_NAMES,
    MARKS,
    FOREIGN_WORDS,
];

/// `count` tokens drawn at random, most with a space between two, some with a line break or
/// nothing.
pub fn few_tokens(rng: &mut Rng, count: usize) -> String {
    let mut out = String::new();
    for i in 0..count {
        if i > 0 {
            out.push_str(rng.pick(&[" ", " ", " ", " ", "", "\n"]));
        }
        let kind = *rng.pick(&KINDS);
        out.push_str(rng.pick(kind));
    }
    out
}
