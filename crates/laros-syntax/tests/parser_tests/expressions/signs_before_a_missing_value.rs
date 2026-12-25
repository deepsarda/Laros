//! "A value is missing after `+`. Write the value, or remove the `+`" (Language specification → How to
//! read this specification → Grammar notation). Each such error names two things: the sign or the word
//! right before the place, as it's written there, and what goes there, "a type, or a union's case
//! without its fields" behind an `is` (Language specification → Lexical structure → Operators and
//! punctuation) and a value behind any other. An operator of another language has an error of its own at
//! the same place, whose text must never get into this one.

use laros_diagnostics::{Code, Message, NoSource, NoteId, messages::S065};

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::assert_none;
use crate::{Entry, check_as_written};

/// Laros's operators, and the ones of other languages.
const SIGNS: [&str; 57] = [
    "+",
    "-",
    "*",
    "/",
    "%",
    "==",
    "!=",
    "<",
    "<=",
    ">",
    ">=",
    "&&",
    "||",
    "??",
    "!",
    "is",
    "=",
    "+=",
    "-=",
    "=>",
    "?",
    ":",
    ".",
    "?.",
    "===",
    "!==",
    "**",
    "&",
    "|",
    "^",
    "~",
    "<<",
    ">>",
    ">>>",
    "++",
    "--",
    "&&=",
    "||=",
    "??=",
    "**=",
    "&=",
    "|=",
    "^=",
    "<<=",
    ">>=",
    ">>>=",
    ":=",
    "->",
    "<>",
    "?:",
    "::",
    "and",
    "or",
    "not",
    "in",
    "as",
    "instanceof",
];

/// A few places, for each sign behind each other one.
const FEW_PLACES: [(Entry, &str); 4] = [
    (Entry::Body, "x = §\nz = 1\n"),
    (Entry::Body, "f(c, §, d)\nz = 1\n"),
    (Entry::Content, "@if (§) { <p>x</p> }\n<i>z</i>\n"),
    (Entry::File, "number x = §\nrecord Below { string s }\n"),
];

/// In this place no sign can stand, and one that starts with a `>` is read up to that before it's
/// refused, so the rest of it is named.
const BEHIND_A_CONDITION: &str = "x = if (c) § else d\nz = 1\n";

/// The sign or the word that `before` ends with, behind a bracket or a quote on the same side of a blank,
/// or the bracket that opens there.
fn last_sign(before: &str) -> &str {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let before = before.trim_end();
    let ends_in_word = before.ends_with(is_word);
    let start = before
        .char_indices()
        .rev()
        .take_while(|&(_, c)| !c.is_whitespace() && is_word(c) == ends_in_word)
        .last()
        .map_or(before.len(), |(at, _)| at);
    let run = &before[start..];
    match run.rfind(['(', '[', '{', '"']) {
        Some(open) if open + 1 < run.len() => &run[open + 1..],
        Some(open) if run.ends_with("@{") => &run[open - 1..],
        Some(open) => &run[open..],
        None => run,
    }
}

/// What's wrong with the errors about a missing value in `text` with `written` in its `§`, if anything.
/// Adds how many there are to `seen`. Most of these texts are nonsense, where mending one mistake may
/// show another, so their edits aren't tried.
fn wrong_with((entry, text): (Entry, &str), written: &str, seen: &mut usize) -> Vec<String> {
    let input = text.replace('§', written);
    let checked = check_as_written(entry, &input);
    let missing = checked.diags.iter().filter(|diag| diag.code == Code::S065);
    let wrong = missing.filter_map(|diag| {
        *seen += 1;
        let sign = last_sign(&input[..diag.at.start]);
        let what = if sign == "is" {
            NoteId::MissingType
        } else {
            NoteId::MissingValue
        };
        let is_right = |sign: &str| {
            let says = Message::from(S065 { sign, what });
            (&diag.message, &diag.fix) == (&says.text(&NoSource), &says.help(&NoSource))
        };
        // A `:=` has an error of its own that writes `=`, and a `:` and a `=` read as one.
        let is_named = match sign {
            "=" | ":=" => is_right("=") || is_right(":="),
            _ => is_right(sign),
        };
        (!is_named).then(|| format!("{input:?}\n  meant: {what:?} after `{sign}`\n  {diag:?}"))
    });
    wrong.collect()
}

#[test]
fn a_missing_value_names_the_sign_before_it_whatever_sign_stands_alone_in_every_place() {
    let (mut wrong, mut seen) = (Vec::new(), 0);
    for place in PLACES {
        for sign in SIGNS {
            for written in [
                format!("a {sign}"),
                format!("{sign} b"),
                sign.to_owned(),
                format!("a {sign}\n"),
            ] {
                if place.1 == BEHIND_A_CONDITION && [">=", ">>", ">>="].contains(&&*written) {
                    continue;
                }
                wrong.extend(wrong_with(place, &written, &mut seen));
            }
        }
    }
    assert_none(&wrong, seen);
}

#[test]
fn a_missing_value_between_two_signs_names_the_first_and_never_the_second() {
    let (mut wrong, mut seen) = (Vec::new(), 0);
    for place in FEW_PLACES {
        for first in SIGNS {
            for second in SIGNS {
                for after in ["", " b"] {
                    let written = format!("a {first} {second}{after}");
                    wrong.extend(wrong_with(place, &written, &mut seen));
                }
            }
        }
    }
    assert_none(&wrong, seen);
}
