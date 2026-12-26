//! "`RateLit = decimal_lit "per" duration_lit`" (Language specification → Lexical structure → Unit literals).
//! With anything else where its number or its duration goes, a rate is one error over all of it, that shows how
//! one is written. A unit alone behind the `per` is a duration of one, and the quick fix writes the `1`.

use laros_diagnostics::{
    NoteId,
    messages::{S065, S141},
};

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Texts that are no rate.
const NO_RATES: [&str; 6] = [
    "5 per minute",
    "5 per 10 minutes",
    "5 per 10 m",
    "5 per 1",
    "0xFF per 1m",
    "10 per m",
];

/// The error over `written`, which starts at `start`.
fn no_rate(start: usize, written: &str) -> Diag {
    let error = diag(S141 {}, start..start + written.len(), written);
    match written
        .strip_suffix("m")
        .filter(|rest| rest.ends_with("per "))
    {
        Some(before) => {
            let unit = start + before.len();
            error.safe_over(unit..unit, "1")
        }
        None => error,
    }
}

#[test]
fn a_rate_with_no_duration_or_no_decimal_number_is_one_error_in_every_place_of_a_value() {
    let attribute = "@public @rateLimit(§, by: Ip)\nexpose function void g() { }\n";
    let places = PLACES.into_iter().chain([(Entry::File, attribute)]);
    let mut wrong = Vec::new();
    for place in places.clone() {
        for written in NO_RATES {
            wrong.extend(differs(place, written, "5 per 1m", |start| {
                no_rate(start, written)
            }));
        }
    }
    assert_none(&wrong, places.count() * NO_RATES.len());
}

#[test]
fn the_trees_of_rates_that_are_none() {
    let input = "r = 10 per m\nr = 5 per 10 minutes\nr = 0xFF per 1m\ny = 2\n";
    let error = |written: &str| no_rate(at(input, written, 0).start, written);
    assert_parse(
        "rates_that_are_none",
        Entry::Body,
        input,
        &[
            error("10 per m"),
            error("5 per 10 minutes"),
            error("0xFF per 1m"),
        ],
    );
}

/// What's missing behind a `per` is a duration, and "a value or a type that a line's end lacks is missing
/// there" (Compiler → 10. The front end → The parser → Recovery, rule 3).
#[test]
fn a_rate_that_ends_with_its_per_is_one_error_for_its_duration() {
    for (name, input) in [
        ("rate_that_ends_with_its_per", "r = 10 per\ny = 2\n"),
        ("rate_with_no_duration_in_a_call", "f(10 per)\ny = 2\n"),
    ] {
        let end = at(input, "per", 0).end;
        let no_duration = diag(
            S065::Value {
                sign: "per",
                what: NoteId::MissingDuration,
            },
            end..end,
            "",
        );
        assert_parse(name, Entry::Body, input, &[no_duration]);
    }
}

#[test]
fn a_decimal_rate_is_one_literal_and_per_is_a_name_elsewhere() {
    assert_parse(
        "decimal_rates",
        Entry::Body,
        concat!(
            "Rate r = 10 per 1m\n",
            "Rate r = 1_000 per 24h\n",
            "Rate r = 1.5 per 1m\n",
            "Rate r = 5e3 per 1m\n",
            "number per = 0xFF + per\n",
        ),
        &[],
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
