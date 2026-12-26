//! The second timing. A text that looks slow, but by no more than twice what makes it look so, is timed once
//! more after all the others, at eight times its length, since other programs or the processor's caches may be
//! why. Only what's slow then too, by a higher limit, fails the test.
//!
//! How long the work here takes is made up: so many times as long as linear work, for each row of names in
//! each of its timings.

use std::thread::ThreadId;

use super::*;

/// What the work takes on the smaller text of a row, and on each eighth of the larger one if it's
/// linear.
const SMALL: Duration = Duration::from_micros(100);

/// A row of names for each of `letters`, which is what it starts with.
pub(super) fn rows(letters: &'static str) -> Vec<Text> {
    let row = |(at, letter): (usize, char)| {
        let start = Part::Once(&letters[at..=at]);
        let name = Part::Repeated(String::from(" x"));
        Text::new(format!("row {letter}"), &[0], [start, name])
    };
    letters.char_indices().map(row).collect()
}

/// Whether this is the smaller text of a row in its first or its second timing. It's a little longer than 2,000
/// bytes in the first, and eight times that in the second. The larger ones have over 16,000 and 128,000.
fn is_smaller(text: &str, is_second: bool) -> bool {
    let of_smaller = if is_second { LONGER_AGAIN } else { 1 };
    text.len() / 2_000 == of_smaller
}

/// The timings that the work of one test has run in. Each has a thread of its own.
struct Timings(Mutex<Vec<(char, ThreadId)>>);

impl Timings {
    const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    /// Takes `ratio` times as long as linear work on the larger text of a row, given the row's letter
    /// and whether this is its second timing.
    fn work(&self, text: &str, ratio: fn(char, bool) -> f64) {
        let row = text.chars().next().expect("a row's letter");
        let this = (row, thread::current().id());
        let is_second = {
            let mut begun = self.0.lock().expect("timings lock");
            if !begun.contains(&this) {
                begun.push(this);
            }
            let mut of_row = begun.iter().filter(|(other, _)| *other == row);
            of_row.next() != Some(&this)
        };
        let eighths = u32::try_from(text.len() / 2_000).expect("a short text");
        let ratio = if is_smaller(text, is_second) {
            1.0
        } else {
            ratio(row, is_second)
        };
        pretend_to_use((SMALL * eighths).mul_f64(ratio));
    }

    /// The letters of the rows in the order they were timed. The first `sorted` are put in order,
    /// since several threads share the first timings out.
    fn of_rows(&self, sorted: usize) -> String {
        let begun = self.0.lock().expect("timings lock");
        let mut rows: Vec<char> = begun.iter().map(|(row, _)| *row).collect();
        rows[..sorted].sort_unstable();
        rows.into_iter().collect()
    }
}

/// What the growth test of `rows` fails with, if it does.
pub(super) fn ending(name: &'static str, rows: &[Text], work: fn(&str)) -> Result<(), String> {
    panic::catch_unwind(|| assert_linear(name, rows, work)).map_err(|payload| {
        let report = payload.downcast_ref::<String>().expect("a message");
        report.clone()
    })
}

/// The first lines of the report of the work `name` that's slow on `count` texts.
fn slow_on(name: &str, count: usize) -> String {
    format!(
        "{name} doesn't take time linear in its input on {count} texts. The whole text took, beside 8 \
         times what an eighth of it does:"
    )
}

/// The lines between the two lists of a report, with `count` texts in the second.
fn weren_t_timed_again(count: usize) -> String {
    format!(
        "\n{count} more texts looked slow, but by so little that other programs may be why. They \
         weren't timed again, since the test fails without them:"
    )
}

/// Work looks slow past 1.5 times as long, and is slow past 2.5 times when it's timed again.
#[test]
fn work_just_under_each_limit_passes_and_work_just_over_both_is_reported() {
    static UNDER_THE_FIRST: Timings = Timings::new();
    static UNDER_THE_SECOND: Timings = Timings::new();
    static OVER_BOTH: Timings = Timings::new();
    let under = ending("under the first", &rows("a"), |text| {
        UNDER_THE_FIRST.work(text, |_, is_second| if is_second { 9.0 } else { 1.49 });
    });
    assert_eq!((under, &*UNDER_THE_FIRST.of_rows(1)), (Ok(()), "a"));
    let under = ending("under the second", &rows("a"), |text| {
        UNDER_THE_SECOND.work(text, |_, is_second| if is_second { 2.49 } else { 1.51 });
    });
    assert_eq!((under, &*UNDER_THE_SECOND.of_rows(1)), (Ok(()), "aa"));
    let over = ending("over both", &rows("a"), |text| {
        OVER_BOTH.work(text, |_, is_second| if is_second { 2.51 } else { 1.51 });
    });
    let expected = [
        &slow_on("over both", 1),
        "\n- row a, 64000 times\n    \"a\" + \" x\" * n",
        "\n    2.5 times as long when timed again (16.06ms, and 800.00µs for the eighth)",
    ];
    assert_eq!(over.expect_err("it's slow"), expected.concat());
}

#[test]
fn work_that_looks_slow_at_first_and_is_linear_when_timed_again_passes() {
    static TIMED: Timings = Timings::new();
    fn slow_at_first(text: &str) {
        TIMED.work(text, |_, is_second| if is_second { 1.0 } else { 2.0 });
    }
    assert_eq!(
        ending("slow at first", &rows("abcdef"), slow_at_first),
        Ok(())
    );
    // Each is timed again after all the others, one after the other.
    assert_eq!(TIMED.of_rows(6), "abcdefabcdef");
}

#[test]
fn the_first_text_that_is_slow_when_timed_again_ends_the_test() {
    static TIMED: Timings = Timings::new();
    fn slower_again(text: &str) {
        TIMED.work(text, |row, is_second| match row {
            _ if is_second => 2.6,
            'b' => 1.9,
            'c' => 2.4,
            'd' => 1.7,
            'e' => 2.7,
            'f' => 2.2,
            _ => 2.0,
        });
    }
    let report = ending("slower again", &rows("abcdef"), slower_again).expect_err("it's slow");
    assert_eq!(TIMED.of_rows(6), "abcdefa");
    let expected = [
        &slow_on("slower again", 1),
        "\n- row a, 64000 times\n    \"a\" + \" x\" * n",
        "\n    2.6 times as long when timed again (16.64ms, and 800.00µs for the eighth)",
        &weren_t_timed_again(5),
        "\n- row e, 8000 times: 2.7 times as long",
        "\n- row c, 8000 times: 2.4 times as long",
        "\n- row f, 8000 times: 2.2 times as long",
        "\n- row b, 8000 times: 1.9 times as long",
        "\n- row d, 8000 times: 1.7 times as long",
    ];
    assert_eq!(report, expected.concat());
}

/// Other programs can't make linear work take four times as long, and one slow text is enough for the
/// test to fail.
#[test]
fn past_twice_what_looks_slow_nothing_is_timed_again() {
    static TIMED: Timings = Timings::new();
    fn one_far_slower(text: &str) {
        TIMED.work(text, |row, _| match row {
            'a' => 2.4,
            'b' => 1.7,
            'c' => 4.0,
            'd' => 2.7,
            'e' => 1.9,
            _ => 2.2,
        });
    }
    let report = ending("one far slower", &rows("abcdef"), one_far_slower).expect_err("it's slow");
    assert_eq!(TIMED.of_rows(6), "abcdef");
    let expected = [
        &slow_on("one far slower", 1),
        "\n- row c, 8000 times\n    \"c\" + \" x\" * n",
        "\n    4.0 times as long (3.20ms, and 100.00µs for the eighth)",
        &weren_t_timed_again(5),
        "\n- row d, 8000 times: 2.7 times as long",
        "\n- row a, 8000 times: 2.4 times as long",
        "\n- row f, 8000 times: 2.2 times as long",
        "\n- row e, 8000 times: 1.9 times as long",
        "\n- row b, 8000 times: 1.7 times as long",
    ];
    assert_eq!(report, expected.concat());
}

#[test]
fn a_panic_when_timed_again_is_reported_as_a_panic() {
    static TIMED: Timings = Timings::new();
    fn panics_later(text: &str) {
        TIMED.work(text, |_, is_second| {
            assert!(!is_second, "boom");
            2.0
        });
    }
    let report = ending("panics later", &rows("ab"), panics_later).expect_err("it panics");
    assert_eq!(TIMED.of_rows(2), "aba");
    let file = file!().replace('\\', "/");
    let (before, after) = report.split_once(&file).expect("the panic's place");
    let after = after.trim_start_matches(|c: char| c == ':' || c.is_ascii_digit());
    let expected = [
        "panics later broke on 1 texts, or on an eighth of each:",
        "\n- row a, 64000 times\n    \"a\" + \" x\" * n",
        "\n    property `no panic` broken: panicked at ",
        &file,
        " boom",
    ];
    assert_eq!([before, &file, after].concat(), expected.concat());
}

#[test]
fn the_texts_that_took_longest_are_reported_first() {
    static TIMED: Timings = Timings::new();
    fn far_slower(text: &str) {
        TIMED.work(text, |row, _| match row {
            'a' => 5.0,
            'b' => 4.0,
            _ => 6.0,
        });
    }
    let report = ending("far slower", &rows("abc"), far_slower).expect_err("it's slow");
    assert_eq!(TIMED.of_rows(3), "abc");
    let of_row = |row: char, took: &str| {
        format!("\n- row {row}, 8000 times\n    \"{row}\" + \" x\" * n\n    {took} for the eighth)")
    };
    let expected = [
        slow_on("far slower", 3),
        of_row('c', "6.0 times as long (4.80ms, and 100.00µs"),
        of_row('a', "5.0 times as long (4.00ms, and 100.00µs"),
        of_row('b', "4.0 times as long (3.20ms, and 100.00µs"),
    ];
    assert_eq!(report, expected.concat());
}

/// The timings of `rows`, whose larger text took this many tenths of the time of linear work.
fn timings_of(rows: &[Text], tenths: u32) -> Vec<Timing> {
    let timing = |shape: &Text| Timing {
        shape: shape.clone(),
        count: 1_000,
        small: SMALL,
        large: SMALL * 8 * tenths / 10,
        is_second: false,
    };
    rows.iter().map(timing).collect()
}

#[test]
fn each_list_of_a_report_shows_eight_texts_and_says_how_many_more_there_are() {
    let of_slow = |row: char| {
        format!(
            "\n- row {row}, 8000 times\n    \"{row}\" + \" x\" * n\n    4.0 times as long (3.20ms, and \
             100.00µs for the eighth)"
        )
    };
    let of_doubted = |row: char| format!("\n- row {row}, 8000 times: 2.0 times as long");
    for (slow, more_slow, doubted, more_doubted) in [
        ("abcdefgh", "", "ijklmnopq", "\nand 1 more"),
        ("abcdefghij", "\nand 2 more", "klmnopqr", ""),
    ] {
        let report = report(
            "slow",
            &timings_of(&rows(slow), 40),
            &timings_of(&rows(doubted), 20),
        );
        let slow_lines: String = slow.chars().take(8).map(of_slow).collect();
        let doubted_lines: String = doubted.chars().take(8).map(of_doubted).collect();
        let expected = [
            &slow_on("slow", slow.len()),
            &*slow_lines,
            more_slow,
            &weren_t_timed_again(doubted.len()),
            &doubted_lines,
            more_doubted,
        ];
        assert_eq!(report, expected.concat());
    }
}
