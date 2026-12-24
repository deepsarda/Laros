//! The item of a loop of another language, `final String name` or `const auto& todo`, as Laros writes
//! it.

use crate::name_case::in_lower_camel_case;
use crate::parser::laros_name_in_type;
use crate::{TypeInLaros, type_in_laros};

use super::MAX_LIST_CHARS;
use super::names::is_value_name;
use super::pieces::{Kind, Piece, Tokens};

/// What C++ writes between a type and a name.
const MARKS: [&str; 3] = ["&", "&&", "*"];

/// `item` without the parentheses around it, as in `for (todo) in todos`. With a `,` in them, they hold
/// more than one.
pub(super) fn without_parens<'p, 'a>(item: Tokens<'p, 'a>) -> Tokens<'p, 'a> {
    let inside = item.inside("(", ")");
    let inside = inside.filter(|inside| inside.find(&[","]).is_none());
    inside.unwrap_or(item)
}

/// `item` without the words that other languages write before a variable, and the `&` of C++ there.
pub(super) fn without_words<'p, 'a>(mut item: Tokens<'p, 'a>) -> Tokens<'p, 'a> {
    const WORDS: [&str; 6] = ["let", "const", "var", "mut", "final", "auto"];
    while let [first, rest @ ..] = item.0
        && !rest.is_empty()
        && (WORDS.contains(&first.text()) || MARKS.contains(&first.text()))
    {
        item = Tokens(rest);
    }
    item
}

/// The type of an item, if it has one, and its name, if it has one that's no `_`. `None` for what's
/// no one item.
pub(super) fn type_and_name(item: Tokens<'_, '_>) -> Option<(Option<String>, Option<String>)> {
    // TypeScript has the name first: `todo: Todo`.
    let (ty, name) = match item.split_once(":") {
        Some((name, ty)) => (ty, name),
        None => split_type(item)?,
    };
    let [name] = name.0 else {
        return None;
    };
    let known = type_of_item(ty);
    // One word before the name may be a type that no language has. More of them are no type.
    let has_words = |(nth, piece): (usize, &Piece<'_>)| {
        piece.text() == "," || (nth > 0 && !piece.blanks().is_empty())
    };
    if known.is_none() && ty.0.iter().enumerate().any(has_words) {
        return None;
    }
    let name = name.text();
    if name == "_" {
        return Some((known, None));
    }
    let name = if name.starts_with(|c: char| c.is_ascii_uppercase()) {
        in_lower_camel_case(name)
    } else {
        name.to_owned()
    };
    is_value_name(&name).then_some((known, Some(name)))
}

/// The type and the name of `item`, with nothing for a type that it lacks. `None` for `a.b`, whose name
/// follows no type.
fn split_type<'p, 'a>(item: Tokens<'p, 'a>) -> Option<(Tokens<'p, 'a>, Tokens<'p, 'a>)> {
    let (written, name) = item.0.split_at(item.0.len().checked_sub(1)?);
    let mut ty = written;
    while let [before @ .., last] = ty
        && MARKS.contains(&last.text())
    {
        ty = before;
    }
    let is_apart = ty.len() < written.len() || name.iter().all(|name| !name.blanks().is_empty());
    (written.is_empty() || is_apart).then_some((Tokens(ty), Tokens(name)))
}

/// The type `written` as Laros writes it: `Map<string, number>` for Java's `Map<String, Integer>`,
/// and `string` for C++'s `std::string`. `None` for what may be no type.
fn type_of_item(written: Tokens<'_, '_>) -> Option<String> {
    let written = written.after(&["std", "::"]).unwrap_or(written);
    if written.len() > MAX_LIST_CHARS || !is_one_type(written) {
        return None;
    }
    let mut ty = String::new();
    for (nth, piece) in written.0.iter().enumerate() {
        if nth > 0 {
            ty.push_str(piece.blanks());
        }
        if piece.kind != Kind::Word {
            ty.push_str(piece.text());
            continue;
        }
        let has_args = written
            .0
            .get(nth + 1)
            .is_some_and(|next| next.text() == "<");
        let laros = if has_args {
            match type_in_laros(piece.text()) {
                Some(TypeInLaros::Named { name, .. }) => Some(name),
                _ => None,
            }
        } else {
            laros_name_in_type(piece.text())
        };
        let word = laros.unwrap_or(piece.text());
        let is_type = matches!(word, "string" | "number" | "boolean")
            || word.starts_with(|c: char| c.is_ascii_uppercase());
        if !is_type {
            return None;
        }
        ty.push_str(word);
    }
    Some(ty)
}

/// Whether `written` is a word, or one with others in `<…>` after it.
fn is_one_type(written: Tokens<'_, '_>) -> bool {
    let count = |sign| {
        written
            .0
            .iter()
            .filter(|piece| piece.text() == sign)
            .count()
    };
    let is_part =
        |piece: &Piece<'_>| piece.kind == Kind::Word || matches!(piece.text(), "<" | ">" | ",");
    match written.0 {
        [word] => word.kind == Kind::Word,
        [word, open, .., close] => {
            word.kind == Kind::Word
                && open.text() == "<"
                && close.text() == ">"
                && written.0.iter().all(is_part)
                && count("<") == count(">")
        }
        _ => false,
    }
}
