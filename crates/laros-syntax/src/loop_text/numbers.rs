//! The numbers that a loop of another language counts through, as Laros's `List.range` gives them.

use super::is_path;

/// What stands for a part that Laros may write some other way.
pub(super) const UNKNOWN: &str = "…";

/// `List.range(0, 3)` for a `list` that counts: `0..3`, `0..=3`, `0..<3` or `range(3)`. Each end is
/// `…` where Laros writes it some other way. `None` for a `list` of anything else.
pub(crate) fn numbers_in_laros(list: &str) -> Option<String> {
    let list = list.trim();
    // `(0..3).rev()` counts too, and Laros's `List.range` only goes up.
    let is_whole = |inside: &str| !inside.contains(['(', ')']);
    let inside = list
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
        .filter(|inside| is_whole(inside));
    let list = inside.unwrap_or(list);
    let unknown = || "List.range(…, …)".to_owned();
    if let Some((from, to)) = list.split_once("..") {
        if from.starts_with('(') {
            return Some(unknown());
        }
        // A slice, `xs[0..3]`, holds items, and a `...` alone stands for a list left out.
        if from.contains('[') || from.trim().is_empty() {
            return None;
        }
        let past_dots = to.trim_start_matches(['.', '=', '<']);
        let has_last = to.starts_with(['.', '=']);
        let to = bound(past_dots);
        let to = if has_last { shifted(&to, 1) } else { to };
        return Some(format!("List.range({}, {to})", bound(from)));
    }
    let args = list.strip_prefix("range(")?.strip_suffix(')')?;
    let ends: Vec<_> = args.split(',').map(bound).collect();
    Some(match ends.as_slice() {
        [to] => format!("List.range(0, {to})"),
        [from, to] => format!("List.range({from}, {to})"),
        _ => unknown(),
    })
}

/// One end of the numbers, `written` by the person: a number, a length, or a value by its name, or a
/// sum of these. [`UNKNOWN`] for anything else.
pub(super) fn bound(written: &str) -> String {
    let mut rest = written.trim();
    let mut out = String::new();
    if let Some(positive) = rest.strip_prefix('-') {
        out.push('-');
        rest = positive;
    }
    loop {
        let end = rest.find(['+', '-', '*', '/']).unwrap_or(rest.len());
        let Some(part) = part_of_bound(rest[..end].trim()) else {
            return UNKNOWN.to_owned();
        };
        out.push_str(&part);
        let Some(operator) = rest.get(end..=end) else {
            return out;
        };
        out.push_str(&format!(" {operator} "));
        rest = &rest[end + 1..];
    }
}

/// A number, a value by its name, or a length, which other languages have as `len(todos)`,
/// `todos.len()` or `todos.count`.
fn part_of_bound(written: &str) -> Option<String> {
    if !written.is_empty() && written.bytes().all(|byte| byte.is_ascii_digit()) {
        return Some(written.to_owned());
    }
    let measured = written
        .strip_prefix("len(")
        .and_then(|rest| rest.strip_suffix(')'))
        .or_else(|| {
            let mut ends = [".len()", ".size()", ".count", ".size"].into_iter();
            ends.find_map(|end| written.strip_suffix(end))
        });
    match measured {
        Some(list) => is_path(list).then(|| format!("{list}.length")),
        None => is_path(written).then(|| written.to_owned()),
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
pub(super) fn positions_of(list: &str) -> String {
    let end = bound(list);
    let is_number = end.bytes().all(|byte| byte.is_ascii_digit());
    if is_number || end == UNKNOWN {
        format!("List.range(0, {end})")
    } else if is_path(list) {
        format!("List.range(0, {list}.length)")
    } else {
        "List.range(0, …)".to_owned()
    }
}
