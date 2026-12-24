//! What a loop of another language goes over, as Laros writes it.

use std::ops::Range;

use crate::SyntaxKind;
use crate::parser::Parser;

use super::MAX_LIST_CHARS;
use super::advice::pairs_of;
use super::header::{Joined, split_header, without_key};
use super::names::{is_value_name, type_of_items};
use super::numbers::{DOTS, Ends, UNKNOWN, bound, numbers_in_laros, shifted};
use super::pieces::{Kind, Piece, Tokens};

/// `list` as a loop of Laros goes over it. It stays as it's written but for the `&` and the
/// `.iter()` of Rust, the `()` after a map's `keys` and `values`, and a slice, which is a call. `…`
/// for one that's more than a message shows, or that isn't right in Laros: nothing of it is left out
/// unsaid. `None` when there's none.
pub(super) fn list_in_laros(p: &Parser<'_>, list: Tokens<'_, '_>) -> Option<String> {
    const COPIES: [&str; 3] = ["iter", "iter_mut", "into_iter"];
    let list = without_borrow(list);
    if list.is_empty() || list.is(&["..."]) {
        return None;
    }
    let of_copy = COPIES
        .iter()
        .find_map(|call| list.before(&[".", call, "(", ")"]));
    let list = of_copy.unwrap_or(list);
    let of_map = list.before(&["(", ")"]).filter(|list| {
        let parts = ["keys", "values"];
        parts.iter().any(|part| list.before(&[".", part]).is_some())
    });
    let list = of_map.unwrap_or(list);
    let list = without_slice(list)
        .or_else(|| in_python_call(list))
        .unwrap_or_else(|| with_lambda(list));
    let is_shown = list.chars().count() <= MAX_LIST_CHARS && p.kind_of_inserted(&list).is_some();
    Some(if is_shown { list } else { UNKNOWN.to_owned() })
}

/// The list that the loop with the header at `header` goes over, where a call can stand right after
/// it: `todos`, or `todos.filter((todo) => todo.done)`. `None` when the header tells none.
pub(crate) fn list_to_search(p: &Parser<'_>, header: Range<usize>) -> Option<String> {
    /// A longer header, or one over several lines, isn't worth the reading.
    const LONGEST: usize = 256;
    if header.len() > LONGEST {
        return None;
    }
    let pieces = p.pieces_of_loop(header);
    let header = Tokens::of(&pieces);
    let (looped, _) = without_key(header.inside("(", ")").unwrap_or(header));
    let (_, list, joined) = split_header(looped)?;
    let (_, list) = pairs_of(list.before(&[":"]).unwrap_or(list));
    let may_count = joined != Joined::Range && (joined != Joined::Of || list.holds(&DOTS));
    let numbers =
        numbers_in_laros(p, list).filter(|numbers| may_count && !numbers.contains(UNKNOWN));
    // `Object.values(ages)` is another language's.
    let is_own = |list: &String| !list.starts_with(|c: char| c.is_ascii_uppercase());
    numbers.or_else(|| list_alone(p, list).filter(is_own))
}

/// [`list_in_laros`] for a `list` that's right by itself, where it may be one: a value by its name, a
/// call, or the like.
pub(super) fn list_alone(p: &Parser<'_>, list: Tokens<'_, '_>) -> Option<String> {
    let list = list_in_laros(p, list)?;
    let may_be_list = matches!(
        p.kind_of_inserted(&list)?,
        SyntaxKind::PATH_EXPR
            | SyntaxKind::FIELD_EXPR
            | SyntaxKind::CALL_EXPR
            | SyntaxKind::INDEX_EXPR
            | SyntaxKind::PAREN_EXPR
            | SyntaxKind::LIST_EXPR
    );
    may_be_list.then_some(list)
}

/// The value by its name that `list` starts with: `todos` in `todos.filter((t) => t.done)`, whose
/// items are the todos too. Empty when it starts with none.
pub(super) fn named_in(list: Tokens<'_, '_>) -> String {
    let list = without_borrow(list).0;
    let is_part = |(nth, piece): (usize, &Piece<'_>)| match nth % 2 {
        0 => piece.kind == Kind::Word,
        _ => piece.text() == ".",
    };
    let len = list
        .iter()
        .enumerate()
        .take_while(|part| is_part(*part))
        .count();
    let is_called = list.get(len).is_some_and(|after| after.text() == "(");
    let len = if is_called {
        len.saturating_sub(2)
    } else {
        len
    };
    Tokens(&list[..len]).written()
}

/// The type of the items of a `list` that shows it: `["a", "b"]`, `[1, 2]` or `text.split(",")`, and
/// [some of those](gives_its_items). `…` where it shows only that they're others than the ones it
/// starts from: `todos.map(f)`.
pub(super) fn type_shown_by(list: Tokens<'_, '_>) -> Option<&'static str> {
    /// The calls of a list that give other items, here and in other languages.
    const CHANGE: [&str; 6] = [
        "map",
        "flatMap",
        "flat",
        "chunked",
        "groupedBy",
        "indexedBy",
    ];
    let shown = type_of_literal(list).or_else(|| type_of_split(list));
    if let Some((ty, after)) = shown {
        return Some(if gives_its_items(after) { ty } else { UNKNOWN });
    }
    let is_changed = CHANGE
        .iter()
        .any(|call| args_and_after(list, call).is_some());
    is_changed.then_some(UNKNOWN)
}

/// The type of what the list literal that `list` starts with holds, and what follows that.
fn type_of_literal<'p, 'a>(list: Tokens<'p, 'a>) -> Option<(&'static str, Tokens<'p, 'a>)> {
    list.after(&["["])?;
    let (items, after) = list.split_brackets()?;
    let first = items.0.first()?;
    let ty = match first.kind {
        Kind::Text => "string",
        _ if starts_with_digit(first) => "number",
        _ => return None,
    };
    Some((ty, after))
}

/// The type of what `text.split(",")` gives, where `list` starts with that, and what follows it. Money
/// has a `split(3)` too.
fn type_of_split<'p, 'a>(list: Tokens<'p, 'a>) -> Option<(&'static str, Tokens<'p, 'a>)> {
    let (args, after) = args_and_after(list, "split")?;
    let first = args.0.first()?;
    (!starts_with_digit(first)).then_some(("string", after))
}

fn starts_with_digit(piece: &Piece<'_>) -> bool {
    piece.text().starts_with(|c: char| c.is_ascii_digit())
}

/// What the first `.call(…)` in `list` is called with, and what follows it.
fn args_and_after<'p, 'a>(
    list: Tokens<'p, 'a>,
    call: &str,
) -> Option<(Tokens<'p, 'a>, Tokens<'p, 'a>)> {
    let (before, args) = list.around(list.find(&[call])?);
    before.before(&["."])?;
    let opens = args.after(&["("]).is_some();
    args.split_brackets().filter(|_| opens)
}

/// Whether `after`, which follows a list, gives items of that list: a slice, or calls like `.take(2)`.
fn gives_its_items(mut after: Tokens<'_, '_>) -> bool {
    #[rustfmt::skip]
    const CALLS: [&str; 18] = [
        "appended", "appendedAll", "distinct", "distinctBy", "filter", "inserted", "moved",
        "prepended", "removedAt", "removedWhere", "reversed", "skip", "skipLast", "sorted",
        "sortedBy", "sortedWith", "take", "takeLast",
    ];
    while !after.is_empty() {
        let call = CALLS.iter().find_map(|call| after.after(&[".", call]));
        let Some((inside, rest)) = call.unwrap_or(after).split_brackets() else {
            return false;
        };
        let is_slice = inside.find(&DOTS).is_some() || inside.find(&[":"]).is_some();
        if call.is_none() && !is_slice {
            return false;
        }
        after = rest;
    }
    true
}

/// `list` without what Rust writes before one that a loop only borrows.
fn without_borrow<'p, 'a>(list: Tokens<'p, 'a>) -> Tokens<'p, 'a> {
    let Some(borrowed) = list.after(&["&"]) else {
        return list;
    };
    borrowed.after(&["mut"]).unwrap_or(borrowed)
}

/// `todos.reversed()` for Python's `reversed(todos)`, and the same of its `sorted`.
fn in_python_call(list: Tokens<'_, '_>) -> Option<String> {
    ["reversed", "sorted"].iter().find_map(|call| {
        let of = list.args_of(call).filter(|of| of.is_path())?;
        Some(format!("{}.{call}()", of.written()))
    })
}

/// `list` as it's written, but for the lambda in it, whose parameter gets its type:
/// `todos.filter((Todo t) => t.done)` for `todos.filter(t => t.done)`, or for Rust's
/// `todos.filter(|t| t.done)`. Of several, only the first is sure to take the list's items.
fn with_lambda(list: Tokens<'_, '_>) -> String {
    with_lambda_from(list, 0)
}

/// [`with_lambda`] of what stands in `list` from the token at `start` on.
fn with_lambda_from(list: Tokens<'_, '_>, start: usize) -> String {
    let all = list.0;
    let lambda = (start.max(1)..all.len()).find_map(|at| {
        let (name, len) = param_of_lambda(Tokens(&all[at..]))?;
        matches!(all[at - 1].text(), "(" | ",").then_some((at, name, len))
    });
    let Some((at, name, len)) = lambda else {
        return Tokens(&all[start..]).written();
    };
    // It takes the items of what stands before its `.call(`.
    let called_on = at.checked_sub(3).map(|end| Tokens(&all[..end]));
    let shown = called_on.and_then(type_shown_by);
    let ty = shown.map_or_else(|| type_of_items(&named_in(list)), str::to_owned);
    let (before, after) = (Tokens(&all[start..at]), &all[at + len..]);
    let blanks = after.first().map_or("", Piece::blanks);
    let (before, after) = (before.written(), Tokens(after).written());
    format!("{before}({ty} {name}) =>{blanks}{after}")
}

/// The name of the one parameter, with no type, of the lambda that `code` starts with, and how many
/// tokens stand before what it gives.
fn param_of_lambda<'p>(code: Tokens<'p, '_>) -> Option<(&'p str, usize)> {
    const FORMS: [(&[&str], &[&str]); 4] = [
        (&["("], &[")", "=>"]),
        (&[], &["=>"]),
        (&["|"], &["|"]),
        (&["|", "&"], &["|"]),
    ];
    FORMS.iter().find_map(|(open, close)| {
        let (name, rest) = code.after(open)?.0.split_first()?;
        Tokens(rest).after(close)?;
        is_value_name(name.text()).then_some((name.text(), open.len() + 1 + close.len()))
    })
}

/// `list` with the slice in it, `todos[1..3]` or Python's `todos[1:3]`, as the calls that give the
/// same items: `todos.skip(1).take(2)`. `None` for one with no slice, or with ends that can't be read.
fn without_slice(list: Tokens<'_, '_>) -> Option<String> {
    let (of, from_open) = list.0.split_at(list.find(&["["])?);
    let close = Tokens(from_open).find(&["]"])?;
    let (inside, after) = (&from_open[1..close], &from_open[close + 1..]);
    let next = after.first();
    let is_whole = !of.is_empty() && next.is_none_or(|next| matches!(next.text(), "." | "["));
    if !is_whole {
        return None;
    }
    let calls = slice_calls(Tokens(inside))?;
    let after = with_lambda_from(list, of.len() + close + 1);
    Some(format!("{}{calls}{after}", with_lambda(Tokens(of))))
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
    fn of(written: Tokens<'_, '_>) -> Option<Self> {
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
fn slice_calls(inside: Tokens<'_, '_>) -> Option<String> {
    if inside.is(&["::", "-", "1"]) {
        return Some(".reversed()".to_owned());
    }
    let (from, to) = if let Some(ends) = Ends::around_dots(inside) {
        let to = match End::of(ends.to)? {
            End::At(to) => End::At(shifted(&to, i64::from(ends.has_last))),
            to @ (End::Own | End::FromLast(_)) => to,
        };
        (End::of(ends.from.unwrap_or(Tokens::NONE))?, to)
    } else {
        let (from, to) = inside.split_once(":")?;
        (End::of(from)?, End::of(to)?)
    };
    let skipped = match &from {
        End::Own => String::new(),
        End::At(from) if from == "0" => String::new(),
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
