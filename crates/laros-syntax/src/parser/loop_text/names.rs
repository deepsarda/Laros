//! What to call the item of a loop, and what tells its items apart, by the name of its list or its
//! type.

use crate::SyntaxKind;
use crate::name_case::{in_upper_camel_case, right_name};

use super::numbers::UNKNOWN;
use super::pieces::Tokens;

/// The type of Laros's own that the items of the list called `list` have by its name: `number` for
/// `numbers`.
pub(super) fn own_type_in(list: &str) -> Option<&str> {
    let name = list.rsplit('.').next().unwrap_or(list);
    let one = name.strip_suffix('s')?;
    matches!(one, "string" | "number" | "boolean").then_some(one)
}

/// A type for an item called `name`: `Todo` for a `todo`. One letter tells none, and stands for a
/// text, as the words for one do.
pub(super) fn type_of(name: &str) -> String {
    const TEXTS: [&str; 9] = [
        "id", "key", "line", "name", "path", "tag", "text", "title", "word",
    ];
    let is_named = name.len() > 1 && !TEXTS.contains(&name);
    let named = in_upper_camel_case(name).filter(|_| is_named);
    named.unwrap_or_else(|| "string".to_owned())
}

/// [`type_of`] for an item that has fields, as no text does.
pub(super) fn type_with_fields(name: &str) -> String {
    match type_of(name) {
        text if text == "string" => "Item".to_owned(),
        ty => ty,
    }
}

/// A type for the items of the list called `list`: `Todo` for `todos`.
pub(super) fn type_of_items(list: &str) -> String {
    own_type_in(list).map_or_else(|| type_of(one_of(list)), str::to_owned)
}

/// What tells apart the items of type `ty` called `name`: the item itself, or its `id`. `…` where the
/// type is.
pub(super) fn key_of(ty: &str, name: &str) -> String {
    match ty {
        UNKNOWN => UNKNOWN.to_owned(),
        "string" | "number" | "boolean" => name.to_owned(),
        _ => format!("{name}.id"),
    }
}

/// What to call an item of type `ty` in the list called `list`: `task` for a `Task`, or as the
/// [list](one_of) has it, where the type is no name alone, or its name is taken by the list.
pub(crate) fn one_of_type(ty: &str, list: &str) -> String {
    let name = ty.rsplit('.').next().unwrap_or(ty);
    right_name(name, false)
        .filter(|name| name != list && is_value_name(name))
        .unwrap_or_else(|| one_of(list).to_owned())
}

/// What a list of items called `name` may be called. `as` and `is` are the language's own words.
pub(super) fn several(name: &str) -> String {
    if name.ends_with('s') || matches!(name, "a" | "i") {
        "items".to_owned()
    } else {
        format!("{name}s")
    }
}

/// What to call an item of the list called `list`: `row` for `rows` or `data.rows`. `item` where
/// that isn't its name without an `s`, or can't be a value's.
pub(crate) fn one_of(list: &str) -> &str {
    one_of_known(list).unwrap_or("item")
}

/// [`one_of`], where the list's name tells it.
pub(super) fn one_of_known(list: &str) -> Option<&str> {
    /// Ends of a word that leaves none without its `s`: `boxes`, `categories`, `status`.
    const NO_PLURAL_S: &[&str] = &[
        "ss", "us", "is", "ies", "ses", "xes", "zes", "ches", "shes", "news",
    ];
    /// Types of Laros's own, which hold others.
    const HOLDS_OTHERS: &[&str] = &["list", "map", "set"];
    let name = list.rsplit('.').next().unwrap_or(list);
    let one = name
        .strip_suffix('s')
        .filter(|_| !NO_PLURAL_S.iter().any(|end| name.ends_with(end)))
        .filter(|one| one.starts_with(|c: char| c.is_ascii_lowercase()) && is_value_name(one));
    one.filter(|one| !HOLDS_OTHERS.contains(one))
}

/// The two names of an `@catch` whose `header` is written so: the failure's and the context's. One name
/// is the failure's. `None` where it holds anything but names, or tells none.
pub(crate) fn names_of_catch(header: Tokens<'_, '_>) -> Option<String> {
    const CONTEXT: &str = "ctx";
    let mut names = Vec::new();
    for part in header
        .split(",")
        .into_iter()
        .filter(|part| !part.is_empty())
    {
        let [name] = part.0 else {
            return None;
        };
        names.push(name.text());
    }
    if !names.iter().all(|name| is_value_name(name)) {
        return None;
    }
    match *names.as_slice() {
        [] | [CONTEXT] => None,
        [failure] => Some(format!("{failure}, {CONTEXT}")),
        [failure, context, ..] => Some(format!("{failure}, {context}")),
    }
}

pub(super) fn is_value_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && SyntaxKind::from_keyword(text) == SyntaxKind::NAME
}
