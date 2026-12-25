//! Angular's loop, `@for (todo of todos; track todo.id; let i = $index)` (Language specification →
//! Statements → Statements of other languages). Its variables tell where the item stands in the list,
//! so with one of them it's a loop over the positions in Laros, which reads the item in its block.

use std::ops::Range;

use laros_diagnostics::{Arg, NoteId};

use crate::lexer::holds_hole;
use crate::parser::Parser;

use super::LoopStart;
use super::advice::by_position;
use super::header::{Joined, split_header, without_key, without_sign};
use super::item::{type_and_name, without_parens, without_words};
use super::names::is_value_name;
use super::numbers::UNKNOWN;
use super::pieces::{Kind, Piece, Tokens};

/// Its variables, each with a `$` before it.
const VARIABLES: [&str; 6] = ["index", "first", "last", "count", "even", "odd"];

/// Whether the header at `header` is one with such a variable after its list.
pub(crate) fn tells_positions(p: &mut Parser<'_>, header: Range<usize>) -> bool {
    // No header of Laros's own has a `$` but in a string.
    p.text()[header.clone()].contains('$')
        && WithPositions::of(Tokens::of(&p.pieces_in(header))).is_some()
}

/// Whether the header at `header` has a `track` in the place of `key`.
pub(crate) fn has_track(p: &mut Parser<'_>, header: Range<usize>) -> bool {
    is_tracked(Tokens::of(&p.pieces_in(header)))
}

pub(super) fn is_tracked(header: Tokens<'_, '_>) -> bool {
    let key = without_key(header).1;
    tracked(key.split_once(";").map_or(key, |(key, _)| key)).is_some()
}

/// The value after the `track` that `written` starts with, without the parentheses around it. `None`
/// where that's a value of its own, like the calls `track()` and `track(a, b)`, `track[a]` or `track.a`.
pub(super) fn tracked<'p, 'a>(written: Tokens<'p, 'a>) -> Option<Tokens<'p, 'a>> {
    let key = without_sign(written.after(&["track"])?);
    let next = key.0.first()?;
    let is_call = key
        .inside("(", ")")
        .is_some_and(|args| args.is_empty() || args.find(&[",", ":"]).is_some());
    let is_own = is_call || matches!(next.text(), "[" | ".");
    (!is_own).then(|| without_parens(key))
}

/// The loop over the positions to write for the header at `header`, if that [tells
/// them](tells_positions).
pub(super) fn loop_over_positions(
    p: &mut Parser<'_>,
    start: LoopStart,
    header: Range<usize>,
) -> Option<Arg> {
    if !p.text()[header.clone()].contains('$') {
        return None;
    }
    let pieces = p.pieces_in(header);
    let found = WithPositions::of(Tokens::of(&pieces))?;
    let list = found.list.is_path().then(|| found.list.written());
    let list = list.as_deref().unwrap_or("todos");
    let position = found.position().unwrap_or("i");
    let key = found.key().map_or_else(
        || position.to_owned(),
        |key| key_by_position(p, key, found.item, &format!("{list}[{position}]"), position),
    );
    let code = by_position(start, list, position, &key);
    let args = code.into_iter().map(|code| Arg::Text(code.into()));
    Some(Arg::Note(NoteId::ReadItemsByIndex, args.collect()))
}

/// The parts of a header with one of the variables.
struct WithPositions<'p, 'a> {
    item: Tokens<'p, 'a>,
    list: Tokens<'p, 'a>,
    /// What stands after the list, between the `;`s: the key, and what declares names.
    after: Vec<Tokens<'p, 'a>>,
}

impl<'p, 'a> WithPositions<'p, 'a> {
    fn of(header: Tokens<'p, 'a>) -> Option<Self> {
        let (looped, after) = header.split_once(";").unwrap_or((header, Tokens::NONE));
        let (looped, key) = without_key(looped); // with a `,` before it
        let mut after = after.split(";");
        after.insert(0, key);
        let has_variable = |part: &Tokens<'_, '_>| {
            part.0.windows(2).any(|pair| {
                pair[0].text() == "$"
                    && pair[1].blanks().is_empty()
                    && VARIABLES.contains(&pair[1].text())
            })
        };
        if !after.iter().any(has_variable) {
            return None;
        }
        let (item, list, joined) = split_header(looped)?;
        matches!(joined, Joined::Of | Joined::In).then_some(Self { item, list, after })
    }

    /// What `let i = $index` calls the position.
    fn position(&self) -> Option<&'p str> {
        let mut declared = self
            .after
            .iter()
            .flat_map(|part| without_words(*part).split(","));
        declared.find_map(|part| {
            let [name, value @ ..] = part.0 else {
                return None;
            };
            let is_position = Tokens(value).is(&["=", "$", "index"]) && is_value_name(name.text());
            is_position.then(|| name.text())
        })
    }

    /// The value of its key.
    fn key(&self) -> Option<Tokens<'p, 'a>> {
        let mut parts = self.after.iter();
        let key = parts.find_map(|part| part.after(&["track"]).or_else(|| part.after(&["key"])))?;
        Some(without_parens(without_sign(key)))
    }
}

/// The `key` of a loop over positions called `position`, whose `item` its block reads as `read`. `…` for
/// one that holds more than names, fields and calls, where the item may stand in another way, and where
/// the item has no one name.
fn key_by_position(
    p: &Parser<'_>,
    key: Tokens<'_, '_>,
    item: Tokens<'_, '_>,
    read: &str,
    position: &str,
) -> String {
    if key.is(&["$", "index"]) {
        return position.to_owned();
    }
    let item = type_and_name(without_words(without_parens(item))).and_then(|(_, name)| name);
    let Some(item) = item else {
        return UNKNOWN.to_owned();
    };
    let mut code: Vec<Piece<'_>> = Vec::with_capacity(key.0.len());
    let mut written = String::new();
    let mut before = "";
    for (nth, piece) in key.0.iter().enumerate() {
        if nth > 0 {
            written.push_str(piece.blanks());
        }
        let text = piece.text();
        match (before, text) {
            (_, "$") => {}
            ("$", "index") => written.push_str(position),
            ("$", _) => return UNKNOWN.to_owned(),
            (".", _) => written.push_str(text),
            _ if text == item => written.push_str(read),
            _ => written.push_str(text),
        }
        if text != "$" {
            code.push(piece.clone());
        }
        before = text;
    }
    // The item may stand in the hole of a string or of an element too.
    let has_hole = |piece: &Piece<'_>| match piece.kind {
        Kind::Text => holds_hole(piece.text()),
        kind => kind == Kind::Element,
    };
    let is_told = Tokens::of(&code).is_path_with_calls() && !code.iter().any(has_hole);
    if is_told && p.kind_of_inserted(&written).is_some() {
        written
    } else {
        UNKNOWN.to_owned()
    }
}
