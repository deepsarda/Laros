//! Work that looks ahead from many places of a text. With a bound, it costs more for each byte while the text left
//! is shorter than that, and then the same: it's linear. With none, it's quadratic.
//!
//! How long it takes is made up here too.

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
        pretend_to_use(SLOW * looked_at(text, 1_000));
    }
    assert_linear("looks 1,000 bytes ahead", &rows("a"), thousand_bytes_slowly);
}

/// The larger text would take ten seconds each time.
#[test]
fn with_no_bound_it_is_reported_where_the_smaller_text_takes_long_without_the_larger() {
    static LONGEST: AtomicUsize = AtomicUsize::new(0);
    fn to_the_end_slowly(text: &str) {
        LONGEST.fetch_max(text.len(), Ordering::Relaxed);
        pretend_to_use(SLOW * looked_at(text, usize::MAX));
    }
    let report = report_of_row("looks to the end", to_the_end_slowly);
    // The smaller text, beside an eighth of it.
    assert!(report.contains("\n- row a, 1000 times\n"), "{report}");
    let twice = rows("a")[0].text(2_000);
    assert_eq!(LONGEST.load(Ordering::Relaxed), twice.len());
}

/// It takes 1.9 times as long as linear work on 16 KB beside 2 KB, and at most 1.1 times on longer ones. That's
/// 128 KB, or 64 KB where the 16 KB took long.
#[test]
fn with_a_bound_as_long_as_the_smaller_text_it_is_linear_on_longer_ones() {
    static LONGEST: AtomicUsize = AtomicUsize::new(0);
    fn two_thousand_bytes(text: &str, of_a_byte: Duration) {
        LONGEST.fetch_max(text.len(), Ordering::Relaxed);
        pretend_to_use(of_a_byte * looked_at(text, 2_000));
    }
    let fast: fn(&str) = |text| two_thousand_bytes(text, FAST);
    let slowly: fn(&str) = |text| two_thousand_bytes(text, FAST * 100);
    for (work, longest) in [(fast, 64_000), (slowly, 32_000)] {
        assert_linear("looks 2,000 bytes ahead", &rows("a"), work);
        let longest = rows("a")[0].text(longest).len();
        assert_eq!(LONGEST.swap(0, Ordering::Relaxed), longest);
    }
}

/// On the first texts it takes 1.5 times as long as linear work, which other programs and the caches might make
/// of linear work too. On texts eight times as long, it's far more, in a row and past the nesting limit.
#[test]
fn with_no_bound_it_is_reported_where_other_work_hides_most_of_it() {
    fn beside_other_work(text: &str) {
        let of_a_byte = Duration::from_nanos(640);
        pretend_to_use(FAST * looked_at(text, usize::MAX) + of_a_byte * length(text));
    }
    let row = rows("a").remove(0);
    for (text, longer, ratio) in [
        (row, "row a, 64000", 3.7),
        (Text::from(&NEST), "parentheses, 66560", 3.8),
    ] {
        let report =
            ending("looks to the end", &[text], beside_other_work).expect_err("slow work passed");
        for part in [
            &*format!("\n- {longer} times\n"),
            &format!("\n    {ratio} times as long when timed again ("),
        ] {
            assert!(report.contains(part), "{part:?} isn't in {report}");
        }
    }
}
