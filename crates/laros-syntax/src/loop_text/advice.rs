//! What an error says to write instead of a loop of another language, where a line of Laros alone may
//! not do: one over the positions of a list, or the entries of a map, reads the item in its block.

use laros_diagnostics::{Arg, NoteId};

use super::counter::{count_instead, counter_of};
use super::{LoopStart, PairOf, is_path, pairs_of, without_marks};

/// The advice for a loop with this `header`, as far as that tells its item and its list. `None` where
/// it doesn't.
pub(crate) fn advice_for(start: LoopStart, header: &str) -> Option<Arg> {
    if let Some(counted) = counter_of(header) {
        return Some(count_instead(start, &counted));
    }
    if let Some(line) = start.line_instead(header) {
        return Some(Arg::Note(
            NoteId::WriteInstead,
            [Arg::Text(line.into())].into(),
        ));
    }
    let header = without_marks(header);
    let item_first = header
        .split_once(" of ")
        .or_else(|| header.split_once(" in "));
    // PHP's `ages as name => age`, and Svelte's `todos as todo, i`.
    let list_first = header
        .split_once(" as ")
        .filter(|(_, item)| !item.contains(['[', '{']))
        .map(|(list, item)| (item, list));
    let (item, list) = item_first.or(list_first)?;
    let pair = if item.contains('[') {
        PairOf::Map
    } else if item.contains("=>") {
        PairOf::Either // a list's position and item, or a map's key and value
    } else if item.contains(',') {
        PairOf::List
    } else {
        return None;
    };
    Some(loop_over_pairs(start, list, pair))
}

/// A loop over the pairs of `list`, which are what `unsaid` says where the list doesn't tell.
pub(crate) fn loop_over_pairs(start: LoopStart, list: &str, unsaid: PairOf) -> Arg {
    let (told, of) = pairs_of(list);
    let named = Some(of).filter(|of| is_path(of));
    let by_index = || {
        let list = named.unwrap_or("todos");
        let line = start.line("number i", &format!("List.range(0, {list}.length)"), "i");
        [line, format!("{list}[i]")]
    };
    let by_entry = || {
        let entries = format!("{}.entries", named.unwrap_or("ages"));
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
