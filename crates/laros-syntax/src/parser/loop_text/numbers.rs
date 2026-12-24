//! The numbers that a loop of another language counts through, as Laros's `List.range` gives them.

use crate::parser::Parser;

use super::MAX_LIST_CHARS;
use super::pieces::{Kind, Tokens};

/// What stands for a part that Laros may write some other way.
pub(super) const UNKNOWN: &str = "…";

/// Numbers whose ends Laros may write some other way.
const ANY_NUMBERS: &str = "List.range(…, …)";

/// What other languages write between the ends of a range. `..=` and Swift's `...` take in the last.
pub(crate) const DOTS: [&str; 4] = ["..", "..=", "..<", "..."];

/// The ends of a range, `0..3` or Python's `range(3)`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ends<'p, 'a> {
    /// `None` for the 0 that a `range(3)` starts at.
    pub(super) from: Option<Tokens<'p, 'a>>,
    pub(super) to: Tokens<'p, 'a>,
    /// Whether the numbers go up through the last one.
    pub(super) has_last: bool,
}

impl<'p, 'a> Ends<'p, 'a> {
    /// The ends of the range that `list` is.
    pub(super) fn of(list: Tokens<'p, 'a>) -> Option<Self> {
        let list = list.inside("(", ")").unwrap_or(list);
        if let Some(ends) = Self::around_dots(list) {
            return Some(ends);
        }
        let ends = list.args_of("range")?.split(",");
        let (from, to) = match ends.as_slice() {
            [to] => (None, *to),
            [from, to] => (Some(*from), *to),
            _ => return None,
        };
        Some(Self {
            from,
            to,
            has_last: false,
        })
    }

    /// The ends that dots stand between in `range`.
    pub(super) fn around_dots(range: Tokens<'p, 'a>) -> Option<Self> {
        let at = range.find(&DOTS)?;
        let (from, to) = range.around(at);
        Some(Self {
            from: Some(from),
            to,
            has_last: matches!(range.0[at].text(), "..=" | "..."),
        })
    }

    /// The first number.
    pub(super) fn first(self) -> String {
        self.from.map_or_else(|| "0".to_owned(), bound)
    }

    /// The end of a `List.range`, which leaves it out.
    pub(super) fn past_last(self) -> String {
        shifted(&bound(self.to), i64::from(self.has_last))
    }
}

/// `List.range(0, 3)` for a `list` that counts: `0..3`, `0..=3`, `0..<3` or `range(3)`. Each end is
/// `…` where Laros writes it some other way. `None` for a `list` of anything else.
pub(crate) fn numbers_in_laros(p: &Parser<'_>, list: Tokens<'_, '_>) -> Option<String> {
    let is_empty = |end: Option<Tokens<'_, '_>>| end.is_some_and(Tokens::is_empty);
    if let Some(ends) = Ends::of(list) {
        // A `...` alone stands for a list left out.
        return (!is_empty(ends.from)).then(|| {
            let numbers = format!("List.range({}, {})", ends.first(), ends.past_last());
            shown(p, numbers)
        });
    }
    // `(0..3).rev()` counts too, and so does a `range` with a step.
    let is_range = list.args_of("range").is_some();
    let is_in_parens = list
        .after(&["("])
        .is_some_and(|inside| inside.find(&DOTS).is_some());
    (is_range || is_in_parens).then(|| ANY_NUMBERS.to_owned())
}

/// Whether the call that gives `numbers` is right in Laros. A message cuts a longer one than it shows,
/// so what's in that isn't read.
pub(super) fn is_right(p: &Parser<'_>, numbers: &str) -> bool {
    numbers.chars().count() > MAX_LIST_CHARS || p.kind_of_inserted(numbers).is_some()
}

/// `numbers` where they're right, or else [`ANY_NUMBERS`].
fn shown(p: &Parser<'_>, numbers: String) -> String {
    if numbers.contains(UNKNOWN) || is_right(p, &numbers) {
        numbers
    } else {
        ANY_NUMBERS.to_owned()
    }
}

/// One end of the numbers, `written` by the person: a number, a length, a value by its name or a call,
/// or a sum of these. [`UNKNOWN`] for anything else.
pub(super) fn bound(written: Tokens<'_, '_>) -> String {
    let (mut sum, mut rest) = match written.after(&["-"]) {
        Some(positive) => ("-".to_owned(), positive),
        None => (String::new(), written),
    };
    loop {
        let operator = rest.find(&["+", "-", "*", "/"]);
        let (part, after) = operator.map_or((rest, Tokens::NONE), |at| rest.around(at));
        let Some(part) = part_of_bound(part) else {
            return UNKNOWN.to_owned();
        };
        sum.push_str(&part);
        let Some(at) = operator else {
            return sum;
        };
        sum.push_str(&format!(" {} ", rest.0[at].text()));
        rest = after;
    }
}

/// A number, a value by its name, a call, or a length, which other languages have as `len(todos)`,
/// `todos.len()` or `todos.count`.
fn part_of_bound(written: Tokens<'_, '_>) -> Option<String> {
    const LENGTHS: [&[&str]; 5] = [
        &[".", "len", "(", ")"],
        &[".", "length", "(", ")"],
        &[".", "size", "(", ")"],
        &[".", "count"],
        &[".", "size"],
    ];
    if let [number] = written.0
        && number.kind == Kind::Word
        && number.text().bytes().all(|byte| byte.is_ascii_digit())
    {
        return Some(number.text().to_owned());
    }
    let measured = written
        .args_of("len")
        .or_else(|| LENGTHS.iter().find_map(|end| written.before(end)));
    match measured {
        Some(list) => list
            .is_path_with_calls()
            .then(|| format!("{}.length", list.written())),
        None => written.is_path_with_calls().then(|| written.written()),
    }
}

/// `end`, one end of the numbers, and `by` more: `todos.length` for `todos.length - 1` and 1.
pub(super) fn shifted(end: &str, by: i64) -> String {
    if end == UNKNOWN || by == 0 {
        return end.to_owned();
    }
    // The number that ends it, and what stands before that.
    let (before, last) = match end.rsplit_once(' ') {
        Some((before, last)) => match before.rsplit_once(' ') {
            Some((before, "+")) => (before, last.parse().ok()),
            Some((before, "-")) => (before, last.parse().ok().and_then(i64::checked_neg)),
            _ => (end, None),
        },
        None => ("", end.parse().ok()),
    };
    let sum = last.and_then(|last: i64| last.checked_add(by));
    match (before, sum) {
        ("", Some(sum)) => sum.to_string(),
        (before, Some(sum)) => plus(before, sum),
        (_, None) => plus(end, by),
    }
}

/// The sum of `value` and `by` as it's written.
fn plus(value: &str, by: i64) -> String {
    match by {
        0 => value.to_owned(),
        1.. => format!("{value} + {by}"),
        _ => format!("{value} - {}", by.unsigned_abs()),
    }
}

/// `List.range(0, todos.length)` for every position in `list`, or `List.range(0, 10)` for the `10`
/// that Go counts to.
pub(super) fn positions_of(p: &Parser<'_>, list: Tokens<'_, '_>) -> String {
    let end = bound(list);
    // A number, a length and a sum are what's counted to. A value by its name holds items.
    let holds_items = list.is_path_with_calls() && end == list.written();
    let length = if holds_items { ".length" } else { "" };
    shown(p, format!("List.range(0, {end}{length})"))
}
