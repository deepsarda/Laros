//! The item of a loop of another language, `final String name` or `const auto& todo`, as Laros writes
//! it.

use crate::name_case::in_lower_camel_case;
use crate::parser::laros_name_in_type;
use crate::{TypeInLaros, type_in_laros};

use super::{MAX_LIST_CHARS, is_value_name};

/// `item` without the parentheses around it, as in `for (todo) in todos`. With a `,` in them, they hold
/// more than one.
pub(super) fn without_parens(item: &str) -> &str {
    let inside = item.strip_prefix('(');
    let inside = inside.and_then(|rest| rest.strip_suffix(')'));
    inside
        .filter(|inside| !inside.contains(','))
        .map_or(item, str::trim)
}

/// `item` without the words that other languages write before a variable, and the `&` of C++ there.
pub(super) fn without_words(mut item: &str) -> &str {
    const WORDS: [&str; 7] = ["let ", "const ", "var ", "mut ", "final ", "auto ", "auto&"];
    while let Some(rest) = WORDS.iter().find_map(|word| item.strip_prefix(word)) {
        item = rest.trim_start();
    }
    item.trim_start_matches('&').trim_start()
}

/// The type of an item, if it has one, and its name, if it has one that's no `_`. `None` for what's
/// no one item.
pub(super) fn type_and_name(item: &str) -> Option<(Option<String>, Option<String>)> {
    // TypeScript's `todo: Todo`, and not the `::` of C++.
    let name_first = item
        .split_once(':')
        .filter(|(_, ty)| !ty.starts_with(':'))
        .map(|(name, ty)| (ty.trim(), name.trim_end()));
    let type_first = item
        .rsplit_once(char::is_whitespace)
        .map(|(ty, name)| (ty.trim_end(), name));
    let (written, name) = name_first.or(type_first).unwrap_or(("", item));
    let ty = type_of_item(written);
    // One word before the name may be a type that no language has. More of them are no type.
    if ty.is_none() && written.contains([',', ' ', '\t']) {
        return None;
    }
    if name == "_" {
        return Some((ty, None));
    }
    let name = name.trim_start_matches(['&', '*']); // C++'s `Todo &todo`
    let name = if name.starts_with(|c: char| c.is_ascii_uppercase()) {
        in_lower_camel_case(name)
    } else {
        name.to_owned()
    };
    is_value_name(&name).then_some((ty, Some(name)))
}

/// The type `written` as Laros writes it: `Map<string, number>` for Java's `Map<String, Integer>`,
/// and `string` for C++'s `std::string&`. `None` for what may be no type.
fn type_of_item(written: &str) -> Option<String> {
    let written = written.trim_end_matches(['&', '*']).trim_end();
    let written = written.strip_prefix("std::").unwrap_or(written);
    if written.len() > MAX_LIST_CHARS || !is_one_type(written) {
        return None;
    }
    let mut ty = String::new();
    let mut rest = written;
    while let Some(start) = rest.find(|c: char| c.is_ascii_alphanumeric()) {
        let (between, from_word) = rest.split_at(start);
        let end = from_word.find(|c: char| !c.is_ascii_alphanumeric());
        let (word, after) = from_word.split_at(end.unwrap_or(from_word.len()));
        let laros = if after.starts_with('<') {
            match type_in_laros(word) {
                Some(TypeInLaros::Named { name, .. }) => Some(name),
                _ => None,
            }
        } else {
            laros_name_in_type(word)
        };
        let word = laros.unwrap_or(word);
        let is_type = matches!(word, "string" | "number" | "boolean")
            || word.starts_with(|c: char| c.is_ascii_uppercase());
        if !is_type {
            return None;
        }
        ty.push_str(between);
        ty.push_str(word);
        rest = after;
    }
    ty.push_str(rest);
    Some(ty)
}

/// Whether `written` is a word, or one with others in `<…>` after it.
fn is_one_type(written: &str) -> bool {
    let (word, args) = written.split_at(written.find('<').unwrap_or(written.len()));
    let opened = args.matches('<').count();
    !word.is_empty()
        && word.chars().all(|c| c.is_ascii_alphanumeric())
        && args
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "<>, ".contains(c))
        && opened == args.matches('>').count()
        && (args.is_empty() || args.ends_with('>'))
}
