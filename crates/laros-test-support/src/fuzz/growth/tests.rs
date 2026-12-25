//! The tests of the measuring itself: slow work is reported, linear work never is.

use std::collections::HashSet;
use std::hint::black_box;
use std::panic;

use super::pairs::{drawn, every_pair};
use super::shapes::{constructs, nest};
use super::text::Part;
use super::*;
use crate::fuzz::Rng;
use crate::fuzz::busy::beside_busy_threads;
use crate::fuzz::processor_time::use_up;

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
        use_up(Duration::from_micros(of_each * cost));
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

/// Linear work.
fn read_once(text: &str) {
    for ch in text.chars() {
        black_box(ch);
    }
}

/// Quadratic work.
fn read_again(text: &str) {
    for (at, _) in text.char_indices().step_by(16) {
        black_box(text[..at].chars().filter(|c| *c == '(').count());
    }
}

/// What [`assert_linear`] says about `work`, which it finds slow.
fn report_of(name: &'static str, work: fn(&str)) -> String {
    let payload = panic::catch_unwind(|| assert_linear(name, &[names_in_a_row()], work))
        .expect_err("slow work passed");
    let report = payload.downcast_ref::<String>().expect("a message");
    report.clone()
}

#[test]
fn work_that_reads_its_text_once_is_linear() {
    assert_linear(
        "read once",
        &[names_in_a_row(), Text::from(&NEST)],
        read_once,
    );
}

#[test]
fn a_pause_while_the_small_text_is_timed_hides_no_slow_work() {
    /// Quadratic work, whose second run, the first one timed, is interrupted for a second.
    fn paused_once(text: &str) {
        static RUNS: AtomicUsize = AtomicUsize::new(0);
        if RUNS.fetch_add(1, Ordering::Relaxed) == 1 {
            thread::sleep(Duration::from_secs(1));
        }
        let thousands = u32::try_from(text.len() / 1_000).expect("a short text");
        use_up(Duration::from_micros(250) * thousands * thousands);
    }
    let report = report_of("paused once", paused_once);
    assert!(report.contains("- names in a row, "), "{report}");
}

/// Programs that need the same processors take them for most of the time, a while at a time, so a
/// short run often has one alone and a long one never does.
#[test]
fn linear_work_is_linear_and_slow_work_is_reported_on_a_busy_machine() {
    let report = beside_busy_threads(|| {
        assert_linear("read once", &[(); 6].map(|()| names_in_a_row()), read_once);
        report_of("read again", read_again)
    });
    assert!(report.contains("- names in a row, "), "{report}");
}

#[test]
fn work_that_reads_the_text_before_each_word_again_is_reported_with_its_shape() {
    let report = report_of("read again", read_again);
    for part in [
        "read again doesn't take time linear in its input on 1 texts",
        "- names in a row, ",
        " times as long (",
        "\"<\" + \"x# \" * n + \"|\" + \">\"",
    ] {
        assert!(report.contains(part), "{part:?} isn't in {report}");
    }
}

/// A text that stops the parser hides nothing about the others.
#[test]
fn a_panic_of_the_work_is_reported_with_its_text_and_the_other_texts_are_timed() {
    /// Panics on parentheses, and is quadratic on names.
    fn stops_at_parentheses(text: &str) {
        assert!(!text.contains("(("), "stuck");
        read_again(text);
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
    assert!(
        slow.starts_with("stops doesn't take time linear in its input on 1 texts"),
        "{report}"
    );
    assert!(slow.contains("\n- names in a row, "), "{report}");
}
