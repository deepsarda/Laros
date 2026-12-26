//! A failure is reproduced by what its report prints: the seed and the case, through the
//! environment variables, in a process of its own. Each property here fails on purpose, so it's
//! ignored, and the tests below run it in a child process.

use std::process::Command;
use std::time::Duration;

use super::tests::{texts_with_a_needle, use_stack};
use super::{CASE_STACK, Fuzz};
use crate::fuzz::processor_time::pretend_to_use;

/// [`run_test`] of an ignored test of this module.
fn run(test: &str, vars: &[(&str, &str)]) -> (bool, String) {
    run_test(&path_of(test), vars)
}

fn path_of(test: &str) -> String {
    format!("fuzz::runner::reproducing::{test}")
}

/// Runs the ignored test at the path `test` in a process of its own, with `vars` in its
/// environment: whether it passed, and everything it printed.
pub(super) fn run_test(test: &str, vars: &[(&str, &str)]) -> (bool, String) {
    let mut command = Command::new(std::env::current_exe().expect("this test binary"));
    command
        .args(["--ignored", "--nocapture", "--exact"])
        .arg(test)
        .env("CARGO_PKG_NAME", "laros-test-support");
    for name in ["LAROS_FUZZ_SEED", "LAROS_FUZZ_CASE", "LAROS_FUZZ_CASES"] {
        command.env_remove(name);
    }
    let output = command
        .envs(vars.iter().copied())
        .output()
        .expect("run this test binary again");
    let printed = [output.stdout, output.stderr].concat();
    let printed = String::from_utf8_lossy(&printed).into_owned();
    assert!(printed.contains("running 1 test"), "{test}: {printed}");
    (output.status.success(), printed)
}

/// The seed and the case of the report's first `reproduce:` line, which runs the test at the path
/// `test` alone.
pub(super) fn reproduce_line(test: &str, printed: &str) -> (String, String) {
    let line = printed
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("reproduce: "))
        .unwrap_or_else(|| panic!("no line to reproduce in {printed}"));
    let mut words = line.split(' ');
    let mut value = |name: &str| {
        let word = words.next().and_then(|word| word.strip_prefix(name));
        word.unwrap_or_else(|| panic!("no {name} in {line}"))
            .to_owned()
    };
    let (seed, case) = (value("LAROS_FUZZ_SEED="), value("LAROS_FUZZ_CASE="));
    let command: Vec<&str> = words.collect();
    assert_eq!(
        command.join(" "),
        format!("cargo test -p laros-test-support --lib -- --exact {test}")
    );
    (seed, case)
}

/// Runs `test` whole, then as its report says to reproduce its first failure, and checks that
/// the second run fails in the same way, `failure`, on that one case.
fn assert_reproduces(test: &str, failure: &str) {
    let (passed, whole) = run(test, &[("LAROS_FUZZ_SEED", "0x2a")]);
    assert!(!passed && whole.contains(failure), "{whole}");
    let (seed, case) = reproduce_line(&path_of(test), &whole);
    assert_eq!(seed, "0x2a", "{whole}");

    let vars = [("LAROS_FUZZ_SEED", &*seed), ("LAROS_FUZZ_CASE", &*case)];
    let (passed, alone) = run(test, &vars);
    assert!(!passed && alone.contains(failure), "{alone}");
    assert!(
        alone.contains(&format!("(seed 0x2a, case {case} alone)")),
        "{alone}"
    );
    assert_eq!(reproduce_line(&path_of(test), &alone), (seed, case));
    let input = |printed: &str| {
        let from = printed.find("input of case").expect("an input");
        printed[from..].lines().nth(1).map(str::to_owned)
    };
    assert_eq!(input(&whole), input(&alone));
}

#[test]
#[ignore = "fails on purpose: run by the tests below"]
fn a_property_that_panics_on_some_texts() {
    Fuzz::new("needle", 60).run(texts_with_a_needle, |input| {
        assert!(!input.files[0].1.contains("é3"), "found the needle");
        Ok(vec![])
    });
}

#[test]
#[ignore = "fails on purpose: run by the tests below"]
fn a_property_that_is_slow_on_some_texts() {
    Fuzz::new("slow needle", 240)
        .with_limits(Duration::from_secs(30), Duration::from_millis(500))
        .run(texts_with_a_needle, |input| {
            if input.files[0].1.contains("é3") {
                pretend_to_use(Duration::from_secs(1));
            }
            Ok(vec![])
        });
}

#[test]
#[ignore = "ends its process on purpose: run by the tests below"]
fn a_property_that_overflows_a_stack_of_one_megabyte_on_some_texts() {
    Fuzz::new("deep needle", 60).run(texts_with_a_needle, |input| {
        if input.files[0].1.contains("é3") {
            // Well within a thread's default stack of two megabytes.
            std::hint::black_box(use_stack(CASE_STACK + CASE_STACK / 4));
        }
        Ok(vec![])
    });
}

#[test]
fn a_panic_is_reproduced_from_the_seed_and_the_case_its_report_prints() {
    assert_reproduces(
        "a_property_that_panics_on_some_texts",
        "detail: found the needle",
    );
}

/// A case alone has no others to be slower than, so it's compared with a sample of them.
#[test]
fn a_slow_case_is_reproduced_from_the_seed_and_the_case_its_report_prints() {
    assert_reproduces(
        "a_property_that_is_slow_on_some_texts",
        "property `takes time linear in its input` broken",
    );
}

/// The thread's name, which the runtime prints when it stops the process, is all that's left.
///
/// The runtime writes that line in pieces, so those of two cases that overflow at once would mix, and
/// name neither. The runner can't put them in order, since the process ends there. So one case runs at a
/// time here, as [`Fuzz`] tells a person to run it who meets such a line.
#[test]
fn a_stack_overflow_names_the_seed_and_the_case_that_caused_it() {
    let test = "a_property_that_overflows_a_stack_of_one_megabyte_on_some_texts";
    let one_at_a_time = ("LAROS_TEST_PROCESSORS", "1");
    let named = |printed: &str| {
        let line = printed.lines().find(|line| line.contains("overflowed"));
        let line = line.unwrap_or_else(|| panic!("no overflow in {printed}"));
        let (_, after) = line
            .split_once("laros-fuzz deep needle seed=0x2a case=")
            .unwrap_or_else(|| panic!("no case in {line}"));
        let digits = after.find(|c: char| !c.is_ascii_digit());
        after[..digits.unwrap_or(after.len())].to_owned()
    };
    let (passed, whole) = run(test, &[("LAROS_FUZZ_SEED", "0x2a"), one_at_a_time]);
    assert!(!passed, "{whole}");
    let case = first_case(true);
    assert_eq!(named(&whole), case);
    let vars = [("LAROS_FUZZ_SEED", "0x2a"), ("LAROS_FUZZ_CASE", &*case)];
    let (passed, alone) = run(test, &vars);
    assert!(!passed, "{alone}");
    assert_eq!(named(&alone), case);
}

/// The first case of seed 0x2a whose text has a needle, or has none.
fn first_case(has_needle: bool) -> String {
    let is_wanted = |case: &usize| {
        let mut rng = crate::fuzz::Rng::for_case(0x2a, *case);
        texts_with_a_needle(&mut rng).files[0].1.contains("é3") == has_needle
    };
    (0..).find(is_wanted).expect("such a case").to_string()
}

#[test]
fn a_case_with_nothing_wrong_passes_alone() {
    let clean = first_case(false);
    let vars = [("LAROS_FUZZ_SEED", "0x2a"), ("LAROS_FUZZ_CASE", &*clean)];
    let (passed, printed) = run("a_property_that_panics_on_some_texts", &vars);
    assert!(passed, "{printed}");
    assert!(
        printed.contains("property test `needle`: 1 cases"),
        "{printed}"
    );
}

/// What each variable changes, and nothing else.
#[test]
fn each_variable_changes_what_a_run_does() {
    let with = |vars: &[(&str, &str)]| {
        Fuzz::from_vars("named", 300, |key| {
            let var = vars.iter().find(|(name, _)| *name == key);
            var.map(|(_, value)| (*value).to_owned())
        })
    };
    let default = with(&[]);
    assert_eq!(
        default,
        Fuzz::fixed("named", crate::fuzz::seed_of("named"), 300)
    );
    let seeded = Fuzz {
        seed: 0x2a,
        is_other_seed: true,
        ..default.clone()
    };
    assert_eq!(with(&[("LAROS_FUZZ_SEED", "0x2a")]), seeded);
    assert_eq!(with(&[("LAROS_FUZZ_SEED", " 42 ")]), seeded);
    let own = format!("{:#x}", crate::fuzz::seed_of("named"));
    assert_eq!(with(&[("LAROS_FUZZ_SEED", &own)]), default);
    let of = |cases| Fuzz {
        cases,
        hang_limit: Duration::from_secs(300),
        ..default.clone()
    };
    assert_eq!(with(&[("LAROS_FUZZ_CASES", "50000")]), of(50_000));
    assert_eq!(with(&[("LAROS_FUZZ_CASES", "20x")]), of(6_000));
    let only = Fuzz {
        only: Some(17),
        ..default.clone()
    };
    assert_eq!(with(&[("LAROS_FUZZ_CASE", "17")]), only);
}

#[test]
#[should_panic(expected = "LAROS_FUZZ_CASES=many is not a number")]
fn a_variable_that_is_no_number_is_refused() {
    let _ = Fuzz::from_vars("named", 300, |key| {
        (key == "LAROS_FUZZ_CASES").then(|| String::from("many"))
    });
}
