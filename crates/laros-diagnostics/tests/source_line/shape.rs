//! All that's printed for one error, letter by letter: where the line's number, the `|`, the marks
//! and the fix stand, and which line is shown (`docs/errors.md`, What an error looks like).

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Code, LineMap, SettledSeverity, render_terminal};

use crate::{Mistake, assert_rows, printed};

/// The document's own example.
#[test]
fn a_mistake_on_one_line_prints_as_the_document_shows_it() {
    let above = "<!-- above -->\n".repeat(11);
    assert_eq!(
        printed(&format!(
            "{above}  }} «elif» (total > 100) {{\n<!-- below -->\n"
        )),
        concat!(
            "error[S159]: Laros has no `elif` (routes/cart/page.lr:12).\n",
            "          12 |   } elif (total > 100) {\n",
            "             |     ^^^^\n",
            "             Write `else if`.\n",
            "1 error\n",
            "Read more: laros explain S159\n",
        )
    );
}

/// The `|` stands under the message's first word, which is further right behind `warning`, and
/// the number ends one space before it, however long it is.
#[test]
fn the_marks_and_the_fix_stand_under_the_messages_first_word() {
    let warning = |marked: &str| {
        let mut diagnostic = Mistake::read(marked).unwrap().placed();
        diagnostic.severity = SettledSeverity::Warning;
        diagnostic.code = Code::H002;
        render_terminal(&[diagnostic])
    };
    assert_eq!(
        warning("<main>\n  «<img>»\n</main>\n"),
        concat!(
            "warning[H002]: Laros has no `elif` (routes/cart/page.lr:2).\n",
            "             2 |   <img>\n",
            "               |   ^^^^^\n",
            "               Write `else if`.\n",
            "1 warning\n",
            "Read more: laros explain H002\n",
        )
    );
    assert_eq!(
        printed(&format!("{}a «b» c\n", "\n".repeat(123_455))),
        concat!(
            "error[S159]: Laros has no `elif` (routes/cart/page.lr:123456).\n",
            "      123456 | a b c\n",
            "             |   ^\n",
            "             Write `else if`.\n",
            "1 error\n",
            "Read more: laros explain S159\n",
        )
    );
}

/// "A mistake over several lines shows its first line, marked up to that line's end."
#[test]
fn a_mistake_over_several_lines_shows_its_first_line_marked_to_its_end() {
    assert_eq!(
        printed("<main>\n  «<img\n    src=\"/shoe.jpg\"\n  »>\n</main>\n"),
        concat!(
            "error[S159]: Laros has no `elif` (routes/cart/page.lr:2).\n",
            "           2 |   <img\n",
            "             |   ^^^^\n",
            "             Write `else if`.\n",
            "1 error\n",
            "Read more: laros explain S159\n",
        )
    );
    assert_rows(&[
        // From the middle of a line, to one that's shorter or longer.
        (
            "  <p «class=\"a\n b»\" id=\"c\">\n",
            "  <p class=\"a",
            "     ^^^^^^^^",
        ),
        ("a «b\n  cccccccc»\n", "a b", "  ^"),
        // Whole lines, with the last one's line break and without.
        ("«one\ntwo\n»three\n", "one", "^^^"),
        ("«one\ntwo\nthree»", "one", "^^^"),
        // Blank lines below it.
        ("a «b\n\n\n»c\n", "a b", "  ^"),
    ]);
}

/// "Something missing is marked right behind the last token before it, on that token's line, with
/// one `^`."
#[test]
fn a_place_with_nothing_in_it_gets_one_mark() {
    assert_rows(&[
        // Behind the last token of a line, with more lines below, and with none.
        ("number a = 1 +«»\n}\n", "number a = 1 +", "              ^"),
        ("number a = 1 +«»\n", "number a = 1 +", "              ^"),
        ("number a = 1 +«»", "number a = 1 +", "              ^"),
        // Between two tokens, and before the first.
        ("f(a«» b)\n", "f(a b)", "   ^"),
        ("«»f(a b)\n", "f(a b)", "^"),
        ("a\n«»f(a b)\n", "f(a b)", "^"),
    ]);
}

/// A range may be the line break itself: nothing on the line is wrong, so the mark stands behind
/// it.
#[test]
fn a_mistake_from_a_lines_end_is_marked_right_behind_it() {
    assert_rows(&[
        ("number a = 1 +«\n»}\n", "number a = 1 +", "              ^"),
        ("number a = 1 +«\n}»\n", "number a = 1 +", "              ^"),
        ("number a = 1 +«\n»", "number a = 1 +", "              ^"),
    ]);
}

/// A line that holds nothing still prints, with one mark, and with no space behind its `|`.
#[test]
fn an_empty_file_and_an_empty_line_print_with_one_mark() {
    let first_line = concat!(
        "error[S159]: Laros has no `elif` (routes/cart/page.lr:1).\n",
        "           1 |\n",
        "             | ^\n",
        "             Write `else if`.\n",
        "1 error\n",
        "Read more: laros explain S159\n",
    );
    for marked in ["«»", "«»\n", "«\n»", "«\n»a\n", "«»\r\n", "\u{feff}«»"] {
        assert_eq!(printed(marked), first_line, "{marked:?}");
    }
    let second_line = concat!(
        "error[S159]: Laros has no `elif` (routes/cart/page.lr:2).\n",
        "           2 |\n",
        "             | ^\n",
        "             Write `else if`.\n",
        "1 error\n",
        "Read more: laros explain S159\n",
    );
    for marked in ["a\n«»", "a\n«»\nb\n", "a\n«\n»b\n", "a\r\n«»\r\nb\r\n"] {
        assert_eq!(printed(marked), second_line, "{marked:?}");
    }
}

/// Spaces and tabs at a line's end can't be seen, so they aren't printed, and a mark that would
/// stand below or behind them stands right behind the line's last character.
#[test]
fn white_space_at_a_lines_end_is_not_printed() {
    assert_rows(&[
        ("a «b»  \nc\n", "a b", "  ^"),
        ("a «b»\t\nc\n", "a b", "  ^"),
        ("a «b  \n  c»\n", "a b", "  ^"),
        ("a b  «»\nc\n", "a b", "   ^"),
        ("a b«  \n»c\n", "a b", "   ^"),
        ("a\n  «»  \nb\n", "", "^"),
    ]);
}

/// The range of an error is inside its file. One that goes past the end is shown as if it ended
/// there.
#[test]
fn a_range_past_the_files_end_is_shown_as_one_up_to_the_end() {
    for (start, marked) in [(100, "a\nb = 1«»"), (6, "a\nb = «1»")] {
        let Mistake { text, range } = Mistake::read(marked).unwrap();
        let map = LineMap::new(text);
        let past_the_end = TextRange::new(TextSize::new(start), TextSize::new(200));
        assert_eq!(map.source_line(past_the_end), map.source_line(range));
    }
}
