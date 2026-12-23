//! The tests of the measuring itself: slow work is reported, linear work never is.

use std::hint::black_box;
use std::panic;

use super::shapes::nest;
use super::*;
use crate::fuzz::busy::beside_busy_threads;
use crate::fuzz::processor_time::use_up;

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
    // Eight times 120 levels is under the limit of 1,000; eight times 1,000 is past it.
    assert_eq!(nest.counts(), [120, 1_000]);
    assert_eq!(row.counts().len(), 1);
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

#[test]
fn a_panic_of_the_work_is_reported_with_its_place() {
    let report = report_of("panics", |_| panic!("boom"));
    assert!(
        report.contains("boom") && report.contains("growth/tests.rs"),
        "{report}"
    );
}
