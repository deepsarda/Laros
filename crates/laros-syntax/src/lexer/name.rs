//! A name with a letter outside `a` to `z` and `A` to `Z` in it, like `größe`: one name, with
//! one error, so it still resolves (Language specification → Lexical structure → Names,
//! rule 1; Compiler → The front end → The lexers, the table of the errors the lexers find).
//! Code mode reads names this way, and so does tag mode, for tag names and attribute names.

use laros_diagnostics::{Diagnostic, messages::S013};

use crate::lexer::Src;

/// Whether a name can start with `c`: a letter, of any alphabet, or a `_`.
pub(crate) fn starts_name(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

/// Whether a name can hold `c`: a letter, of any alphabet, a digit or a `_`.
pub(crate) fn is_in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether the name of a tag or of an attribute can hold `c`: a `-` or a `:` too.
pub(crate) fn is_in_tag_name(c: char) -> bool {
    is_in_name(c) || matches!(c, '-' | ':')
}

/// The characters a mode's names hold besides letters, digits and `_`: tag and attribute
/// names hold `-` and `:` too (`my-widget`, `on:click`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameChars {
    Code,
    Tag,
}

impl NameChars {
    fn takes(self, ch: char) -> bool {
        match self {
            Self::Code => is_in_name(ch),
            Self::Tag => is_in_tag_name(ch),
        }
    }
}

/// A name the mode's own rule read as the `ascii_len` bytes at `start` (zero when it starts
/// with a letter outside `a` to `z` and `A` to `Z`), extended over every letter, digit and
/// other character of the mode's names that follows: its length, and its one error
/// (`S013`) when the name holds a letter outside `a` to `z` and `A` to `Z`. `None` when no
/// name stands at `start`: the mode's rule read none, and no letter starts one there.
pub(crate) fn scan_name(
    src: Src<'_>,
    start: usize,
    ascii_len: usize,
    chars: NameChars,
) -> Option<(usize, Option<Diagnostic>)> {
    let text = src.text;
    let first = text[start + ascii_len..].chars().next();
    if ascii_len == 0 && !first.is_some_and(char::is_alphabetic) {
        return None;
    }
    let rest: usize = text[start + ascii_len..]
        .chars()
        .take_while(|&ch| chars.takes(ch))
        .map(char::len_utf8)
        .sum();
    let len = ascii_len + rest;
    // The mode's rule takes every ASCII character its names hold, so whatever the scan
    // added past it holds a character outside them.
    let error = (rest > 0).then(|| {
        let end = start + len;
        src.error(
            S013::OtherLetters {
                found: src.quote(start, end),
            },
            start,
            end,
        )
    });
    Some((len, error))
}
