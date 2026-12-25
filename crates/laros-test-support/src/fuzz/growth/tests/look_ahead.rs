//! Work that looks ahead from many places of a text. With a bound, it costs more for each byte while the text left
//! is shorter than that, and then the same: it's linear. With none, it's quadratic.
//!
//! How long it takes is a rule here too, as in [`timed_again`](super::timed_again).

use super::timed_again::{ending, rows};
use super::*;

/// How many bytes are looked at in all, from every twentieth byte of `text` on, `bound` at most from each.
fn looked_at(text: &str, bound: usize) -> u32 {
    let places = (0..text.len()).step_by(20);
    let looked_at: usize = places.map(|at| bound.min(text.len() - at)).sum();
    u32::try_from(looked_at).expect("a short text")
}

/// What a byte looked at takes, for the smaller text to take longer than [`LONG`].
const SLOW: Duration = Duration::from_nanos(1_800);

const FAST: Duration = Duration::from_nanos(1);

/// What the growth test says about `work` on a row, which it finds slow.
fn report_of_row(name: &'static str, work: fn(&str)) -> String {
    ending(name, &rows("a"), work).expect_err("slow work passed")
}

#[test]
fn with_a_bound_it_is_linear_where_the_smaller_text_takes_long() {
    fn thousand_bytes_slowly(text: &str) {
        use_up(SLOW * looked_at(text, 1_000));
    }
    assert_linear("looks 1,000 bytes ahead", &rows("a"), thousand_bytes_slowly);
}

/// The larger text would take ten seconds each time.
#[test]
fn with_no_bound_it_is_reported_where_the_smaller_text_takes_long_without_the_larger() {
    static LONGEST: AtomicUsize = AtomicUsize::new(0);
    fn to_the_end_slowly(text: &str) {
        LONGEST.fetch_max(text.len(), Ordering::Relaxed);
        use_up(SLOW * looked_at(text, usize::MAX));
    }
    let report = report_of_row("looks to the end", to_the_end_slowly);
    // The smaller text, beside an eighth of it.
    assert!(report.contains("\n- row a, 1000 times\n"), "{report}");
    let twice = rows("a")[0].text(2_000);
    assert_eq!(LONGEST.load(Ordering::Relaxed), twice.len());
}

/// It takes 1.9 times as long as linear work on 16 KB beside 2 KB, and 1.1 times on 64 KB beside 8 KB.
#[test]
fn with_a_bound_as_long_as_the_smaller_text_it_is_linear_on_longer_ones() {
    static LONGEST: AtomicUsize = AtomicUsize::new(0);
    fn two_thousand_bytes(text: &str) {
        LONGEST.fetch_max(text.len(), Ordering::Relaxed);
        use_up(FAST * looked_at(text, 2_000));
    }
    assert_linear("looks 2,000 bytes ahead", &rows("a"), two_thousand_bytes);
    let longest = rows("a")[0].text(32_000);
    assert_eq!(LONGEST.load(Ordering::Relaxed), longest.len());
}

/// On the first texts it takes 1.6 times as long as linear work, which other programs might make of
/// linear work too.
#[test]
fn with_no_bound_it_is_reported_where_other_work_hides_most_of_it() {
    fn beside_other_work(text: &str) {
        let of_a_byte = Duration::from_nanos(500);
        let length = u32::try_from(text.len()).expect("a short text");
        use_up(FAST * looked_at(text, usize::MAX) + of_a_byte * length);
    }
    let report = report_of_row("looks to the end", beside_other_work);
    assert!(report.contains("\n- row a, 32000 times\n"), "{report}");
    assert!(report.contains(" when timed again ("), "{report}");
}
