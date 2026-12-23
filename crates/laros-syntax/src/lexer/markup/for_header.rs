//! The header a fix writes for an `@for` without its parentheses, `Type name of list; key …`
//! (Language specification → Markup → Control flow). In parentheses alone, `x of names` still
//! lacks its item's type and its key, and a fix never writes what the compiler refuses.

use crate::SyntaxKind;
use crate::loop_text::{list_in_laros, numbers_in_laros};

use super::at_keyword::{BareHeader, bare_header, is_name, own_or};

/// The [bare header](bare_header) of an `@for`. Its item may be taken apart in braces of its own, as
/// in `const { id } of todos {`, and then its block opens after the list.
pub(super) fn bare_for_header(after: &str) -> BareHeader<'_> {
    let header = bare_header(after);
    past_own_braces(after, &header).unwrap_or(header)
}

/// The whole header in `after`, when the `{` that `header` ends with opens the item's own braces.
fn past_own_braces<'a>(after: &'a str, header: &BareHeader<'_>) -> Option<BareHeader<'a>> {
    /// How far an item is read for its `}`, in bytes: a line can hold many of these.
    const LONGEST_ITEM: usize = 256;
    if !header.has_block || !matches!(header.own, "" | "const" | "let" | "var") {
        return None;
    }
    let open = header.quoted_len - "{".len();
    let mut depth = 0usize;
    let mut bytes = after[open..].bytes().take(LONGEST_ITEM);
    let len = bytes.position(|byte| {
        match byte {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        depth == 0 || byte == b'\n'
    })?;
    let rest = after[open + len..].strip_prefix('}')?;
    let list = bare_header(rest);
    let follows = ["of", "in"].iter().any(|word| {
        after_word(list.own, word).is_some()
            || (list.own.starts_with(':') && split_at_word(list.own, word).is_some())
    });
    let blanks = |text: &str| text.len() - text.trim_start_matches(is_blank).len();
    let list_start = after.len() - rest.len() + blanks(rest);
    (list.has_block && follows).then(|| BareHeader {
        quoted_len: after.len() - rest.len() + list.quoted_len,
        own: &after[blanks(after)..list_start + list.own.len()],
        has_block: true,
    })
}

/// The header meant by `written`, with `…` for each part it lacks: `… x of names; key …` for
/// `x of names`, and for `names as x`, as Svelte and PHP write it. One value alone is the list,
/// but for a type's name. Empty when there's nothing, or no list to be told, as in `i = 0; i < 3`.
pub(super) fn for_header(written: &str) -> String {
    let (looped, key) = written.split_once(';').unwrap_or((written, ""));
    let looped = looped.trim();
    let parts = split_at_word(looped, "of").or_else(|| split_at_word(looped, "in"));
    let (item, list) = if let Some((item, list)) = parts {
        (item_of(item), list)
    } else if let Some((list, item)) = split_at_word(looped, "as") {
        // Svelte's key stands in parentheses after the item.
        let item = item.split('(').next().unwrap_or(item);
        (item_of(item.trim_end()), list)
    } else if is_type(looped) {
        (item_of(looped), "")
    } else if looped.is_empty() || outside_brackets(looped).any(|(_, c)| is_blank(c)) {
        return String::new();
    } else {
        ("…".to_owned(), looped)
    };
    // `i in 0..3` counts, in an order that tells its items apart.
    if let Some(numbers) = numbers_in_laros(list) {
        let name = item.rsplit(' ').next().filter(|name| is_name(name));
        let name = name.unwrap_or("i");
        return format!("number {name} of {numbers}; key {name}");
    }
    let key = after_word(key.trim_start(), "key").unwrap_or("");
    let list = list_in_laros(list).unwrap_or_default();
    format!("{item} of {}; key {}", own_or(&list, "…"), own_or(key, "…"))
}

/// The item's type and name in `written`, with `…` for the one it lacks, and for a type that
/// isn't Laros's, like `int` or JavaScript's `const`. `…` alone when it's no one item, as in
/// `a, b of pairs`.
fn item_of(written: &str) -> String {
    let (ty, name) = written.rsplit_once(is_blank).unwrap_or(("", written));
    let ty = ty.trim_end();
    if is_name(name) && is_type(ty) {
        written.to_owned()
    } else if ty.is_empty() && is_type(name) {
        format!("{name} …")
    } else if is_name(name) && (ty.is_empty() || is_name(ty)) {
        format!("… {name}")
    } else {
        "…".to_owned()
    }
}

/// Whether `text` is written as a type of Laros: a primitive one, or a name in upper case, a
/// package's before it or not, then what its `<…>` holds.
fn is_type(text: &str) -> bool {
    let (name, args) = text.split_at(text.find('<').unwrap_or(text.len()));
    let primitive = matches!(
        SyntaxKind::from_keyword(name),
        SyntaxKind::KW_BOOLEAN | SyntaxKind::KW_NUMBER | SyntaxKind::KW_STRING
    );
    let own_name = name.rsplit('.').next().unwrap_or(name);
    let named = name.split('.').all(is_name) && own_name.starts_with(|c: char| c.is_uppercase());
    (primitive || named) && (args.is_empty() || args.ends_with('>'))
}

/// `text` before and after the first `word` that stands on its own in it, outside its brackets.
fn split_at_word<'a>(text: &'a str, word: &str) -> Option<(&'a str, &'a str)> {
    outside_brackets(text).find_map(|(at, _)| {
        let before = &text[..at];
        let after = after_word(&text[at..], word)?;
        before
            .ends_with(is_blank)
            .then(|| (before.trim_end(), after))
    })
}

/// The characters of `text` that no `(…)` or `[…]` in it holds, each with where it stands.
fn outside_brackets(text: &str) -> impl Iterator<Item = (usize, char)> {
    let mut open = 0_usize;
    text.char_indices().filter(move |&(_, c)| {
        match c {
            '(' | '[' => open += 1,
            ')' | ']' => open = open.saturating_sub(1),
            _ => {}
        }
        open == 0
    })
}

/// What follows `word` in `text`, when `text` starts with it as a whole word.
fn after_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let after = text.strip_prefix(word)?;
    let whole = after.is_empty() || after.starts_with(is_blank);
    whole.then(|| after.trim_start())
}

const fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t')
}
