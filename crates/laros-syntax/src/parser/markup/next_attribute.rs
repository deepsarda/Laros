//! What tells that an attribute's `@{` was left open and its tag goes on, as in
//! `<Card title=@{t body=@{b} />` (Compiler → 10. The front end → The parser → Recovery).
//!
//! `body="b"` alone doesn't tell. Code may hold it, as in `@{string body="b"; f(body)}`, and so may
//! a mistake in a hole that closes, like `@{body="b"}`. **What follows it does**: in a tag,
//! attributes stand one after another up to the `>` or the `/>`, and no code reads so.

/// The attributes that stand one after another from some byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Attributes {
    pub(super) end: usize,
    /// They're a tag's for certain: its end follows them, or one holds an `@{` that's never closed
    /// or comes to another `@{` first, as only a tag with more than one left open does.
    pub(super) in_a_tag: bool,
}

/// What stands after an attribute's name.
enum Value<'a> {
    /// A `=` and a whole value, `"…"` or `@{…}`, and then this.
    Whole(&'a str),
    /// A `=` and an `@{` with no `}` of its own before the next `@{`.
    LeftOpen,
    /// Neither.
    None,
}

/// The attributes at byte `start` of `text`, or none where the tag's `/>` stands there. Each that
/// starts a line has a value, and so has the first, since a name alone there may be code: `a` above
/// `> b`.
pub(super) fn attributes_at(text: &str, start: usize) -> Attributes {
    let mut end = start;
    let mut needs_value = true;
    let in_a_tag = loop {
        let rest = &text[end..];
        if !rest.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
            break rest.starts_with("/>") || (end > start && starts_with_tag_end(text, end));
        }
        let after_name = rest.trim_start_matches(is_name_char);
        let name_end = text.len() - after_name.len();
        let is_whole =
            after_name.starts_with(char::is_whitespace) || starts_with_tag_end(text, name_end);
        let after = match value_at(after_name) {
            Value::Whole(after) => after,
            Value::LeftOpen => break true,
            Value::None if !needs_value && is_whole => after_name,
            Value::None => break false,
        };
        let next = after.trim_start();
        needs_value = after[..after.len() - next.len()].contains('\n');
        end = text.len() - next.len();
    };
    Attributes { end, in_a_tag }
}

/// Whether an attribute with a value starts `text`.
pub(super) fn starts_attribute(text: &str) -> bool {
    let after_name = text.trim_start_matches(is_name_char);
    after_name.len() < text.len()
        && ["=\"", "=@{"]
            .iter()
            .any(|value| after_name.starts_with(value))
}

/// Whether an attribute's name and its `=` start `text`, whatever the value is. A `==` compares, and a `=>`
/// is a function's.
pub(super) fn starts_with_name(text: &str) -> bool {
    let after_name = text.trim_start_matches(is_name_char);
    let value = after_name.strip_prefix('=');
    after_name.len() < text.len() && value.is_some_and(|it| !it.starts_with(['=', '>']))
}

/// Where the attribute's name starts that ends `code`, if one can stand there: at the start of the
/// code, or after white space.
pub(super) fn name_at_end(code: &str) -> Option<usize> {
    let before = code.trim_end_matches(is_name_char);
    let stands_apart = before.is_empty() || before.ends_with(char::is_whitespace);
    stands_apart.then_some(before.len())
}

const fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':')
}

/// Whether a tag ends at byte `at` of `text`. A `>=`, and a `>` with a space on each side, may
/// compare: `b="c" > d`.
fn starts_with_tag_end(text: &str, at: usize) -> bool {
    let (before, rest) = text.split_at(at);
    let is_spaced = before.ends_with(char::is_whitespace);
    let may_compare =
        |after: &str| after.starts_with('=') || (is_spaced && after.starts_with([' ', '\t']));
    let after_gt = rest.strip_prefix('>');
    rest.starts_with("/>") || after_gt.is_some_and(|after| !may_compare(after))
}

fn value_at(after_name: &str) -> Value<'_> {
    if let Some(text) = after_name.strip_prefix("=\"") {
        match text.find(['"', '\n']) {
            Some(end) if text[end..].starts_with('"') => Value::Whole(&text[end + 1..]),
            _ => Value::None,
        }
    } else if let Some(code) = after_name.strip_prefix("=@{") {
        close_of(code).map_or(Value::LeftOpen, |close| Value::Whole(&code[close + 1..]))
    } else {
        Value::None
    }
}

/// Where the `}` stands that closes the `@{` before `code`, with no other `@{` before it. The search
/// ends at that one, so however many are left open in a file, each part of it is looked at once.
fn close_of(code: &str) -> Option<usize> {
    let bytes = code.as_bytes();
    let mut open = 1_usize;
    let mut in_string = false;
    for (at, &byte) in bytes.iter().enumerate() {
        match byte {
            // No string goes on below its line.
            b'\n' => in_string = false,
            b'"' => in_string = !in_string,
            b'@' if !in_string && bytes.get(at + 1) == Some(&b'{') => return None,
            b'{' if !in_string => open += 1,
            b'}' if !in_string => {
                open -= 1;
                if open == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
    }
    None
}
