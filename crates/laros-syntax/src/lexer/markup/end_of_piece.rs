//! Where a string or an element ends in the header behind a keyword of markup, read ahead byte by byte.
//! What either holds is no part of the header: not the `)` of `@foreach (x of f("a) b")) {`, and not the
//! one of `@switch (f(<p>a) b</p>)) {`.

use smallvec::{SmallVec, smallvec};

use crate::lexer::starts_hole;

use super::at_keyword::LONGEST_HEADER;
use super::{WORDS_BEFORE_VALUES, starts_tag, starts_tag_in_code};

/// What's open at a byte.
#[derive(Debug, Clone, Copy)]
enum Open {
    /// A string, or an attribute's value, which this quote closes.
    Quoted(u8),
    /// The code in braces.
    Code,
    /// A tag, up to its `>`.
    Tag,
    /// The text between an element's tags.
    Text,
}

/// Where the string or the element that starts at byte `start` of `code` ends, when one does there and
/// closes on its line: `"…"`, with whatever its holes hold, `'…'` as other languages write it, or
/// `<p>…</p>`. A `'` after a letter is the one in `don't`.
pub(super) fn end_of_piece(code: &str, start: usize) -> Option<usize> {
    let bytes = code.as_bytes();
    let bytes = &bytes[..bytes.len().min(start + LONGEST_HEADER)];
    let after_letter = start > 0 && bytes[start - 1].is_ascii_alphanumeric();
    let first = match bytes[start] {
        b'\'' if after_letter => return None,
        quote @ (b'"' | b'\'') => Open::Quoted(quote),
        b'<' if !ends_value(&code[..start]) && starts_tag_in_code(code, start) => Open::Tag,
        _ => return None,
    };
    let mut open: SmallVec<[Open; 8]> = smallvec![first];
    let mut at = start + 1;
    while let Some(innermost) = open.last_mut() {
        let byte = *bytes.get(at)?;
        let next = bytes.get(at + 1);
        at += 1;
        match (*innermost, byte) {
            (_, b'\n') => return None,
            (Open::Quoted(quote), _) if byte == quote => {
                open.pop();
            }
            (Open::Code, b'}') => {
                open.pop();
            }
            (Open::Quoted(_) | Open::Text, b'\\') => at += 1,
            (Open::Quoted(b'"') | Open::Text, _) if starts_hole(&bytes[at - 1..]) => {
                open.push(Open::Code);
                at += 1;
            }
            (Open::Code | Open::Tag, b'{') => open.push(Open::Code),
            (Open::Code, b'"') | (Open::Tag, b'"' | b'\'') => open.push(Open::Quoted(byte)),
            (Open::Tag, b'/') if next == Some(&b'>') => {
                open.pop();
                at += 1;
            }
            (Open::Tag, b'>') => *innermost = Open::Text,
            (Open::Text, b'<') if next == Some(&b'/') => {
                open.pop();
                at += bytes[at..].iter().position(|&byte| byte == b'>')? + 1;
            }
            (Open::Text, b'<') if starts_tag(code, at - 1) => open.push(Open::Tag),
            _ => {}
        }
    }
    Some(at)
}

/// Whether the code `before` a `<` ends with a value, so that the sign compares: `(a <b && c> d)`, or `<>`
/// as other languages write `!=`.
fn ends_value(before: &str) -> bool {
    let before = before.trim_end();
    let is_in_name = |c: char| c.is_alphanumeric() || c == '_';
    let (before, word) = before.split_at(before.trim_end_matches(is_in_name).len());
    if word.is_empty() {
        before.ends_with([')', ']', '}', '"', '\''])
    } else {
        // `a.of` is a value.
        before.ends_with('.') || !WORDS_BEFORE_VALUES.contains(&word)
    }
}
