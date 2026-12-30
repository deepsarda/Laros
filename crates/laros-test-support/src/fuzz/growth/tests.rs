//! The tests of the measuring itself: slow work is reported, linear work never is. The work makes up how
//! long it takes ([`pretend_to_use`]), so each ratio is the same on any machine. One test alone measures
//! real work: [`real_quadratic_work_is_told_from_real_linear_work`].

use std::collections::HashSet;
use std::hint::black_box;
use std::panic;

use super::pairs::{drawn, every_pair};
use super::shapes::{constructs, nest, row};
use super::text::Part;
use super::*;
use crate::fuzz::Rng;
use crate::fuzz::processor_time::pretend_to_use;

mod look_ahead;
mod timed_again;

const ROW: Shape = nest("names in a row", 0, ["<", "x# ", "|", "", ">"]);
const NEST: Shape = nest("parentheses", 1, ["a", "(", "1", ")", "\n"]);

pub(in crate::fuzz) fn names_in_a_row() -> Text {
    Text::from(&ROW)
}

#[test]
fn a_shape_writes_its_construct_as_many_times_as_asked() {
    let (row, nest) = (names_in_a_row(), Text::from(&NEST));
    assert_eq!(row.text(3), "<x0 x1 x2 |>");
    assert_eq!(nest.text(3), "a(((1)))\n");
    // Eight times 120 levels is just under the limit of 1,000; the other starts past it.
    assert_eq!(nest.counts(), [120, 1_040]);
    assert_eq!(row.counts(), [400]);
}

/// Behind an odd number of them, the last one is open, and all the code is a string.
#[test]
fn quotes_are_closed_in_both_texts_or_in_none() {
    let quotes = row("quotes before calls", ["a = ", "\"\"\"a b c d e f g ", ""]);
    let calls = row("calls", ["", "g(1)\n", ""]);
    let mut pairs = every_pair(&[&quotes, &calls]).into_iter();
    let then = pairs.find(|pair| pair.name == "quotes before calls, then calls");
    // Both together have 22 bytes, so 91 of each are about 2,000.
    assert_eq!(then.expect("a pair").counts(), [92]);
    let deep = nest("eight at once", 8, ["", "((((((((", "1", "))))))))", ""]);
    assert_eq!(Text::from(&deep).counts(), [14, 130]);
}

/// Parentheses, and then as many again inside them.
fn parentheses_twice() -> Text {
    let mut pairs = every_pair(&[&NEST]).into_iter();
    pairs
        .find(|pair| pair.name == "parentheses, then parentheses")
        .expect("a pair")
}

/// The nesting limit may stop one construct of a pair and not the other, and what's past it is read
/// in another way. Here that costs twice as much, at any length.
#[test]
fn work_that_costs_more_past_the_nesting_limit_is_linear() {
    fn dearer_past_the_limit(text: &str) {
        let of_each = u64::try_from(text.matches('(').count() / 2).expect("a short text");
        let cost = if of_each > 1_000 { 2 } else { 1 };
        pretend_to_use(Duration::from_micros(of_each * cost));
    }
    let twice = parentheses_twice();
    // Sixty of each, eight times over, stay under the limit together.
    assert_eq!(twice.counts(), [60, 1_040]);
    assert_linear("dearer past the limit", &[twice], dearer_past_the_limit);
}

#[test]
fn a_pair_writes_one_construct_inside_the_other_or_both_in_turns() {
    let every = every_pair(&[&ROW, &NEST]);
    let texts: Vec<String> = every.iter().map(|pair| pair.text(2)).collect();
    let written: Vec<(&str, &str)> = every
        .iter()
        .zip(&texts)
        .map(|(pair, text)| (&*pair.name, &**text))
        .collect();
    let (row, nest) = ("names in a row", "parentheses");
    assert_eq!(
        written,
        [
            ("blank lines before names in a row", "<\n\nx0 x1 |>"),
            ("spaces before names in a row", "<  x0 x1 |>"),
            (
                "spaces at a line's start before names in a row",
                "<\n  x0 x1 |>"
            ),
            (
                "comments before names in a row",
                "<<!-- a --><!-- a -->x0 x1 |>"
            ),
            (
                "comments on lines before names in a row",
                "<<!-- a -->\n<!-- a -->\nx0 x1 |>"
            ),
            (&*format!("{row}, then {row}"), "<x0 x1 x0 x1 ||>"),
            (&*format!("{row} and {row} in turns"), "<x0 x0 x1 x1 |>"),
            (&*format!("{nest}, then {row}"), "a((x0 x1 |1))\n"),
            (&*format!("{nest}, then {row}"), "<((x0 x1 |1))>"),
            (&*format!("{nest} and {row} in turns"), "a(x0 (x1 |))\n"),
            ("blank lines before parentheses", "a\n\n((1))\n"),
            ("spaces before parentheses", "a  ((1))\n"),
            (
                "spaces at a line's start before parentheses",
                "a\n  ((1))\n"
            ),
            (
                "comments before parentheses",
                "a<!-- a --><!-- a -->((1))\n"
            ),
            (
                "comments on lines before parentheses",
                "a<!-- a -->\n<!-- a -->\n((1))\n"
            ),
            (&*format!("{row}, then {nest}"), "<x0 x1 ((1))|>"),
            (&*format!("{row}, then {nest}"), "ax0 x1 ((1))|\n"),
            (&*format!("{row} and {nest} in turns"), "<x0 (x1 (1))>"),
            (&*format!("{nest}, then {nest}"), "a((((1))1))\n"),
            (&*format!("{nest} and {nest} in turns"), "a((((1))))\n"),
        ]
    );
}

#[test]
fn pairs_are_drawn_from_the_seed_and_none_twice() {
    let constructs: Vec<&Shape> = constructs().collect();
    let draw = |seed| drawn(&constructs, 300, &mut Rng::new(seed));
    let pairs = draw(1);
    assert_eq!(pairs, draw(1));
    assert_ne!(pairs, draw(2));
    let parts = |pairs: Vec<Text>| -> HashSet<Vec<Part>> {
        pairs.into_iter().map(|pair| pair.parts).collect()
    };
    let drawn = parts(pairs);
    assert_eq!(drawn.len(), 300);
    assert!(drawn.is_subset(&parts(every_pair(&constructs))));
}

#[test]
fn every_shape_has_a_name_of_its_own() {
    let shapes = shapes();
    for (at, shape) in shapes.iter().enumerate() {
        assert!(
            shapes[..at].iter().all(|other| other.name != shape.name),
            "two shapes are named {:?}",
            shape.name
        );
    }
}

fn length(text: &str) -> u32 {
    u32::try_from(text.len()).expect("a short text")
}

fn linear(text: &str) {
    pretend_to_use(Duration::from_nanos(100) * length(text));
}

fn quadratic(text: &str) {
    pretend_to_use(Duration::from_nanos(1) * length(text).pow(2));
}

/// What a report says about [`quadratic`] work on [`names_in_a_row`]. The larger text has 18,093 bytes
/// beside 1,893, more than eight times as many, since longer numbers stand in it.
const QUADRATIC_ON_NAMES: &str = " doesn't take time linear in its input on 1 texts. The whole text took, \
     beside 8 times what an eighth of it does:\n- names in a row, 3200 times\n    \
     \"<\" + \"x# \" * n + \"|\" + \">\"\n    \
     11.4 times as long (327.36ms, and 3.58ms for the eighth)";

/// What [`assert_linear`] says about `work`, which it finds slow.
fn report_of(name: &'static str, work: fn(&str)) -> String {
    let payload = panic::catch_unwind(|| assert_linear(name, &[names_in_a_row()], work))
        .expect_err("slow work passed");
    let report = payload.downcast_ref::<String>().expect("a message");
    report.clone()
}

#[test]
fn linear_work_passes_and_quadratic_work_is_reported_with_its_shape() {
    assert_linear("linear", &[names_in_a_row(), Text::from(&NEST)], linear);
    let report = report_of("quadratic", quadratic);
    assert_eq!(report, format!("quadratic{QUADRATIC_ON_NAMES}"));
}

/// The least of a text's times counts. So when other programs slow the smaller one down once, the larger
/// one doesn't look linear beside it.
#[test]
fn a_smaller_text_that_takes_far_longer_at_first_hides_no_slow_work() {
    fn slower_at_first(text: &str) {
        static RUNS: AtomicUsize = AtomicUsize::new(0);
        // The first run isn't timed. The two after it are on the smaller text.
        if (1..=2).contains(&RUNS.fetch_add(1, Ordering::Relaxed)) {
            pretend_to_use(Duration::from_secs(1));
        }
        quadratic(text);
    }
    let report = report_of("slower at first", slower_at_first);
    assert_eq!(report, format!("slower at first{QUADRATIC_ON_NAMES}"));
}

/// Real time, so nothing in it is exact. Quadratic work takes over eight times as long as linear work
/// would, and only a factor of two is asked for.
#[test]
fn real_quadratic_work_is_told_from_real_linear_work() {
    fn read_once(text: &str) {
        for ch in text.chars() {
            black_box(ch);
        }
    }
    fn read_again(text: &str) {
        for (at, _) in text.char_indices().step_by(64) {
            read_once(&text[..at]);
        }
    }
    let ratio = |work: fn(&str)| Timing::of(&names_in_a_row(), 1_000, work).ratio();
    let (linear, quadratic) = (ratio(read_once), ratio(read_again));
    assert!(linear * 2.0 < quadratic, "{linear} and {quadratic}");
}

/// A text that stops the parser hides nothing about the others.
#[test]
fn a_panic_of_the_work_is_reported_with_its_text_and_the_other_texts_are_timed() {
    /// Panics on parentheses, and is quadratic on names.
    fn stops_at_parentheses(text: &str) {
        assert!(!text.contains("(("), "stuck");
        quadratic(text);
    }
    let texts = [Text::from(&NEST), names_in_a_row()];
    let payload = panic::catch_unwind(|| assert_linear("stops", &texts, stops_at_parentheses))
        .expect_err("it passed");
    let report = payload.downcast_ref::<String>().expect("a message");
    let (broken, slow) = report.split_once("\n\n").expect("two parts");
    // Parentheses are written twice: up to the nesting limit, and past it.
    let written = "\"a\" + \"(\" * n + \"1\" + \")\" * n + \"\\n\"\n    property `no panic` broken: panicked at ";
    assert!(
        broken.starts_with(
            "stops broke on 2 texts, or on an eighth of each:\n- parentheses, 960 times\n"
        ),
        "{report}"
    );
    for part in [written, "growth/tests.rs", "stuck"] {
        assert_eq!(broken.matches(part).count(), 2, "{part:?} in {report}");
    }
    assert_eq!(slow, format!("stops{QUADRATIC_ON_NAMES}"));
}
