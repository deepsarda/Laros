//! A duration, a size or a percentage written with a blank, or with its unit as a word: `30 s`, `2 kB`,
//! `5 seconds`. "A unit apart from its number, or in words, is one error that writes the literal: `30 s`
//! and `30 seconds` are `30s`, and `2 kB` is `2kB`" (Language specification → Lexical structure → Unit
//! literals, rule 1). A name may be spelled like any of the words.

use laros_diagnostics::messages::S171;
use laros_syntax::SyntaxKind;

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the number and its unit, as `written`, whose safe edit is the literal `right`.
pub(super) fn apart(start: usize, written: &str, right: &str) -> Diag {
    diag(S171 { right }, start..start + written.len(), written).safe(right)
}

#[test]
fn a_unit_with_a_blank_or_a_word_is_one_error_that_writes_it_in_every_place_of_a_value() {
    let slips = [
        ("30 s", "30s"),
        ("5 seconds", "5s"),
        ("1.5 MB", "1.5MB"),
        ("40 percent", "40pct"),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, right) in slips {
            let error = |start| apart(start, written, right);
            wrong.extend(differs(place, written, right, error));
        }
    }
    assert_none(&wrong, PLACES.len() * slips.len());
}

/// Both words are the one mistake, and the block stays the timer's.
#[test]
fn the_tree_of_timers_and_values_with_units_apart_or_in_words() {
    let input = concat!(
        "after(5 seconds) { a() }\n",
        "every(2 days) { b() }\n",
        "Duration d = 30 s\n",
        "g(5 minutes,\n  wait: 100 ms)\n",
        "x = [1 hour, c]\n",
        "if (1 day < c) { h() }\n",
        "Size most = 2 kB\n",
        "x = { \"a\": 40 pct }\n",
        "y = 2\n",
    );
    let error = |written: &str, right: &str| apart(at(input, written, 0).start, written, right);
    let checked = assert_parse(
        "units_apart_or_in_words",
        Entry::Body,
        input,
        &[
            error("5 seconds", "5s"),
            error("2 days", "2d"),
            error("30 s", "30s"),
            error("5 minutes", "5m"),
            error("100 ms", "100ms"),
            error("1 hour", "1h"),
            error("1 day", "1d"),
            error("2 kB", "2kB"),
            error("40 pct", "40pct"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 2);
}

#[test]
fn the_tree_of_units_apart_or_in_words_in_markups_code() {
    let input = concat!(
        "<p class=@{5 seconds}\n",
        "  title=\"@{30 s}\">wait 5 seconds,\n",
        "  @{2 days}</p>\n",
    );
    // The `5 seconds` in the page's text comes after the one in the attribute's code.
    let error = |written: &str, right: &str| apart(at(input, written, 0).start, written, right);
    assert_parse(
        "units_apart_or_in_words_in_markup",
        Entry::Content,
        input,
        &[
            error("5 seconds", "5s"),
            error("30 s", "30s"),
            error("2 days", "2d"),
        ],
    );
}

/// None of the words is a keyword, and a line that is whole ends its statement. So a value or a
/// function may be called `seconds`, and a text may hold what it likes.
#[test]
fn a_name_spelled_like_a_unit_and_a_text_with_one_are_no_error() {
    let input = concat!(
        "number seconds = 5\n",
        "seconds\n",
        "x = 5\n",
        "seconds\n",
        "x = 5\n",
        "s\n",
        "x = 5\n",
        "seconds = 1\n",
        "x = 5\n",
        "minutes(a)\n",
        "x = 5 + s\n",
        "x = seconds * 5\n",
        "g(5, seconds, s: 5)\n",
        "g(seconds: 5)\n",
        "x = [5, minutes, pct]\n",
        "x = 2\n",
        "kB\n",
        "x = 2\n",
        "weeks.g()\n",
        "x = 40 * percent\n",
        "x = \"5 seconds\"\n",
        "after(5s) { a() }\n",
        "<p title=\"5 minutes\">wait 5 seconds, or 30 s</p>\n",
    );
    let checked = assert_parse("names_spelled_like_units_in_words", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 23);
}
