//! What somebody reads in a text that inserts values, worked out from the two rules alone: `@{name}` inserts
//! a value, and a `\` in front of `@`, `{` or `}` writes the sign itself. A second pair of braces around the
//! name makes a map, which lacks a value. Nothing here comes from the compiler, so where the two disagree, one of them is wrong.

use std::collections::BTreeSet;

use laros_diagnostics::Code;

/// The kinds of text that insert values. They share the two rules, and differ in what's a mistake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// The text of a page, where a bare brace is a mistake, and an `@` starts an `@if` too.
    Page,
    /// The value of an attribute in quotes, where only a name in braces is one.
    Quoted,
    /// A string, where a `\` has other meanings too, and one that has none is a mistake.
    String,
}

/// A piece of what's read, in order. Two texts are never next to each other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Shown {
    Text(String),
    /// The value of the code in the braces.
    Value(String),
}

/// The first mistake in a text, and where it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mistake {
    Of(Code, usize),
    /// Code starts here that isn't a name alone, so the mistake is the code's: here, or behind it.
    InCode(usize),
}

const SIGNS: [char; 3] = ['@', '{', '}'];

/// What `text` shows as a text of `kind`.
pub(super) fn read(kind: Kind, text: &str) -> Result<Vec<Shown>, Mistake> {
    let mut shown = Vec::new();
    // Each `}` that a `\@{` before it takes along.
    let mut taken = BTreeSet::new();
    let mut at = 0;
    while let Some(next) = text[at..].chars().next() {
        let rest = &text[at..];
        if next == '\\' {
            let row = backslashes(rest);
            let behind = &rest[row..];
            let is_before_a_sign = behind.starts_with(SIGNS);
            let has_pairs = is_before_a_sign || kind == Kind::String;
            show(&mut shown, &rest[..if has_pairs { row / 2 } else { row }]);
            at += row;
            if row.is_multiple_of(2) || !has_pairs {
                continue;
            }
            // Of the escapes that only strings have, the tests write `\n` alone.
            if behind.starts_with('n') {
                show(&mut shown, "\n");
                at += 1;
                continue;
            }
            if !is_before_a_sign {
                return Err(Mistake::Of(Code::S009, at - 1));
            }
            let signs = if behind.starts_with("@{") { 2 } else { 1 };
            if signs == 2 {
                taken.extend(close_of(text, at + 1));
            }
            show(&mut shown, &behind[..signs]);
            at += signs;
            continue;
        }
        if rest.starts_with("@{") {
            if is_name_in_two_pairs(&rest[1..]) {
                let inside = rest["@{{".len()..].trim_start_matches(' ');
                let name = text.len() - inside.len();
                return Err(Mistake::Of(Code::S201, name));
            }
            let (name, len) = name_in_a_pair(&rest[1..]).ok_or(Mistake::InCode(at))?;
            shown.push(Shown::Value(name.to_owned()));
            at += 1 + len;
            continue;
        }
        if kind == Kind::Page && rest.starts_with("@if (") {
            return Err(Mistake::InCode(at));
        }
        if rest.starts_with("${") {
            return Err(Mistake::Of(Code::S193, at));
        }
        let is_bare = matches!(next, '{' | '}') && !taken.contains(&at);
        let is_mistake = match kind {
            Kind::Page => is_bare,
            Kind::Quoted => is_bare && is_name_in_braces(rest),
            Kind::String => false,
        };
        if is_mistake {
            return Err(Mistake::Of(Code::S191, at));
        }
        show(&mut shown, &rest[..next.len_utf8()]);
        at += next.len_utf8();
    }
    Ok(shown)
}

/// Adds `text` to what's `shown`.
pub(super) fn show(shown: &mut Vec<Shown>, text: &str) {
    match shown.last_mut() {
        _ if text.is_empty() => {}
        Some(Shown::Text(before)) => before.push_str(text),
        _ => shown.push(Shown::Text(text.to_owned())),
    }
}

/// How many `\` stand at the start of `text`.
fn backslashes(text: &str) -> usize {
    text.len() - text.trim_start_matches('\\').len()
}

/// Where the `}` stands that closes the `{` at `open`: not one with a `\`, nor the one of another pair.
fn close_of(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0_usize;
    let mut at = open;
    while let Some(next) = text[at..].chars().next() {
        match next {
            '\\' => {
                let row = backslashes(&text[at..]);
                let is_escape = row % 2 == 1 && text[at + row..].starts_with(SIGNS);
                at += row + usize::from(is_escape);
                continue;
            }
            '{' => depth += 1,
            '}' if depth == 1 => return Some(at),
            '}' => depth -= 1,
            _ => {}
        }
        at += next.len_utf8();
    }
    None
}

/// The name, or the path of names, that's alone in the pair of braces at the start of `text`, and the length
/// of it all.
fn name_in_a_pair(text: &str) -> Option<(&str, usize)> {
    let (inside, _) = text.strip_prefix('{')?.split_once('}')?;
    let name = inside.trim_matches(' ');
    let is_name = |part: &str| {
        part.starts_with(|c: char| c.is_ascii_alphabetic())
            && part.chars().all(|c| c.is_ascii_alphanumeric())
    };
    name.split('.')
        .all(is_name)
        .then_some((name, inside.len() + "{}".len()))
}

/// Whether `text` starts with a name in braces: in one pair, as in `{name}`, or in two, as in `{{ name }}`.
fn is_name_in_braces(text: &str) -> bool {
    name_in_a_pair(text).is_some() || is_name_in_two_pairs(text)
}

fn is_name_in_two_pairs(text: &str) -> bool {
    let inner = text.strip_prefix('{').unwrap_or_default();
    name_in_a_pair(inner).is_some_and(|(_, len)| inner[len..].starts_with('}'))
}
