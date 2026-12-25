//! A string whose hole is left open, inside code that the parser reads ahead: a conditional's
//! condition, a list that may be a lambda's, braces that may hold a map. Such a reading goes on
//! through the string's holes, and past the line of one left open. "A string or a hole ends at its
//! line" (Compiler → 10. The front end → The parser → Recovery → 3. Lines), so what it found there
//! tells nothing of the code in the hole, which reads as it does with nothing below it.

use std::ops::Range;
use std::panic::catch_unwind;

use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::{Checked, Diag, Entry, check, check_as_written};

use super::holes_open_above_a_bracket::{CODE, Lines, read_in};
use super::mistakes;

/// What stands before the string on its line.
const BEFORE: &[&str] = &[
    "x = c ? ",
    "x = c ? f(",
    "x = c ? [",
    "x = (a, ",
    "f((a, ",
    "x = { ",
    "x = { a: ",
    "A < ",
    "x = f<",
    "const { a = ",
    "function f({ a = ",
    "f(({ a }: { b: ",
    "if (",
];

/// The line below, which may end what the string stands in, and what the hole's code opens.
const BELOW: &[&str] = &[
    ": d", ") : d", "] : d", ") => d", ")) => d", "}) => d", ": 1 }", "} = d", "> d = 1", ">(1)",
    ">> d = 1",
];

/// Code that asks about what's ahead of it, beside [`CODE`].
const ASKS_AHEAD: &[&str] = &[
    "b ? c",
    "b ? c ? ",
    "{ b",
    "{ \"b\"",
    "List<T",
    "Map<A, List<B",
    "f<T",
    "({ b }: T",
    "(b): { c",
    "let b: { c",
    "const { b } = { c",
];

/// What stands in the string over `range`, without what's missing right behind it: that's of the code
/// around the string.
fn read_in_string(checked: &Checked, range: &Range<usize>) -> Lines {
    let (elements, mut diags) = read_in(checked, range);
    diags.retain(|diag| diag.at.start < range.len());
    (elements, diags)
}

/// Whether one error covers the string over `range` and what's around it, as the one over the whole
/// `const { a = "${b"` above `} = c` does. The error is over all of it, or it's at the first word of what's
/// refused as a whole, which is one error node: "one error at its first word, which says what to write
/// here" (Language specification → Declarations → The order of parts).
fn is_refused_with_what_is_around(checked: &Checked, range: &Range<usize>) -> bool {
    let holds = |at: &Range<usize>| at.start <= range.start && range.end <= at.end && at != range;
    let refused: Vec<Range<usize>> = checked
        .root()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::ERROR)
        .map(|node| node.text_range().into())
        .filter(holds)
        .collect();
    mistakes(checked)
        .iter()
        .any(|diag| holds(&diag.at) || refused.iter().any(|node| node.start == diag.at.start))
}

/// Every node and token of the text but those in the `string`, and every error found, without their
/// places. `hole` is the string's open hole as it's written in the text, and as it's quoted here.
fn around_the_string(
    checked: &Checked,
    string: &Range<usize>,
    hole: (&str, &str),
) -> [Vec<String>; 3] {
    let elements = checked
        .root()
        .descendants_with_tokens()
        .filter(|element| {
            let at = Range::<usize>::from(element.text_range());
            at.start < string.start || string.end < at.end
        })
        .map(|element| match element.as_token() {
            Some(token) => format!("{:?} {:?}", token.kind(), token.text()),
            None => format!("{:?}", element.kind()),
        })
        .collect();
    let quoted = |words: &str| words.replace(hole.0, hole.1);
    let written = |diag: &Diag| {
        let [text, message, fix] = [&diag.text, &diag.message, &diag.fix].map(|w| quoted(w));
        let safe = diag.safe.as_deref().map(quoted);
        format!("{:?} {text:?} {message:?} {fix:?} {safe:?}", diag.code)
    };
    let mut around = mistakes(checked);
    around.retain(|diag| !string.contains(&diag.at.start));
    let [around, shown] =
        [&around, &checked.diags].map(|diags| diags.iter().map(written).collect());
    [elements, around, shown]
}

/// The string on its line reads as it does with nothing below it, but where the line below makes the
/// lines together one text that's refused, a `const { … }` or a parameter's `{ … }`. That's one error over
/// both, "and what the statement holds adds none" (Language specification → Statements → Statements of
/// other languages), so no error is shown for the hole there, and none is found that the string doesn't
/// have alone. All that's around the string, and that one error, then have to be just what they are with
/// the hole closed.
#[test]
fn what_is_read_ahead_past_a_string_tells_nothing_of_the_code_in_its_open_hole() {
    let mut wrong = Vec::new();
    let codes = [CODE, ASKS_AHEAD].concat();
    let mut all = 0;
    for before in BEFORE {
        for code in &codes {
            let line = format!("{before}\"${{{code}\"");
            // What's around the string may take the line below with it, as a comparison does.
            let string = before.len()..line.len();
            let in_string = string.start + "\"".len()..string.end;
            let alone = read_in_string(&check(Entry::Body, &line), &in_string);
            for below in BELOW {
                all += 1;
                let input = format!("{line}\n{below}");
                let Ok(checked) = catch_unwind(|| check(Entry::Body, &input)) else {
                    wrong.push(format!("{input:?}\n  panics"));
                    continue;
                };
                let together = read_in_string(&checked, &in_string);
                if together == alone {
                    continue;
                }
                let reads_as_closed = || {
                    let (open, closed) = (format!("${{{code}"), format!("${{{code}}}"));
                    let meant = format!("{before}\"{closed}\"\n{below}");
                    let meant = check_as_written(Entry::Body, &meant);
                    let longer = string.start..string.end + "}".len();
                    around_the_string(&checked, &string, (&open, &open))
                        == around_the_string(&meant, &longer, (&closed, &open))
                };
                let is_refused = is_refused_with_what_is_around(&checked, &string);
                let is_known = together.1.iter().all(|error| alone.1.contains(error));
                if !is_refused || !is_known || !reads_as_closed() {
                    wrong.push(format!(
                        "{input:?}, one error covers it: {is_refused}\n  {:?}\n  alone: {:?}\n  in all: {:?}",
                        together.1, alone.1, mistakes(&checked)
                    ));
                }
            }
        }
    }
    assert_none(&wrong, all);
}
