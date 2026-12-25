//! A duration, a size or a percentage written with a blank, or with its unit as a word: `30 s`, `2 kB`,
//! `5 seconds`. "A unit apart from its number, or in words, is one error that writes the literal: `30 s`
//! and `30 seconds` are `30s`, `2 weeks` is `14d`, `2 kB` is `2kB`" (Language specification → Lexical
//! structure → Unit literals, rule 1). A name may be spelled like any of the words.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Durations as people say them, and as Laros writes them. It has no unit for a week.
const DURATIONS: [(&str, &str); 20] = [
    ("30 s", "30s"),
    ("100 ms", "100ms"),
    ("5 m", "5m"),
    ("24 h", "24h"),
    ("7 d", "7d"),
    ("5 seconds", "5s"),
    ("5 minutes", "5m"),
    ("24 hours", "24h"),
    ("2 days", "2d"),
    ("250 milliseconds", "250ms"),
    ("1 second", "1s"),
    ("1 minute", "1m"),
    ("1 hour", "1h"),
    ("1 day", "1d"),
    ("1 millisecond", "1ms"),
    ("1.5 seconds", "1.5s"),
    ("1_000 ms", "1_000ms"),
    ("0 seconds", "0s"),
    ("2 weeks", "14d"),
    ("1 week", "7d"),
];

/// Sizes and percentages with a blank before their unit.
const SIZES_AND_PERCENTAGES: [(&str, &str); 7] = [
    ("512 B", "512B"),
    ("2 kB", "2kB"),
    ("1.5 MB", "1.5MB"),
    ("1 GB", "1GB"),
    ("40 pct", "40pct"),
    ("12.5 pct", "12.5pct"),
    ("0 pct", "0pct"),
];

/// The same with their unit as a word.
const SIZES_AND_PERCENTAGES_IN_WORDS: [(&str, &str); 6] = [
    ("512 bytes", "512B"),
    ("2 kilobytes", "2kB"),
    ("1 megabyte", "1MB"),
    ("1.5 megabytes", "1.5MB"),
    ("2 gigabytes", "2GB"),
    ("40 percent", "40pct"),
];

/// The error over `written`, which starts at `start`, and is `right` in Laros.
/// The error at the number and its unit, as `written`, whose safe edit is the literal `right`.
fn apart(start: usize, written: &str, right: &str) -> Diag {
    diag(
        Code::S171,
        start..start + written.len(),
        written,
        &format!("a unit touches its number, and `{written}` has a blank between them"),
        &format!("Write `{right}`."),
    )
    .safe(right)
}

/// Asserts that each of `slips` is its one error in each of `places`, which writes its literal.
#[track_caller]
fn assert_one_error_each(places: &[(Entry, &str)], slips: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for &place in places {
        for &(written, right) in slips {
            wrong.extend(misleads(place, Slip::whole(written, right), |start| {
                apart(start, written, right)
            }));
        }
    }
    assert_none(&wrong, places.len() * slips.len());
}

#[test]
fn a_duration_with_a_blank_or_a_word_is_one_error_that_writes_it_in_every_place_of_a_value() {
    assert_one_error_each(&PLACES, &DURATIONS);
}

#[test]
fn a_size_or_a_percentage_with_a_blank_is_one_error_that_writes_it_in_every_place_of_a_value() {
    assert_one_error_each(&PLACES, &SIZES_AND_PERCENTAGES);
}

#[test]
fn a_size_or_a_percentage_in_words_is_one_error_that_writes_it_in_every_place_of_a_value() {
    assert_one_error_each(&PLACES, &SIZES_AND_PERCENTAGES_IN_WORDS);
}

/// Texts with `§` where a duration goes: a timer, a named argument and an attribute of a function.
const PLACES_OF_A_DURATION: [(Entry, &str); 7] = [
    (Entry::Body, "after(§) { a() }\nz = 1\n"),
    (Entry::Body, "every(§) { a() }\nz = 1\n"),
    (Entry::Body, "x = after(§) { a() }\nz = 1\n"),
    (Entry::Body, "x = c + § * 2\nz = 1\n"),
    (Entry::Body, "mount Timer t = every(§) { a() }\nz = 1\n"),
    (
        Entry::File,
        "@fresh(§)\nexpose function void g() { }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "Duration wait = §\nfunction void g() { after(wait) { h() } }\n",
    ),
];

#[test]
fn a_duration_in_words_is_one_error_where_only_a_duration_goes() {
    assert_one_error_each(&PLACES_OF_A_DURATION, &DURATIONS);
}

#[test]
fn a_size_with_a_blank_is_one_error_in_a_functions_attribute() {
    let text = "@maxBody(§)\nexpose function void g() { }\nrecord Below { string s }\n";
    assert_one_error_each(&[(Entry::File, text)], &SIZES_AND_PERCENTAGES);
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
        "x = { \"a\": 40 pct,\n  \"b\": 2 weeks }\n",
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
            error("2 weeks", "14d"),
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

/// "One word left over on a line is part of that line's one error: in `number x = 30 items`, the error
/// for a second statement on the line is the only one" (Compiler → 10. The front end → The parser →
/// Recovery, rule 3).
#[test]
fn a_word_that_names_no_unit_after_a_number_is_a_second_statement() {
    let input = "number x = 30 items\ny = 2\n";
    let expected = [diag(
        Code::S067,
        at(input, "items", 0),
        "items",
        "`items` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does",
        "Put `items` on a line of its own, or write `;` before it.",
    )];
    assert_eq!(check(Entry::Body, input).diags, expected);
}
