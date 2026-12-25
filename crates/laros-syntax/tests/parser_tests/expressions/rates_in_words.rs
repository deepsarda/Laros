//! A rate whose duration is a word, or a number and a word: `5 per minute`, `5 per 10 minutes`. "A unit
//! apart from its number, or in words, is one error that writes the literal", and "`5 per minute` is
//! `5 per 1m`" (Language specification → Lexical structure → Unit literals, rule 1). `per` and the words
//! are names anywhere else.

use laros_diagnostics::{NoteId, messages::S141};

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, diag};

/// Rates as people say them, and as Laros writes them.
const RATES: [(&str, &str); 16] = [
    ("5 per minute", "5 per 1m"),
    ("10 per m", "10 per 1m"),
    ("5 per hours", "5 per 1h"),
    ("5 per 10 minutes", "5 per 10m"),
    ("5 per second", "5 per 1s"),
    ("5 per s", "5 per 1s"),
    ("5 per hour", "5 per 1h"),
    ("5 per day", "5 per 1d"),
    ("5 per millisecond", "5 per 1ms"),
    ("5 per 1 minute", "5 per 1m"),
    ("5 per 10 m", "5 per 10m"),
    ("1_000 per 24 hours", "1_000 per 24h"),
    ("1.5 per minute", "1.5 per 1m"),
    ("5 per 1.5 hours", "5 per 1.5h"),
    ("5 per week", "5 per 7d"),
    ("5 per 2 weeks", "5 per 14d"),
];

/// The error over `written`, which starts at `start`, and is `right` in Laros.
/// The error at the rate `written`, whose safe edit is the rate `right`.
pub(super) fn no_rate(start: usize, written: &str, right: &str) -> Diag {
    diag(
        S141 {
            what: NoteId::NoRateWithoutDuration.with([written]),
            fix: NoteId::WriteTheWholeRate.with([right]),
        },
        start..start + written.len(),
        written,
    )
    .safe(right)
}

/// Asserts that each of `RATES` is its one error in each of `places`.
#[track_caller]
fn assert_one_error_each(places: &[(Entry, &str)]) {
    let mut wrong = Vec::new();
    for &place in places {
        for (written, right) in RATES {
            wrong.extend(misleads(place, Slip::whole(written, right), |start| {
                no_rate(start, written, right)
            }));
        }
    }
    assert_none(&wrong, places.len() * RATES.len());
}

#[test]
fn a_rate_in_words_is_one_error_that_writes_it_in_every_place_of_a_value() {
    assert_one_error_each(&PLACES);
}

/// Where a rate stands most: "`@rateLimit(5 per 1m, by: Ip)`" (Attributes).
#[test]
fn a_rate_in_words_is_one_error_in_a_functions_attribute() {
    assert_one_error_each(&[
        (
            Entry::File,
            "@rateLimit(§)\nexpose function void g() { }\nrecord Below { string s }\n",
        ),
        (
            Entry::File,
            "@public @rateLimit(§, by: Ip) @fresh(5m)\nexpose function void g() { }\nrecord Below { string s }\n",
        ),
        (
            Entry::File,
            "@rateLimit(\n  §,\n  by: Ip\n)\nexpose function void g() { }\nrecord Below { string s }\n",
        ),
        (
            Entry::File,
            "Rate limit = §\nexpose function void g() { }\n",
        ),
    ]);
}

#[test]
fn the_tree_of_rates_in_words() {
    let input = concat!(
        "@rateLimit(5 per minute, by: Ip)\n",
        "@rateLimit(10 per m)\n",
        "expose function void g() {\n",
        "  Rate r = 5 per hours\n",
        "  h([5 per 10 minutes, c],\n    limit: 7 per 1 day)\n",
        "  if (r == 2 per second) { h() }\n",
        "}\n",
        "component C() {\n",
        "  <p title=@{3 per hour}>5 per minute,\n",
        "    @{4 per 2 hours}</p>\n",
        "}\n",
    );
    let error = |written: &str, right: &str| no_rate(at(input, written, 0).start, written, right);
    assert_parse(
        "rates_in_words",
        Entry::File,
        input,
        &[
            error("5 per minute", "5 per 1m"),
            error("10 per m", "10 per 1m"),
            error("5 per hours", "5 per 1h"),
            error("5 per 10 minutes", "5 per 10m"),
            error("7 per 1 day", "7 per 1d"),
            error("2 per second", "2 per 1s"),
            error("3 per hour", "3 per 1h"),
            error("4 per 2 hours", "4 per 2h"),
        ],
    );
}

/// "Between a number and a duration, in a rate" `per` is a word of the language (Contextual
/// keywords), and a name anywhere else, as each unit's word is.
#[test]
fn per_and_the_words_of_units_are_names_elsewhere() {
    let input = concat!(
        "number per = 1\n",
        "x = per\n",
        "x = 10\n",
        "per(minute)\n",
        "x = minute * per\n",
        "g(per, minute)\n",
        "g(per: minute)\n",
        "x = [5, per, minute]\n",
        "x = 10 per 1m\n",
        "x = 10 per 1m\n",
        "minute = 2\n",
        "x = \"5 per minute\"\n",
        "<p title=\"5 per minute\">5 per minute</p>\n",
    );
    let checked = assert_parse("names_spelled_like_a_rate", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 13);
}
