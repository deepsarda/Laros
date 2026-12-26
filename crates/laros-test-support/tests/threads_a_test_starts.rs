//! `LAROS_TEST_PROCESSORS` limits how many threads a test starts to share its work out, and changes
//! nothing else: the same cases run, with the same seeds, and a failure has the same report.
//!
//! The tests of one program share its environment, so none of them changes it here. What depends on
//! the setting is asked of an ignored test, run in a process of its own with a value of the setting.

use std::any::Any;
use std::collections::HashSet;
use std::env;
use std::ffi::{OsStr, OsString};
use std::panic::{self, AssertUnwindSafe};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

use laros_test_support::fuzz::growth::{Shape, assert_linear};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng, use_up};
use laros_test_support::threads_to_start;

const SETTING: &str = "LAROS_TEST_PROCESSORS";

/// What stands around the text that an ignored test [says](say).
const SAID: &str = "<<<\n";
const OVER: &str = "\n>>>";

fn say(text: &str) {
    println!("{SAID}{text}{OVER}");
}

/// What the ignored `test` says in a process of its own, where the setting is `value`, or unset.
fn said_by(test: &str, value: Option<&OsStr>) -> String {
    let mut command = Command::new(env::current_exe().expect("this test program"));
    command
        .args(["--ignored", "--nocapture", "--test-threads=2", "--exact"])
        .arg(test)
        .env("CARGO_PKG_NAME", env!("CARGO_PKG_NAME"));
    for name in [
        SETTING,
        "LAROS_FUZZ_SEED",
        "LAROS_FUZZ_CASE",
        "LAROS_FUZZ_CASES",
    ] {
        command.env_remove(name);
    }
    let output = command
        .envs(value.map(|value| (SETTING, value)))
        .output()
        .expect("run this test program again");
    let printed = [output.stdout, output.stderr].concat();
    let printed = String::from_utf8_lossy(&printed);
    let said = printed
        .split_once(SAID)
        .and_then(|(_, said)| said.split_once(OVER));
    let (said, _) = said.unwrap_or_else(|| panic!("{test} with {value:?}: {printed}"));
    assert!(output.status.success(), "{test} with {value:?}: {printed}");
    said.to_owned()
}

fn message_of(panicked: &(dyn Any + Send)) -> String {
    let message = panicked.downcast_ref::<String>().cloned();
    message.unwrap_or_else(|| String::from("a panic with no message of its own"))
}

/// The error for a setting that's shown as `value`.
fn no_number(value: &str) -> String {
    format!("LAROS_TEST_PROCESSORS={value} is not a whole number above zero")
}

/// How many threads some tests would start by themselves.
const WANTED: [usize; 5] = [1, 2, 3, 8, 12];

#[test]
#[ignore = "says what depends on the setting: run by the tests below"]
fn says_how_many_of_the_wanted_threads_are_started() {
    match panic::catch_unwind(|| WANTED.map(threads_to_start)) {
        Ok(started) => say(&format!("{started:?}")),
        Err(panicked) => say(&message_of(&*panicked)),
    }
}

#[test]
fn a_test_starts_as_many_threads_as_without_the_setting_or_the_setting_if_thats_fewer() {
    for (value, started) in [
        (None, WANTED),
        (Some("1"), [1, 1, 1, 1, 1]),
        (Some("2"), [1, 2, 2, 2, 2]),
        (Some("3"), [1, 2, 3, 3, 3]),
        (Some("8"), [1, 2, 3, 8, 8]),
        (Some("12"), WANTED),
        (Some("1000"), WANTED),
    ] {
        let said = said_by(
            "says_how_many_of_the_wanted_threads_are_started",
            value.map(OsStr::new),
        );
        assert_eq!(said, format!("{started:?}"), "{value:?}");
    }
}

/// A `3`, and then what's no part of any Unicode text.
#[cfg(windows)]
fn three_and_no_unicode() -> OsString {
    use std::os::windows::ffi::OsStringExt as _;
    OsString::from_wide(&[u16::from(b'3'), 0xD800])
}

#[cfg(unix)]
fn three_and_no_unicode() -> OsString {
    use std::os::unix::ffi::OsStringExt as _;
    OsString::from_vec(vec![b'3', 0xFF])
}

/// Read as "no limit", a slip in the value would start every thread again without a word.
#[test]
fn a_setting_that_is_no_whole_number_above_zero_is_an_error_that_shows_it() {
    let no_unicode = three_and_no_unicode();
    // `20x` is a value of `LAROS_FUZZ_CASES`.
    let values = ["0", "", "x", "-1", "2.5", "20x"].map(|value| (OsStr::new(value), value));
    for (value, shown) in values.into_iter().chain([(&*no_unicode, "3\u{fffd}")]) {
        let said = said_by(
            "says_how_many_of_the_wanted_threads_are_started",
            Some(value),
        );
        assert_eq!(said, no_number(shown), "{value:?}");
    }
}

fn some_animals(rng: &mut Rng) -> Input {
    let animals = ["ant", "bee", "cat", "dog", "eel", "fox", "wasp", "hornet"];
    let some: Vec<&str> = (0..rng.between(2, 4))
        .map(|_| *rng.pick(&animals))
        .collect();
    Input::one("file", some.join(" "))
}

/// Each case that a property test of 12 cases checks, by the name of its thread, which holds its seed,
/// and then how the test ends.
fn cases_and_ending(
    name: &'static str,
    check: impl Fn(&str) -> Result<Exercised, Failure> + Send + Sync + 'static,
) -> String {
    let checked = Arc::new(Mutex::new(Vec::new()));
    let seen = checked.clone();
    let ended = panic::catch_unwind(AssertUnwindSafe(|| {
        Fuzz::new(name, 12).run(some_animals, move |input| {
            let text = &input.files[0].1;
            let thread = thread::current().name().unwrap_or_default().to_owned();
            // What's minimized is no case, and its thread's name has none.
            if let Some((_, case)) = thread.split_once(" case=") {
                let case: usize = case.parse().expect("a case's number");
                let case = (case, format!("{thread}: {text:?}"));
                seen.lock().expect("cases lock").push(case);
                // With several threads, cases that come later finish before this one.
                if text.contains("hornet") {
                    thread::sleep(Duration::from_millis(50));
                }
            }
            check(text)
        })
    }));
    let mut cases = std::mem::take(&mut *checked.lock().expect("cases lock"));
    cases.sort();
    let cases: String = cases
        .into_iter()
        .map(|(_, case)| format!("{case}\n"))
        .collect();
    match ended {
        Ok(summary) => format!(
            "{cases}passed: {} cases, {:?}\n",
            summary.cases, summary.exercised
        ),
        Err(panicked) => format!("{cases}failed: {}\n", message_of(&*panicked)),
    }
}

#[test]
#[ignore = "says what depends on the setting: run by the tests below"]
fn says_which_cases_two_property_tests_check_and_how_they_end() {
    let passes = cases_and_ending("animals", |text| {
        let has_fox = text.contains("fox").then_some("has a fox");
        Ok(["checked"].into_iter().chain(has_fox).collect())
    });
    let fails = cases_and_ending("some animals", |text| {
        for animal in ["hornet", "wasp"] {
            if text.contains(animal) {
                let detail = format!("in {} bytes", text.len());
                return Err(Failure::new("no stings", format!("a {animal}"), detail));
            }
        }
        Ok(vec!["checked"])
    });
    say(&format!("{passes}\n{fails}"));
}

#[test]
fn a_property_test_checks_the_same_cases_and_reports_the_same_failures_on_any_number_of_threads() {
    let test = "says_which_cases_two_property_tests_check_and_how_they_end";
    let unset = said_by(test, None);
    insta::assert_snapshot!("cases_and_endings_of_two_property_tests", unset);
    for value in ["1", "3"] {
        assert_eq!(said_by(test, Some(OsStr::new(value))), unset, "{value}");
    }
}

#[test]
fn a_property_test_with_a_wrong_setting_checks_no_case_and_fails_with_its_error() {
    let said = said_by(
        "says_which_cases_two_property_tests_check_and_how_they_end",
        Some(OsStr::new("0")),
    );
    let failed = format!("failed: {}\n", no_number("0"));
    assert_eq!(said, format!("{failed}\n{failed}"));
}

/// How many threads a property test starts by itself: one for each processor, up to 8.
fn threads_of_a_property_test() -> usize {
    thread::available_parallelism()
        .map_or(4, usize::from)
        .min(8)
}

#[test]
#[ignore = "says what depends on the setting: run by the test below"]
fn says_how_many_threads_check_the_cases_of_a_property_test() {
    let expected = threads_to_start(threads_of_a_property_test());
    let own = thread::current().id();
    let arrived = Arc::new((Mutex::new(HashSet::new()), Condvar::new()));
    let threads = arrived.clone();
    // The threads that the cases are shared among make the inputs. The first one is made before that, on
    // the test's own.
    let generate = move |_: &mut Rng| {
        let this = thread::current().id();
        let (threads, one_more) = &*threads;
        let mut threads = threads.lock().expect("threads lock");
        if this != own && threads.insert(this) {
            one_more.notify_all();
            // So none has taken all of the cases before the others start, nor before any that's too many.
            let limit = Duration::from_secs(10);
            let too_few = |threads: &mut HashSet<_>| threads.len() < expected;
            let waited = one_more.wait_timeout_while(threads, limit, too_few);
            drop(waited.expect("threads lock"));
            thread::sleep(Duration::from_millis(100));
        }
        Input::one("file", "a")
    };
    Fuzz::new("threads", 60).run(generate, |_| Ok(vec![]));
    say(&arrived.0.lock().expect("threads lock").len().to_string());
}

#[test]
fn a_property_test_shares_its_cases_out_among_no_more_threads_than_the_setting() {
    let by_itself = threads_of_a_property_test();
    for (value, threads) in [
        (Some("1"), 1),
        (Some("3"), by_itself.min(3)),
        (Some("1000"), by_itself),
        (None, by_itself),
    ] {
        let said = said_by(
            "says_how_many_threads_check_the_cases_of_a_property_test",
            value.map(OsStr::new),
        );
        assert_eq!(said, threads.to_string(), "{value:?}");
    }
}

/// How many threads a growth test starts by itself: one for each two processors, up to 6.
fn threads_of_a_growth_test() -> usize {
    thread::available_parallelism()
        .map_or(2, |processors| processors.get() / 2)
        .clamp(1, 6)
}

/// Rows of names, each told apart by its first letter. The shorter text of each is about 2,000 bytes
/// long, and the longer one eight times as long.
fn rows<const N: usize>(letters: [&'static str; N]) -> [Shape; N] {
    letters.map(|letter| Shape {
        name: letter,
        levels: 0,
        before: letter,
        open: " x",
        middle: "",
        close: "",
        after: "",
    })
}

/// The threads that work was timed on, and how many of them were at it at once: now, and at most.
/// Each text is timed on a thread of its own, which the thread that started it waits for. So there
/// are as many at once as there are threads that the texts are shared among.
struct Timed {
    on: Vec<ThreadId>,
    now: usize,
    most: usize,
}

static TIMED: (Mutex<Timed>, Condvar) = (
    Mutex::new(Timed {
        on: Vec::new(),
        now: 0,
        most: 0,
    }),
    Condvar::new(),
);

/// Work that waits, in its first run on a thread, until the expected threads are at it.
fn wait_for_the_others(_: &str) {
    let this = thread::current().id();
    let (timed, one_more) = &TIMED;
    let mut at_it = timed.lock().expect("threads lock");
    if at_it.on.contains(&this) {
        return;
    }
    at_it.on.push(this);
    at_it.now += 1;
    at_it.most = at_it.most.max(at_it.now);
    one_more.notify_all();
    let expected = threads_to_start(threads_of_a_growth_test());
    let limit = Duration::from_secs(10);
    let waited = one_more.wait_timeout_while(at_it, limit, |timed| timed.most < expected);
    drop(waited.expect("threads lock"));
    // Any that's too many comes now.
    thread::sleep(Duration::from_millis(100));
    timed.lock().expect("threads lock").now -= 1;
}

#[test]
#[ignore = "says what depends on the setting: run by the test below"]
fn says_how_many_threads_the_texts_of_a_growth_test_are_shared_among() {
    // More texts than threads, whatever the setting.
    let rows = rows(["a", "b", "c", "d", "e", "f", "g", "h"]);
    assert_linear("threads", &rows, wait_for_the_others);
    let timed = TIMED.0.lock().expect("threads lock");
    say(&format!("{} texts, {} at once", timed.on.len(), timed.most));
}

#[test]
fn a_growth_test_shares_its_texts_out_among_no_more_threads_than_the_setting() {
    let by_itself = threads_of_a_growth_test();
    for (value, threads) in [
        (Some("1"), 1),
        (Some("3"), by_itself.min(3)),
        (Some("1000"), by_itself),
        (None, by_itself),
    ] {
        let said = said_by(
            "says_how_many_threads_the_texts_of_a_growth_test_are_shared_among",
            value.map(OsStr::new),
        );
        assert_eq!(said, format!("8 texts, {threads} at once"), "{value:?}");
    }
}

/// Takes a tenth of `tenths` times as long on the longer text as linear work does. That much processor
/// time is used up, whatever else the machine is doing.
fn take(text: &str, tenths: u32) {
    let eighths = u32::try_from(text.len() / 2_000).expect("a short text");
    let tenths = if eighths == 1 { 10 } else { tenths };
    use_up(Duration::from_micros(50) * eighths * tenths);
}

/// Linear work on `d`, and slow work on the others, but so little slower on `b` that it's in doubt.
fn slow_on_some(text: &str) {
    let tenths = match text.chars().next() {
        Some('a') => 42,
        Some('b') => 21,
        Some('c') => 65,
        _ => 10,
    };
    take(text, tenths);
}

/// Work that panics on some texts, and on the first of them last when they're read at once.
fn panics_on_some(text: &str) {
    if text.starts_with('a') {
        thread::sleep(Duration::from_millis(200));
    }
    assert!(!text.starts_with(['a', 'b', 'd', 'f']), "at {}", &text[..1]);
    take(text, 10);
}

/// What a growth test of `rows` fails with.
fn report_of_growth(name: &'static str, rows: &[Shape], work: fn(&str)) -> String {
    let ended = panic::catch_unwind(|| assert_linear(name, rows, work));
    message_of(&*ended.expect_err("work that fails"))
}

/// Each text that the report of a growth test names, without its times and how it's written, and behind it
/// what the panic on it said.
fn told_by(report: &str) -> impl Iterator<Item = &str> {
    report.lines().filter_map(|line| {
        if let Some(text) = line.strip_prefix("- ") {
            return text.split(':').next();
        }
        let panic = line.strip_prefix("    property `no panic` broken: panicked at ")?;
        panic.rsplit(": ").next()
    })
}

#[test]
#[ignore = "says what depends on the setting: run by the test below"]
fn says_which_texts_two_growth_tests_report() {
    let slow = report_of_growth("slow", &rows(["a", "b", "c", "d"]), slow_on_some);
    let rows = rows(["a", "b", "c", "d", "e", "f"]);
    let panics = report_of_growth("panics", &rows, panics_on_some);
    let said: Vec<&str> = told_by(&slow).chain(told_by(&panics)).collect();
    say(&said.join("\n"));
}

/// The slowest is first, then the others that are slow for sure, then those in doubt. Panics are in the
/// order of their texts, whichever ends first.
#[test]
fn a_growth_test_reports_the_same_texts_in_the_same_order_on_any_number_of_threads() {
    let expected = [
        "c, 8000 times",
        "a, 8000 times",
        "b, 8000 times",
        "a, 8000 times",
        "at a",
        "b, 8000 times",
        "at b",
        "d, 8000 times",
        "at d",
        "f, 8000 times",
        "at f",
    ]
    .join("\n");
    for value in [None, Some("1")] {
        let said = said_by(
            "says_which_texts_two_growth_tests_report",
            value.map(OsStr::new),
        );
        assert_eq!(said, expected, "{value:?}");
    }
}
