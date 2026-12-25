//! What an error says to write instead of a loop of another language, where a line of Laros alone may
//! not do: one over the positions of a list, or the entries of a map, reads the item in its block.

use std::ops::Range;

use laros_diagnostics::{Arg, NoteId};

use crate::parser::Parser;

use super::LoopStart;
use super::angular::loop_over_positions;
use super::counter::count_through;
use super::header::{Joined, split_header, without_key};
use super::pieces::Tokens;

/// The advice for a loop with the header at `header`, as far as that tells its item and its list. `None`
/// where it doesn't.
pub(crate) fn advice_for(
    p: &mut Parser<'_>,
    start: LoopStart,
    header: Range<usize>,
) -> Option<Arg> {
    if let Some(advice) = loop_over_positions(p, start, header.clone()) {
        return Some(advice);
    }
    let pieces = p.pieces_of_loop(header);
    let header = Tokens::of(&pieces);
    if let Some(count) = count_through(p, header) {
        return Some(count.instead(start));
    }
    if let Some(line) = start.line_instead(p, header) {
        return Some(start.write(line));
    }
    let (item, list, joined) = split_header(without_key(header).0)?;
    let tells_pairs = match joined {
        Joined::Of | Joined::In => true,
        Joined::As => !item.holds(&["[", "{"]),
        Joined::Colon | Joined::Range => false,
    };
    let pair = if item.holds(&["["]) {
        PairOf::Map
    } else if item.holds(&["=>"]) {
        PairOf::Either // a list's position and item, or a map's key and value
    } else if item.holds(&[","]) {
        PairOf::List
    } else {
        return None;
    };
    tells_pairs.then(|| loop_over_pairs(start, list, pair))
}

/// What the two names of a loop, `i, todo`, are each time around.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PairOf {
    /// A position in a list, and the item there.
    List,
    /// A map's key, and its value.
    Map,
    /// Either of these: a list and a map may both have what's written.
    Either,
}

/// The calls of other languages that give the pairs of what they're called with.
const PAIR_CALLS: [(&[&str], PairOf); 2] = [
    (&["enumerate"], PairOf::List),
    (&["Object", ".", "entries"], PairOf::Map),
];

/// Whether `list` is such a call, by a name that Laros doesn't have.
pub(crate) fn is_call_for_pairs(list: Tokens<'_, '_>) -> bool {
    let is_called = |after: Tokens<'_, '_>| after.after(&["("]).is_some();
    PAIR_CALLS
        .iter()
        .any(|(call, _)| list.after(call).is_some_and(is_called))
}

/// What the pairs of `list` are, where that's written, and the list or map they're of: `todos` in
/// `todos.entries()`, `enumerate(todos)` or `todos.iter().enumerate()`.
pub(super) fn pairs_of<'p, 'a>(list: Tokens<'p, 'a>) -> (Option<PairOf>, Tokens<'p, 'a>) {
    const ENDS: [(&[&str], PairOf); 6] = [
        (
            &[".", "iter", "(", ")", ".", "enumerate", "(", ")"],
            PairOf::List,
        ),
        (&[".", "enumerated", "(", ")"], PairOf::List),
        (&[".", "withIndex", "(", ")"], PairOf::List),
        (&[".", "entries", "(", ")"], PairOf::Either),
        (&[".", "items", "(", ")"], PairOf::Map),
        (&[".", "entries"], PairOf::Map),
    ];
    let list = list.after(&["&"]).unwrap_or(list);
    let in_call = PAIR_CALLS.into_iter().find_map(|(call, of)| {
        let inside = list.after(call)?.inside("(", ")")?;
        Some((Some(of), inside))
    });
    let with_end = || {
        let mut ends = ENDS.into_iter();
        ends.find_map(|(end, of)| Some((Some(of), list.before(end)?)))
    };
    in_call.or_else(with_end).unwrap_or((None, list))
}

/// A loop over the pairs of `list`, which are what `unsaid` says where the list doesn't tell.
pub(crate) fn loop_over_pairs(start: LoopStart, list: Tokens<'_, '_>, unsaid: PairOf) -> Arg {
    let (told, of) = pairs_of(list);
    let named = of.is_path().then(|| of.written());
    let by_index = || {
        let list = named.as_deref().unwrap_or("todos");
        by_position(start, list, "i", "i")
    };
    let by_entry = || {
        let entries = format!("{}.entries", named.as_deref().unwrap_or("ages"));
        start.line("MapEntry<string, number> e", &entries, "e.key")
    };
    let (advice, code) = match told.unwrap_or(unsaid) {
        PairOf::List => (NoteId::ReadItemsByIndex, by_index().to_vec()),
        PairOf::Map => (NoteId::ReadEntryInTheBlock, vec![by_entry()]),
        PairOf::Either => {
            let [line, item] = by_index();
            (NoteId::ReadByIndexOrByEntry, vec![line, item, by_entry()])
        }
    };
    let args = code.into_iter().map(|code| Arg::Text(code.into()));
    Arg::Note(advice, args.collect())
}

/// The loop over the positions of `list`, each called `position`, and an item as its block reads it.
pub(super) fn by_position(start: LoopStart, list: &str, position: &str, key: &str) -> [String; 2] {
    let positions = format!("List.range(0, {list}.length)");
    let line = start.line(&format!("number {position}"), &positions, key);
    [line, format!("{list}[{position}]")]
}
