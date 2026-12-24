//! "A long line is cut to 100 characters, with `…` where something is left out. The marked part is
//! shown whole if it fits, and what's left is shared between both sides. Of a longer one, the first
//! 100 characters are shown" (`docs/errors.md`, What an error looks like).

use crate::{assert_rows, printed};

/// `count` characters, each the last digit of its place, so a part shows where it was cut.
fn digits(count: usize) -> String {
    ('0'..='9').cycle().take(count).collect()
}

/// How many characters a line has before its mistake, in it and after it, and how many of each are
/// shown.
type Cut = ([usize; 3], [usize; 3]);

/// Asserts that a line with `written` characters before, in and behind its marks shows `shown` of
/// them: the last ones before the marks, and the first ones in them and behind.
#[track_caller]
fn assert_cut(cuts: &[Cut]) {
    let rows: Vec<(String, String, String)> = cuts
        .iter()
        .map(|&(written, shown)| {
            let [before, wrong, after] = written;
            let (before, wrong, after) = (digits(before), "x".repeat(wrong), digits(after));
            let marked = format!("above\n{before}«{wrong}»{after}\nbelow\n");

            let is_whole = [
                shown[0] == written[0],
                shown[1] == written[1] && shown[2] == written[2],
            ];
            let [front, back] = is_whole.map(|is_whole| if is_whole { "" } else { "…" });
            let before = &before[before.len() - shown[0]..];
            let source = format!(
                "{front}{before}{}{}{back}",
                &wrong[..shown[1]],
                &after[..shown[2]]
            );
            let marks_at = front.chars().count() + shown[0];
            let marks = format!("{}{}", " ".repeat(marks_at), "^".repeat(shown[1].max(1)));
            (marked, source, marks)
        })
        .collect();
    assert_rows(&rows);
}

#[test]
fn a_line_of_100_characters_is_shown_whole() {
    assert_cut(&[
        ([0, 4, 96], [0, 4, 96]),
        ([48, 4, 48], [48, 4, 48]),
        ([96, 4, 0], [96, 4, 0]),
        ([0, 100, 0], [0, 100, 0]),
        ([100, 0, 0], [100, 0, 0]),
        ([0, 0, 100], [0, 0, 100]),
    ]);
}

#[test]
fn a_line_of_101_characters_is_cut_at_the_side_away_from_the_mistake() {
    assert_cut(&[
        ([0, 4, 97], [0, 4, 96]),
        ([97, 4, 0], [96, 4, 0]),
        ([1, 4, 96], [1, 4, 95]),
        ([96, 4, 1], [95, 4, 1]),
        ([101, 0, 0], [100, 0, 0]),
        ([0, 0, 101], [0, 0, 100]),
    ]);
}

#[test]
fn a_mistake_in_the_middle_is_shown_with_as_much_before_it_as_after_it() {
    assert_cut(&[
        ([200, 4, 200], [48, 4, 48]),
        ([200, 40, 200], [30, 40, 30]),
        ([200, 60, 200], [20, 60, 20]),
        ([200, 98, 200], [1, 98, 1]),
        ([200, 0, 200], [50, 0, 50]),
        // Exactly as much as there's room for on one side.
        ([48, 4, 200], [48, 4, 48]),
        ([200, 4, 48], [48, 4, 48]),
    ]);
}

#[test]
fn what_one_side_does_not_need_goes_to_the_other() {
    assert_cut(&[
        ([0, 4, 200], [0, 4, 96]),
        ([30, 4, 200], [30, 4, 66]),
        ([10, 60, 200], [10, 60, 30]),
        ([200, 4, 0], [96, 4, 0]),
        ([200, 4, 30], [66, 4, 30]),
        ([200, 60, 10], [30, 60, 10]),
        ([200, 0, 0], [100, 0, 0]),
        ([200, 0, 10], [90, 0, 10]),
    ]);
}

#[test]
fn a_mistake_longer_than_100_characters_is_shown_from_its_start() {
    assert_cut(&[
        ([200, 100, 200], [0, 100, 0]),
        ([200, 101, 200], [0, 100, 0]),
        ([200, 300, 200], [0, 100, 0]),
        ([0, 300, 0], [0, 100, 0]),
        ([0, 300, 200], [0, 100, 0]),
        ([200, 300, 0], [0, 100, 0]),
        ([10, 101, 0], [0, 100, 0]),
    ]);
}

/// Letter by letter: the number and the `|` stand as before any line, and the marks under the
/// name.
#[test]
fn a_long_line_prints_with_an_ellipsis_at_both_cuts() {
    let many = "10, ".repeat(60);
    assert_eq!(
        printed(&format!("List<number> all = [{many}«rate», {many}10]\n")),
        concat!(
            "error[S159]: Laros has no `elif` (routes/cart/page.lr:1).\n",
            "           1 | …10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, rate, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10…\n",
            "             |                                                  ^^^^\n",
            "             Write `else if`.\n",
            "1 error\n",
            "Read more: laros explain S159\n",
        )
    );
}

/// Only the part on the first line counts for how much is shown before it.
#[test]
fn a_mistake_that_goes_on_below_a_long_line_is_marked_to_the_lines_end() {
    let (before, below) = (digits(200), digits(300));
    assert_rows(&[
        (
            format!("{before}«wrong\n{below}»\n"),
            format!("…{}wrong", &before[105..]),
            format!("{}^^^^^", " ".repeat(96)),
        ),
        (
            format!("{before}«{}\n{below}»\n", "x".repeat(150)),
            format!("…{}…", "x".repeat(100)),
            format!(" {}", "^".repeat(100)),
        ),
    ]);
}

/// The `…` says that this line goes on, never that there are others.
#[test]
fn a_short_line_between_long_ones_is_not_cut() {
    let long = digits(300);
    assert_rows(
        &[
            (format!("{long}\na «b» c\n{long}\n"), "a b c", "  ^"),
            (format!("{long}\r\na «b» c\r\n{long}\r\n"), "a b c", "  ^"),
            (format!("{long}\n«»\n{long}\n"), "", "^"),
        ]
        .map(|(marked, source, marks)| (marked, source.to_owned(), marks.to_owned())),
    );
}

/// The cut counts characters, and the marks count columns.
#[test]
fn a_long_line_of_wide_letters_is_cut_to_100_letters() {
    let wide = |count| "字".repeat(count);
    let accents = |count| "e\u{301}".repeat(count);
    assert_rows(&[
        (
            format!("{}«rate»{}\n", wide(200), wide(200)),
            format!("…{}rate{}…", wide(48), wide(48)),
            format!("{}^^^^", " ".repeat(1 + 2 * 48)),
        ),
        (
            format!("«{}»\n", wide(200)),
            format!("{}…", wide(100)),
            "^".repeat(200),
        ),
        (
            format!("{}«rate»{}\n", accents(200), accents(200)),
            format!("…{}rate{}…", accents(24), accents(24)),
            format!("{}^^^^", " ".repeat(1 + 24)),
        ),
    ]);
}
