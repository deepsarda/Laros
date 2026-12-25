//! The header of a loop over the items of a list, or through numbers, as other languages write it.

use std::ops::Range;

use crate::parser::Parser;

use super::angular::{is_tracked, tracked};
use super::item::{type_and_name, without_parens, without_words};
use super::list::{list_alone, list_in_laros, named_in, type_shown_by};
use super::names::{
    key_of, one_of, one_of_known, own_type_in, several, type_of, type_of_items, type_with_fields,
};
use super::numbers::{DOTS, numbers_in_laros, positions_of};
use super::pieces::{Piece, Tokens};

/// The type to write for the item of the loop with the header at `header`: `Todo` for `const todo of
/// todos`. `None` when the header doesn't tell one item and its list.
pub(crate) fn type_of_item(p: &mut Parser<'_>, header: Range<usize>) -> Option<String> {
    let pieces = p.pieces_of_loop(header);
    Header::of(p, Tokens::of(&pieces)).map(|header| header.ty)
}

/// The parts of a loop's header, as Laros writes them.
#[derive(Debug)]
pub(super) struct Header {
    /// `Todo`
    pub(super) ty: String,
    /// `todo`
    pub(super) name: String,
    pub(super) list: String,
    /// `todo.id`
    pub(super) key: String,
}

/// How a header of another language joins its item and its list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Joined {
    /// `todo of todos`
    Of,
    /// `todo in todos`
    In,
    /// `todos as todo`, as Svelte and PHP write it, with the list first.
    As,
    /// `todo : todos`
    Colon,
    /// Go's `todo := range todos`
    Range,
}

/// What may stand between a header's item and its list.
const JOINS: [&str; 5] = ["of", "in", "as", ":=", ":"];

impl Header {
    /// The header meant by `written`, what a loop's parentheses hold or would: `todo in todos`,
    /// `const todo of todos`, `_, todo := range todos`, `i in 0..3` or `todos as todo`. `None` when
    /// it doesn't tell one item and its list.
    pub(super) fn of(p: &Parser<'_>, written: Tokens<'_, '_>) -> Option<Self> {
        // A line below may be no part of it, unless it's Angular's `track`.
        if written.0.iter().skip(1).any(Piece::is_on_new_line) && !is_tracked(written) {
            return None;
        }
        let (looped, key) = without_key(written);
        let key = key.split_once(";").map_or(key, |(key, _)| key);
        let (item, list, joined) = split_header(looped)?;
        // Svelte's key stands in parentheses after the item: `todos as todo (todo.id)`.
        let after_item = (joined == Joined::As).then(|| item.find(&["("])).flatten();
        let (item, key) = match after_item {
            Some(at) if at > 0 => (Tokens(&item.0[..at]), Tokens(&item.0[at..])),
            _ => (item, key),
        };
        let own_key = own_key(p, key);

        let item = without_words(without_parens(item));
        let past_index = item.after(&["_", ","]);
        let (ty, name) = type_and_name(past_index.unwrap_or(item))?;

        let numbers = match joined {
            Joined::Of if !list.holds(&DOTS) => None, // a `range(3)` is the person's own there
            Joined::Of | Joined::In | Joined::As | Joined::Colon => numbers_in_laros(p, list),
            // Without the index, Go's `range` gives each item, and alone each position.
            Joined::Range if past_index.is_some() => None,
            Joined::Range => Some(positions_of(p, list)),
        };
        if let Some(numbers) = numbers {
            let name = name.unwrap_or_else(|| "i".to_owned());
            return Some(Self {
                ty: "number".to_owned(),
                list: numbers,
                key: own_key.unwrap_or_else(|| name.clone()),
                name,
            });
        }

        // The list that a `todos.filter(…)` starts with has the same items.
        let of = named_in(list);
        let type_of_list = type_shown_by(list).or_else(|| own_type_in(&of));
        let type_of_list = type_of_list.map(str::to_owned);
        let list = list_in_laros(p, list);
        let name = match name {
            Some(name) => name,
            None if list.is_some() => one_of(&of).to_owned(),
            None => return None,
        };
        // The name of `t of todos` tells less than its list's.
        let named = if name.len() > 1 {
            &name
        } else {
            one_of_known(&of).unwrap_or_default()
        };
        let ty = ty.or(type_of_list).unwrap_or_else(|| type_of(named));
        // A `t.id` is no text's.
        let has_fields = own_key.as_ref().is_some_and(|key| {
            let field = key.strip_prefix(name.as_str());
            field.is_some_and(|field| field.starts_with('.'))
        });
        let ty = if has_fields && ty == "string" {
            type_with_fields(named)
        } else {
            ty
        };
        Some(Self {
            key: own_key.unwrap_or_else(|| key_of(&ty, &name)),
            ty,
            list: list.unwrap_or_else(|| several(&name)),
            name,
        })
    }

    /// The header meant by `written` when that's its list alone.
    pub(super) fn of_list(p: &Parser<'_>, written: Tokens<'_, '_>) -> Option<Self> {
        let is_type = |word: &Piece<'_>| word.text().starts_with(|c: char| c.is_ascii_uppercase());
        if matches!(written.0, [word] if is_type(word)) {
            return None;
        }
        let list = list_alone(p, written)?;
        let of = named_in(written);
        let name = one_of(&of);
        let ty = type_shown_by(written).map_or_else(|| type_of_items(&of), str::to_owned);
        Some(Self {
            key: key_of(&ty, name),
            name: name.to_owned(),
            ty,
            list,
        })
    }
}

/// What the header `written` has before its key, and the key. It stands after a `;`, or after a `,` or
/// nothing where that's missing: `todo of todos, key todo.id`. Angular has a `track` for the `key`.
pub(super) fn without_key<'p, 'a>(written: Tokens<'p, 'a>) -> (Tokens<'p, 'a>, Tokens<'p, 'a>) {
    if let Some(parts) = written.split_once(";") {
        return parts;
    }
    let all = written.0;
    let mut outside = written.outside_brackets().skip(1);
    let joined = outside.find(|(_, piece)| JOINS.contains(&piece.text()));
    let list = joined.map_or(all.len(), |(at, _)| at + 1);
    let key = outside.map(|(at, _)| at).find(|&at| {
        let next = all.get(at + 1);
        let has_value =
            next.is_some_and(|next| next.starts_value() || matches!(next.text(), "=" | ":"));
        let is_after = |before: &Piece<'_>| before.text() == "," || before.ends_value();
        let is_word = matches!(all[at].text(), "key" | "track") && is_after(&all[at - 1]);
        at > list && is_word && has_value
    });
    let Some(at) = key else {
        return (written, Tokens::NONE);
    };
    let looped = Tokens(&all[..at]);
    (looped.before(&[","]).unwrap_or(looped), Tokens(&all[at..]))
}

/// The person's own value in `written`, what follows a header's `;`: `todo.id` in `key todo.id`, or in
/// Angular's `track todo.id` and `track(todo.id)`, whose `$index` Laros has no name for.
fn own_key(p: &Parser<'_>, written: Tokens<'_, '_>) -> Option<String> {
    let key = written
        .after(&["key"])
        .or_else(|| tracked(written))
        .or_else(|| written.inside("(", ")"))?;
    let key = without_sign(key).written();
    (key != "index" && p.kind_of_inserted(&key).is_some()).then_some(key)
}

/// A key without the `:` or the `=` that other languages have after the word before it.
pub(super) fn without_sign<'p, 'a>(key: Tokens<'p, 'a>) -> Tokens<'p, 'a> {
    let mut signs = [":", "="].iter();
    signs.find_map(|sign| key.after(&[sign])).unwrap_or(key)
}

/// The item and the list of a header, and what joins them.
pub(super) fn split_header<'p, 'a>(
    looped: Tokens<'p, 'a>,
) -> Option<(Tokens<'p, 'a>, Tokens<'p, 'a>, Joined)> {
    let mut outside = looped.outside_brackets().skip(1);
    let word = outside.find(|(_, piece)| matches!(piece.text(), "of" | "in" | ":="));
    if let Some((at, word)) = word {
        let (item, list) = looped.around(at);
        return match word.text() {
            ":=" => Some((item, list.after(&["range"])?, Joined::Range)),
            "in" => Some((item, list, Joined::In)),
            // The item of `let of of rows` is called `of`.
            _ if list.0.len() > 1 && list.0[0].text() == "of" => {
                let (item, list) = looped.around(at + 1);
                Some((item, list, Joined::Of))
            }
            _ => Some((item, list, Joined::Of)),
        };
    }
    if let Some((list, item)) = looped.split_once("as") {
        return Some((item, list, Joined::As));
    }
    let (item, list) = looped.split_once(":")?;
    Some((item, list, Joined::Colon))
}
