//! Work that never finishes ends its process, after a report that names it. So each test here that
//! never finishes is ignored, and the tests below run it in a child process. One prints
//! [`WENT_ON`] when its process goes on after all.

use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use super::ending::in_time_of;
use super::memory::limit_memory_to;
use super::reproducing::{reproduce_line, run_test};
use super::tests::texts_with_a_needle;
use super::thread_of_case::assert_passes_within;
use crate::fuzz::growth::{Shape, assert_linear_within};
use crate::fuzz::{Failure, Fuzz, Input, Rng};

const WENT_ON: &str = "the test went on";

/// Long enough for a case that does nothing, on a busy machine too.
const LIMIT: Duration = Duration::from_secs(1);

/// Nothing is slow by this one: only [`LIMIT`] is tested here.
const NEVER_SLOW: Duration = Duration::from_secs(60);

/// Takes memory as a loop that adds nodes does, up to 64 MiB, and goes on for good.
fn never_finish() -> ! {
    let mut nodes = Vec::new();
    loop {
        if nodes.len() < 64 {
            nodes.push(vec![1_u8; 1 << 20]);
        } else {
            thread::sleep(Duration::from_secs(1));
        }
    }
}

fn say_if_it_goes_on(f: impl FnOnce()) {
    let _ = panic::catch_unwind(AssertUnwindSafe(f));
    println!("{WENT_ON}");
}

/// Everything that the ignored test printed, which failed and ended its process.
fn printed_by(test: &str, vars: &[(&str, &str)]) -> String {
    let (passed, printed) = run_test(&path_of(test), vars);
    assert!(!passed && !printed.contains(WENT_ON), "{printed}");
    assert!(
        printed.contains("The whole test program ends here"),
        "{printed}"
    );
    printed
}

fn path_of(test: &str) -> String {
    format!("fuzz::runner::hanging::{test}")
}

#[test]
#[ignore = "never finishes on purpose: run by the tests below"]
fn a_property_that_never_finishes_on_some_texts() {
    say_if_it_goes_on(|| {
        Fuzz::new("endless needle", 60)
            .with_limits(LIMIT, NEVER_SLOW)
            .run(texts_with_a_needle, |input| {
                if input.files[0].1.contains("é3") {
                    never_finish();
                }
                Ok(vec![])
            });
    });
}

#[test]
fn a_case_that_never_finishes_is_reported_and_ends_the_process() {
    let test = "a_property_that_never_finishes_on_some_texts";
    let whole = printed_by(test, &[("LAROS_FUZZ_SEED", "0x2a")]);
    let broken = "property `terminates` broken: never finished";
    assert_eq!(whole.matches(broken).count(), 1, "{whole}");
    assert!(!whole.contains("minimized input"), "{whole}");
    let input = |printed: &str| {
        let from = printed.find("input of case").expect("an input");
        printed[from..].lines().nth(1).map(str::to_owned)
    };
    assert!(input(&whole).is_some_and(|it| it.contains("é3")), "{whole}");

    let (seed, case) = reproduce_line(&path_of(test), &whole);
    assert_eq!(seed, "0x2a", "{whole}");
    let vars = [("LAROS_FUZZ_SEED", &*seed), ("LAROS_FUZZ_CASE", &*case)];
    let alone = printed_by(test, &vars);
    assert!(alone.contains(broken), "{alone}");
    assert_eq!(input(&alone), input(&whole));
}

#[test]
#[ignore = "never finishes on purpose: run by the test below"]
fn a_property_that_never_finishes_on_a_part_of_a_failing_text() {
    say_if_it_goes_on(|| {
        let text = |_: &mut _| Input::one("file", "a\né3\n");
        Fuzz::new("endless part", 1)
            .with_limits(LIMIT, NEVER_SLOW)
            .run(text, |input| {
                let text = &input.files[0].1;
                match (text.contains('é'), text.contains('3')) {
                    (true, true) => Err(Failure::new("no needle", "a needle", "")),
                    (true, false) => never_finish(),
                    _ => Ok(vec![]),
                }
            });
    });
}

#[test]
fn a_candidate_that_never_finishes_ends_the_process_after_the_failure_is_reported() {
    let printed = printed_by(
        "a_property_that_never_finishes_on_a_part_of_a_failing_text",
        &[],
    );
    for part in [
        "property `no needle` broken: a needle",
        "input of case 0, the shortest (6 bytes):\n      &[(\"file\", \"a\\né3\\n\")]",
        "Minimizing stopped at an input that was still running after 1s:\n      &[(\"file\", \"é\")]",
    ] {
        assert!(printed.contains(part), "{part:?} isn't in {printed}");
    }
}

#[test]
#[ignore = "never finishes on purpose: run by the test below"]
fn a_generator_that_never_finishes() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    say_if_it_goes_on(|| {
        let generate = |_: &mut Rng| match CALLS.fetch_add(1, Ordering::Relaxed) {
            // The input that's made before any case is timed.
            0 => Input::one("file", "a"),
            _ => never_finish(),
        };
        Fuzz::new("endless generator", 1)
            .with_limits(LIMIT, NEVER_SLOW)
            .run(generate, |_| Ok(vec![]));
    });
}

#[test]
fn a_generator_that_never_finishes_ends_the_process_and_names_the_case() {
    let printed = printed_by("a_generator_that_never_finishes", &[]);
    let seed = crate::fuzz::seed_of("endless generator");
    let case = format!("endless generator seed={seed:#x} case=0");
    assert!(printed.contains(&case), "{printed}");
}

#[test]
#[ignore = "slow on purpose: run by the test below"]
fn a_generator_that_reads_something_in_once() {
    static ONCE: Once = Once::new();
    let generate = |rng: &mut Rng| {
        ONCE.call_once(|| thread::sleep(LIMIT * 2));
        texts_with_a_needle(rng)
    };
    Fuzz::new("slow to start", 20)
        .with_limits(LIMIT, NEVER_SLOW)
        .run(generate, |_| Ok(vec![]));
}

/// The limit is for a case, and what's read in once is no part of one.
#[test]
fn what_a_generator_reads_in_once_may_take_longer_than_a_case() {
    let (passed, printed) = run_test(&path_of("a_generator_that_reads_something_in_once"), &[]);
    assert!(passed, "{printed}");
}

#[test]
#[ignore = "takes memory on purpose: run by the test below"]
fn a_property_that_takes_too_much_memory() {
    limit_memory_to(48 << 20);
    say_if_it_goes_on(|| {
        let generate = |_: &mut Rng| Input::one("file", "a");
        // No time limit stops it.
        Fuzz::new("hungry", 1)
            .with_limits(Duration::from_secs(3_600), NEVER_SLOW)
            .run(generate, |_| never_finish());
    });
}

#[test]
fn a_case_that_takes_too_much_memory_ends_the_process_before_its_time_is_up() {
    let printed = printed_by("a_property_that_takes_too_much_memory", &[]);
    for part in [
        "property `terminates` broken: never finished",
        " while the program takes ",
        "LAROS_FUZZ_CASE=0 ",
    ] {
        assert!(printed.contains(part), "{part:?} isn't in {printed}");
    }
}

#[test]
#[ignore = "never finishes on purpose: run by the test below"]
fn a_fixed_input_that_never_finishes() {
    say_if_it_goes_on(|| {
        assert_passes_within(LIMIT, &Input::one("file", "fixed"), |_| never_finish());
    });
}

#[test]
fn a_fixed_input_that_never_finishes_ends_the_process() {
    let printed = printed_by("a_fixed_input_that_never_finishes", &[]);
    assert!(printed.contains("&[(\"file\", \"fixed\")]"), "{printed}");
}

#[test]
#[ignore = "never finishes on purpose: run by the test below"]
fn a_list_with_a_text_that_never_finishes() {
    say_if_it_goes_on(|| {
        for text in ["first", "second"] {
            in_time_of(LIMIT, "file", text, || {
                if text == "second" {
                    never_finish();
                }
            });
        }
    });
}

#[test]
fn a_text_of_a_list_that_never_finishes_ends_the_process() {
    let test = "a_list_with_a_text_that_never_finishes";
    let printed = printed_by(test, &[]);
    let report = format!(
        "still running after 1s, on this text:\n      &[(\"file\", \"second\")]\n   reproduce: cargo \
         test -p laros-test-support --lib -- --exact {}\n",
        path_of(test)
    );
    assert!(printed.contains(&report), "{printed}");
}

#[test]
#[ignore = "never finishes on purpose: run by the test below"]
fn growth_of_work_that_never_finishes() {
    const ROW: Shape = Shape {
        name: "names in a row",
        levels: 0,
        before: "<",
        open: "x ",
        middle: "",
        close: "",
        after: ">",
    };
    say_if_it_goes_on(|| {
        assert_linear_within(LIMIT, "endless work", &[ROW], |text| {
            // The small text is about 2,000 bytes long.
            if text.len() > 4_000 {
                never_finish();
            }
        });
    });
}

#[test]
fn work_that_never_finishes_on_a_long_text_ends_the_process_and_names_the_shape() {
    let printed = printed_by("growth_of_work_that_never_finishes", &[]);
    let shape = "- names in a row, 8000 times\n    \"<\" + \"x \" * n + \"\" + \"\" * n + \">\"";
    assert!(printed.contains(shape), "{printed}");
}

#[test]
#[ignore = "slow on purpose: run by the test below"]
fn a_property_that_takes_two_seconds() {
    Fuzz::new("long case", 1)
        .with_limits(NEVER_SLOW, NEVER_SLOW)
        .run(texts_with_a_needle, |_| {
            thread::sleep(Duration::from_secs(2));
            Ok(vec![])
        });
}

/// A process that's stopped for the memory it takes prints no report.
#[test]
fn a_long_run_names_a_case_that_takes_a_while_while_it_runs() {
    let test = path_of("a_property_that_takes_two_seconds");
    let vars = [("LAROS_FUZZ_SEED", "0x2a"), ("LAROS_FUZZ_CASES", "1")];
    let (passed, printed) = run_test(&test, &vars);
    assert!(passed, "{printed}");
    let case = format!(": long case seed=0x2a case=0, in {test}");
    let named: Vec<&str> = printed
        .lines()
        .filter_map(|line| line.strip_suffix(&case))
        .collect();
    let [running, finished] = named[..] else {
        panic!("{case:?} isn't there twice in {printed}");
    };
    assert!(running.starts_with("still running after "), "{printed}");
    assert!(finished.starts_with("finished after "), "{printed}");
}
