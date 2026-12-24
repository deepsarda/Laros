//! Many errors on one long line. Each shows 100 characters of it at most, so together they take
//! time linear in the line's length, never each error the whole line's.

use std::hint::black_box;

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{LineMap, PlacedDiagnostic, render_terminal};
use laros_test_support::fuzz::growth::{Shape, assert_linear};

use crate::Mistake;

/// A text of `item` many times over, between `before` and `after`.
const fn row(name: &'static str, [before, item, after]: [&'static str; 3]) -> Shape {
    Shape {
        name,
        levels: 0,
        before,
        open: item,
        middle: "",
        close: "",
        after,
    }
}

const TEXTS: [Shape; 9] = [
    row("words on one line", ["", "abc ", "\n"]),
    row(
        "words on one line of a file with more",
        ["a\nb\n", "abc ", "\nc\nd\n"],
    ),
    row("letters of several bytes on one line", ["", "é字😀 ", "\n"]),
    row("accents on one letter", ["a", "\u{301}", "b\n"]),
    row("spaces before and behind nothing", ["", "    ", "\n"]),
    row("tabs up to a word", ["", "\t", "a\n"]),
    row("escape sequences on one line", ["", "\u{1b}[0m", "\n"]),
    row("carriage returns alone", ["", "a\r", "\n"]),
    row("short lines", ["", "a = b\n", ""]),
];

/// Prints an error at every eighth character of `text`, each of eight characters.
fn print_many_errors(text: &str) {
    let map = LineMap::new(text);
    let mistake = Mistake::read("«»").expect("a marked text").placed();
    let places: Vec<TextSize> = every(8, text).chain([TextSize::of(text)]).collect();
    let errors: Vec<PlacedDiagnostic> = places
        .windows(2)
        .map(|places| {
            let range = TextRange::new(places[0], places[1]);
            PlacedDiagnostic {
                range: Some(map.to_json_range(range)),
                source_line: Some(map.source_line(range)),
                ..mistake.clone()
            }
        })
        .collect();
    assert!(!render_terminal(&errors).is_empty());
}

/// Where each `nth` character of `text` starts, from the first.
fn every(nth: usize, text: &str) -> impl Iterator<Item = TextSize> {
    text.char_indices()
        .step_by(nth)
        .map(|(at, _)| TextSize::try_from(at).expect("a text of a few megabytes"))
}

#[test]
fn many_errors_on_one_line_take_time_linear_in_its_length() {
    assert_linear("the source lines of many errors", &TEXTS, print_many_errors);
}

/// A line of four megabytes, where even the fastest way to go over the line takes longer than all
/// else that's done for one error. Each mistake goes to the line's end, so there's as much to go
/// over behind its start as before it.
#[test]
fn errors_on_a_very_long_line_take_time_linear_in_its_length() {
    const LINES: [Shape; 2] = [
        row("words on a very long line", ["", "abcdefgh ijklmno ", ""]),
        row("letters of several bytes on one", ["", "é字😀 é字😀 ", ""]),
    ];
    fn find_source_lines(text: &str) {
        let text = text.repeat(256);
        let map = LineMap::new(text.as_str());
        for start in every(1024, &text) {
            let range = TextRange::new(start, TextSize::of(text.as_str()));
            black_box(map.source_line(range));
        }
    }
    assert_linear(
        "the source lines of a very long line",
        &LINES,
        find_source_lines,
    );
}
