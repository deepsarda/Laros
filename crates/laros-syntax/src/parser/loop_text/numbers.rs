//! The numbers and lengths that a condition of another language compares, as Laros writes them.

use super::pieces::{Kind, Tokens};

/// What stands for a part that Laros may write some other way.
pub(super) const UNKNOWN: &str = "…";

/// One side of a comparison, `written` by the person: a number, a length, a value by its name or a call,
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
