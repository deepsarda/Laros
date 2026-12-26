//! The runner's own tests: a failure is reported with its property, its place, its cases and its
//! input minimized, and each kind of failure is found.

use std::collections::BTreeMap;
use std::hint::black_box;
use std::panic;
use std::time::Duration;

use super::CASE_STACK;
use crate::fuzz::processor_time::pretend_to_use;
use crate::fuzz::{Failure, Fuzz, Input, Rng, Summary, assert_passes};

/// The message of the panic `f` raises.
fn panic_message(f: impl FnOnce() + panic::UnwindSafe) -> String {
    let payload = panic::catch_unwind(f).expect_err("expected a panic");
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .unwrap_or_default()
}

/// A generator whose texts hold `é3` now and then, buried in other text.
pub(super) fn texts_with_a_needle(rng: &mut Rng) -> Input {
    let mut text: String = (0..rng.between(20, 60))
        .map(|_| *rng.pick(&["a", "b\n", " ", "<p>", "名"]))
        .collect();
    if rng.one_in(3) {
        let at = rng.char_boundary(&text);
        text.insert_str(at, "é3");
    }
    Input::one("file", text)
}

#[test]
fn a_panic_is_reported_with_its_place_its_cases_and_its_input_minimized() {
    let report = panic_message(|| {
        Fuzz::fixed("needle panic", 3, 60).run(texts_with_a_needle, |input| {
            assert!(!input.files[0].1.contains("é3"), "found the needle");
            Ok(vec!["checked"])
        });
    });
    assert!(
        report.contains("property test `needle panic` failed: 1 distinct failures"),
        "{report}"
    );
    assert!(
        report.contains(
            "property `no panic` broken: panicked at crates/laros-test-support/src/fuzz/runner/tests.rs:"
        ),
        "{report}"
    );
    assert!(report.contains("detail: found the needle"), "{report}");
    assert!(
        report.contains("minimized input") && report.contains("&[(\"file\", \"é3\")]"),
        "{report}"
    );
    assert!(
        report.contains("reproduce: LAROS_FUZZ_SEED=0x3 LAROS_FUZZ_CASE="),
        "{report}"
    );
}

#[test]
fn failures_are_grouped_by_property_and_signature() {
    let report = panic_message(|| {
        Fuzz::fixed("needle ranges", 4, 60).run(texts_with_a_needle, |input| {
            let text = &input.files[0].1;
            if text.contains("é3") {
                return Err(Failure::new(
                    "ranges in bounds",
                    "S013 has a range that splits a character",
                    format!("in {} bytes", text.len()),
                ));
            }
            if text.contains("名名") {
                return Err(Failure::new(
                    "lossless",
                    "the tree's text isn't the input",
                    "",
                ));
            }
            Ok(vec![])
        });
    });
    assert!(report.contains("2 distinct failures"), "{report}");
    assert!(
        report.contains(
            "property `ranges in bounds` broken: S013 has a range that splits a character"
        ),
        "{report}"
    );
    assert!(
        report.contains("property `lossless` broken: the tree's text isn't the input"),
        "{report}"
    );
    assert!(report.contains("&[(\"file\", \"é3\")]"), "{report}");
    assert!(report.contains("&[(\"file\", \"名名\")]"), "{report}");
}

#[test]
fn a_clean_run_counts_what_its_cases_exercised() {
    let summary = Fuzz::fixed("clean", 5, 120).run(texts_with_a_needle, |input| {
        Ok(if input.files[0].1.contains("é3") {
            vec!["needle", "any"]
        } else {
            vec!["any"]
        })
    });
    assert_eq!(summary.cases, 120);
    assert_eq!(summary.count("any"), 120);
    assert!(summary.count("needle") > 20 && summary.count("needle") < 60);
    summary.assert_share("needle", 6);
    let short = panic_message(|| summary.assert_share("needle", 2));
    assert!(short.contains("fewer than one in 2"), "{short}");
}

/// What a run of `cases` cases says when `count` of them exercised `part`.
fn summary_of(count: usize, cases: usize, is_other_seed: bool) -> Summary {
    Summary {
        cases,
        exercised: BTreeMap::from([("part", count)]),
        elapsed: Duration::ZERO,
        is_other_seed,
    }
}

fn says_too_few(summary: &Summary, one_in: usize) {
    let message = panic_message(|| summary.assert_share("part", one_in));
    let (count, cases) = (summary.count("part"), summary.cases);
    assert_eq!(
        message,
        format!("only {count} of {cases} cases exercised `part`, fewer than one in {one_in}")
    );
}

#[test]
fn the_tests_own_seed_is_held_to_the_exact_share() {
    summary_of(15, 300, false).assert_share("part", 20);
    says_too_few(&summary_of(14, 300, false), 20);
    says_too_few(&summary_of(249, 5_000, false), 20);
}

#[test]
fn another_seed_fails_only_when_chance_doesnt_explain_how_few_cases_exercised_a_part() {
    // Four standard deviations below 250 is 188.4.
    for (count, cases, one_in) in [(11, 300, 20), (1, 300, 20), (189, 5_000, 20), (120, 120, 1)] {
        summary_of(count, cases, true).assert_share("part", one_in);
    }
    for (count, cases, one_in) in [(188, 5_000, 20), (0, 300, 20), (119, 120, 1)] {
        says_too_few(&summary_of(count, cases, true), one_in);
    }
}

#[test]
fn a_run_says_whether_its_seed_is_the_tests_own() {
    let run = |seed: Option<&str>| {
        let seed_only = |key: &str| seed.filter(|_| key == "LAROS_FUZZ_SEED").map(str::to_owned);
        Fuzz::from_vars("seeded", 1, seed_only).run(|_| Input::one("file", "a"), |_| Ok(vec![]))
    };
    assert!(!run(None).is_other_seed);
    assert!(run(Some("4")).is_other_seed);
}

#[test]
fn assert_passes_reports_a_panic_as_a_broken_property() {
    let input = Input::one("lib/a.lr", "a\r\n\u{feff}");
    let message = panic_message(|| {
        assert_passes(&input, |_| panic!("boom"));
    });
    assert!(
        message.contains("property `no panic` broken: panicked at"),
        "{message}"
    );
    assert!(message.contains("detail: boom"), "{message}");
    assert!(
        message.contains(r#"input: &[("lib/a.lr", "a\r\n\u{feff}")]"#),
        "{message}"
    );
    assert_eq!(assert_passes(&input, |_| Ok(vec!["fine"])), ["fine"]);
}

#[test]
fn a_case_much_slower_per_byte_than_the_rest_is_reported_as_slow() {
    let report = panic_message(|| {
        Fuzz::fixed("needle slow", 7, 40)
            .with_limits(Duration::from_secs(30), Duration::from_millis(500))
            .run(texts_with_a_needle, |input| {
                if input.files[0].1.contains("é3") {
                    pretend_to_use(Duration::from_secs(1));
                }
                Ok(vec![])
            });
    });
    assert!(
        report.contains(
            "property `takes time linear in its input` broken: much slower per byte than the \
             median case"
        ),
        "{report}"
    );
}

/// Calls itself until its frames take at least `bytes` of stack, measured from the first.
pub(super) fn use_stack(bytes: usize) -> usize {
    fn down_from(first: usize, bytes: usize) -> usize {
        let frame = black_box([0u8; 512]);
        let used = first.abs_diff(frame.as_ptr().addr());
        if used >= bytes {
            return used;
        }
        // The frame is read after the call too, so it can't be reused for it.
        down_from(first, bytes) + usize::from(black_box(&frame)[0])
    }
    let first = black_box(0u8);
    down_from(std::ptr::from_ref(&first).addr(), bytes)
}

/// A thread's default stack is two megabytes, and this runs on one of one: a case that uses
/// most of it passes. One that uses more ends the process: see [`super::reproducing`].
#[test]
fn a_case_may_use_most_of_a_stack_of_one_megabyte() {
    assert_eq!(CASE_STACK, 1024 * 1024);
    let summary = Fuzz::fixed("shallow", 8, 8).run(texts_with_a_needle, |_| {
        black_box(use_stack(CASE_STACK / 4 * 3));
        Ok(vec!["used most"])
    });
    assert_eq!(summary.count("used most"), 8);
}

#[test]
fn a_failure_of_whole_inputs_shows_its_shortest_case_and_no_cut_one() {
    let report = panic_message(|| {
        Fuzz::fixed("whole", 9, 60)
            .reporting_whole_inputs()
            .run(texts_with_a_needle, |input| {
                let holds_it = input.files[0].1.contains("é3");
                let failure = Failure::new("no needle", "a needle", format!("{}", input.len()));
                if holds_it { Err(failure) } else { Ok(vec![]) }
            });
    });
    let shortest = (0..60)
        .map(|case| texts_with_a_needle(&mut Rng::for_case(9, case)))
        .filter(|input| input.files[0].1.contains("é3"))
        .min_by_key(Input::len)
        .expect("a case with the needle");
    assert!(report.contains(&shortest.to_rust()), "{report}");
    assert!(
        report.contains(&format!("detail: {}\n", shortest.len())),
        "{report}"
    );
    assert!(!report.contains("minimized input"), "{report}");
}

/// Seven inputs of a list, the one at 4 with `needle` in it.
fn a_list_with(needle: &str) -> Vec<Input> {
    let text = |index| if index == 4 { needle } else { "a" };
    (0..7)
        .map(|index| Input::one("file", text(index)))
        .collect()
}

#[test]
fn each_input_of_a_list_is_checked_once() {
    let check = |input: &Input| {
        let is_the_other = input.files[0].1 == "b";
        Ok(vec![if is_the_other { "the other" } else { "any" }])
    };
    let summary = Fuzz::fixed("list", 0, 0).run_each(a_list_with("b"), check);
    let exercised = BTreeMap::from([("any", 6), ("the other", 1)]);
    assert_eq!((summary.cases, summary.exercised), (7, exercised));
}

#[test]
fn a_failing_input_of_a_list_is_reported_by_its_place_there() {
    let report = panic_message(|| {
        Fuzz::fixed("list", 0, 0).run_each(a_list_with("b\né3"), |input| {
            assert!(!input.files[0].1.contains("é3"), "found the needle");
            Ok(vec![])
        });
    });
    assert!(report.contains("in 1 case(s): [4]"), "{report}");
    assert!(report.contains("LAROS_FUZZ_CASE=4 "), "{report}");
    assert!(report.contains("&[(\"file\", \"é3\")]"), "{report}");
}
