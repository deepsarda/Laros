//! "When a backtick closes it within 500 lines", the whole string is one error. One further below
//! closes nothing: a backtick that somebody forgot to close never takes a whole file with it.

use laros_syntax::SyntaxKind;

use super::backticks_that_close_nothing::never_closed;
use super::wrong_in;
use crate::around::assert_none;
use crate::{Entry, check};

const PLACES: [(Entry, &str); 2] = [
    (Entry::File, "string a = §\nstring b = \"x\"\n"),
    (
        Entry::File,
        "record R { string s }\n\nstring a = §\nstring b = \"x\"\n",
    ),
];

/// A string whose last backtick stands `lines` lines below its first one.
fn closed_below(lines: usize, line_end: &str, line: &str) -> String {
    format!("`x{}`", format!("{line_end}{line}").repeat(lines))
}

#[test]
fn a_backtick_up_to_500_lines_below_closes_the_string() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for place in PLACES {
        for lines in [1, 499, 500] {
            for (line_end, line) in [("\n", ""), ("\r\n", ""), ("\n", "  some text")] {
                all += 1;
                wrong.extend(wrong_in(place, &closed_below(lines, line_end, line), &[]));
            }
        }
    }
    assert_none(&wrong, all);
}

/// Then each of the two ends at its line, and the declaration below them is read.
#[test]
fn a_backtick_501_lines_below_closes_nothing() {
    for (_, text) in PLACES {
        for line_end in ["\n", "\r\n"] {
            let string = closed_below(501, line_end, "");
            let input = text.replace('§', &string);
            let start = text.find('§').expect("a place for the string");
            let checked = check(Entry::File, &input);
            let expected = [
                never_closed(start, "`x"),
                never_closed(start + string.len() - 1, "`"),
            ];
            assert_eq!(checked.diags, expected);
            assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2);
        }
    }
}
