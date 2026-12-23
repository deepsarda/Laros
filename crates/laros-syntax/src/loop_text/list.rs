//! What a loop of another language goes over, as Laros writes it.

use super::numbers::{UNKNOWN, bound, numbers_in_laros, shifted};
use super::{
    Joined, MAX_LIST_CHARS, is_path, is_value_name, pairs_of, split_header, without_marks,
};

/// `list` as a loop of Laros goes over it. It stays as it's written but for the `&` and the
/// `.iter()` of Rust, the `()` after a map's `keys` and `values`, and a slice, which is a call. `…`
/// for one that's more than a message shows, or no value: nothing of it is left out unsaid. `None`
/// when there's none.
pub(crate) fn list_in_laros(list: &str) -> Option<String> {
    let list = without_borrow(list);
    if list.trim_matches('.').is_empty() {
        return None;
    }
    let mut ends = [".iter()", ".iter_mut()", ".into_iter()"].into_iter();
    let list = ends.find_map(|end| list.strip_suffix(end)).unwrap_or(list);
    let of_map = list
        .strip_suffix("()")
        .filter(|list| list.ends_with(".keys") || list.ends_with(".values"));
    let list = of_map.unwrap_or(list);
    let list = without_slice(list).unwrap_or_else(|| list.to_owned());
    let list = in_python_call(&list).unwrap_or(list);
    let list = with_lambda(&list).unwrap_or(list);
    let is_shown = list.chars().count() <= MAX_LIST_CHARS
        && !list.contains(['\n', '\r', '`', '{', '}'])
        && !list.contains("..")
        && !holds_more_than_a_value(&list);
    Some(if is_shown { list } else { UNKNOWN.to_owned() })
}

/// The list that the loop with this `header` goes over, where a call can stand right after it: `todos`,
/// or `todos.filter((todo) => todo.done)`. `None` when the header tells none.
pub(crate) fn list_to_search(header: &str) -> Option<String> {
    /// A longer header, or one over several lines, isn't worth the reading.
    const LONGEST: usize = 256;
    if header.len() > LONGEST {
        return None;
    }
    let header = header.trim();
    let inside = header
        .strip_prefix('(')
        .map(|rest| rest.strip_suffix(')').unwrap_or(rest));
    let header = without_marks(inside.unwrap_or(header));
    let looped = format!("{} ", header.split(';').next()?.trim());
    let (_, list, joined) = split_header(&looped)?;
    let (_, list) = pairs_of(list.trim().trim_end_matches(':'));
    let counts = joined == Joined::In || (joined == Joined::Of && list.contains(".."));
    let numbers = numbers_in_laros(list).filter(|_| counts);
    let list = numbers.or_else(|| list_in_laros(list))?;
    // `Object.values(ages)` is another language's.
    if list.starts_with(|c: char| c.is_ascii_uppercase()) && !list.starts_with("List.") {
        return None;
    }
    let mut depth = 0_usize;
    let is_one_value = list.chars().all(|c| {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ => return depth > 0 || c.is_ascii_alphanumeric() || matches!(c, '_' | '.'),
        }
        true
    });
    (is_one_value && depth == 0).then_some(list)
}

/// The value by its name that `list` starts with: `todos` in `todos.filter((t) => t.done)`, whose
/// items are the todos too. Empty when it starts with none.
pub(super) fn named_in(list: &str) -> &str {
    let list = without_borrow(list);
    let is_part = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.');
    let end = list.find(|c: char| !is_part(c)).unwrap_or(list.len());
    let (path, after) = list.split_at(end);
    if after.starts_with('(') {
        path.rsplit_once('.').map_or("", |(of, _)| of)
    } else {
        path
    }
}

/// `list` without what Rust writes before one that a loop only borrows.
fn without_borrow(list: &str) -> &str {
    let list = list.trim().trim_start_matches('&');
    list.strip_prefix("mut ").unwrap_or(list).trim()
}

/// Whether `text` has more than a value in it: two words side by side, as in Python's `todos if done`
/// and Swift's `todos where done`, or a loop of its own.
fn holds_more_than_a_value(text: &str) -> bool {
    let mut depth = 0_usize;
    let outside = text.chars().filter(|c| {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        depth == 0
    });
    let outside: String = outside.collect();
    let words: Vec<_> = outside.split_whitespace().collect();
    let is_word = |word: &str| word.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
    text.contains(" for ")
        || words
            .windows(2)
            .any(|pair| pair.iter().all(|word| is_word(word)))
}

/// `todos.reversed()` for Python's `reversed(todos)`, and the same of its `sorted`.
fn in_python_call(list: &str) -> Option<String> {
    ["reversed", "sorted"].iter().find_map(|call| {
        let inside = list.strip_prefix(call)?.strip_prefix('(')?;
        let of = inside.strip_suffix(')').filter(|of| is_path(of))?;
        Some(format!("{of}.{call}()"))
    })
}

/// `todos.filter((todo) => todo.done)` for Rust's `todos.filter(|todo| todo.done)`.
fn with_lambda(list: &str) -> Option<String> {
    let (before, rest) = list.split_once("(|")?;
    let (param, body) = rest.split_once('|')?;
    let param = param.trim().trim_start_matches('&');
    is_value_name(param).then(|| format!("{before}(({param}) => {}", body.trim_start()))
}

/// `list` with the slice in it, `todos[1..3]` or Python's `todos[1:3]`, as the calls that give the
/// same items: `todos.skip(1).take(2)`. `None` for one with no slice, or with ends that can't be read.
fn without_slice(list: &str) -> Option<String> {
    let (of, from_open) = list.split_at(list.find('[')?);
    let mut depth = 0_usize;
    let close = from_open.char_indices().find_map(|(at, c)| {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
        (depth == 0).then_some(at)
    })?;
    let after = &from_open[close + 1..];
    let is_whole = !of.is_empty() && (after.is_empty() || after.starts_with(['.', '[']));
    if !is_whole {
        return None;
    }
    let calls = slice_calls(&from_open[1..close])?;
    Some(format!("{of}{calls}{after}"))
}

/// The end of a slice.
#[derive(Debug, Clone, PartialEq, Eq)]
enum End {
    /// Left out: the list's own.
    Own,
    /// Counted from the list's start.
    At(String),
    /// Counted from its end, as Python's `-1`.
    FromLast(i64),
}

impl End {
    fn of(written: &str) -> Option<Self> {
        let written = written.trim();
        if written.is_empty() {
            return Some(Self::Own);
        }
        let end = bound(written);
        if end == UNKNOWN {
            return None;
        }
        Some(match end.parse::<i64>() {
            Ok(number) if number < 0 => Self::FromLast(number.checked_neg()?),
            _ => Self::At(end),
        })
    }
}

/// The calls for the slice whose brackets hold `inside`: `.skip(1).take(2)` for `1..3`. `None` for
/// what's no slice.
fn slice_calls(inside: &str) -> Option<String> {
    let (from, to) = if let Some((from, to)) = inside.split_once("..") {
        let past_dots = to.trim_start_matches(['.', '=', '<']);
        let to = match End::of(past_dots)? {
            End::At(to) if has_last(&inside[from.len()..]) => End::At(shifted(&to, 1)),
            to @ (End::Own | End::At(_) | End::FromLast(_)) => to,
        };
        (End::of(from)?, to)
    } else {
        let (from, to) = inside.split_once(':')?;
        if from.trim().is_empty() && to.trim() == ":-1" {
            return Some(".reversed()".to_owned());
        }
        (End::of(from)?, End::of(to)?)
    };
    let zero = End::At("0".to_owned());
    let skipped = match &from {
        End::Own => String::new(),
        from if *from == zero => String::new(),
        End::At(from) => format!(".skip({from})"),
        End::FromLast(count) => format!(".takeLast({count})"),
    };
    let taken = match (to, from) {
        (End::Own, _) => String::new(),
        (End::FromLast(count), _) => format!(".skipLast({count})"),
        (End::At(_), End::FromLast(_)) => return None,
        (End::At(to), End::Own) => format!(".take({to})"),
        (End::At(to), End::At(from)) => format!(".take({})", less(&to, &from)),
    };
    Some(format!("{skipped}{taken}"))
}

/// Whether the dots that `dots` starts with take in the end after them: `..=` and Swift's `...`.
fn has_last(dots: &str) -> bool {
    dots.starts_with("..=") || dots.starts_with("...")
}

/// How many numbers there are from `from` up to `to`.
fn less(to: &str, from: &str) -> String {
    if let Some(from) = from.parse::<i64>().ok().and_then(i64::checked_neg) {
        shifted(to, from)
    } else if from.contains(' ') {
        format!("{to} - ({from})")
    } else {
        format!("{to} - {from}")
    }
}
