//! Python's strings with a letter before their quote, like `f'hi {name}'`, and `laros fix`'s
//! conversion of a closed one to the double-quoted Laros string with the same value (Language
//! specification → Lexical structure → Literals → Strings, rule 1).
//!
//! As with [JavaScript's](super::js_string), a conversion is offered only where it's certain to keep
//! the value.

use std::iter::Peekable;
use std::str::CharIndices;

use laros_base::FilePath;

use crate::lexer::code::js_string::{
    Part, Unconvertible, encode, hex_digits, scan_js_string, skip_code,
};
use crate::lexer::code::python_code::reads_alike;
use crate::lexer::{Src, line_break_at};

/// What the letter before the quote says of the text between the quotes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Prefix {
    /// `f'…'`, whose `{…}` is code.
    Format,
    /// `r'…'`, whose `\` is a character like any other.
    Raw,
    /// `b'…'`, whose `\x…` is a byte.
    Bytes,
}

impl Prefix {
    /// The prefix that `word`, straight before a `'`, is.
    pub(super) fn of(word: &str) -> Option<Self> {
        match word {
            "f" | "F" => Some(Self::Format),
            "r" | "R" => Some(Self::Raw),
            "b" | "B" => Some(Self::Bytes),
            _ => None,
        }
    }
}

/// Where the string whose quote stands at `quote`, after `prefix`, ends, and whether a closing quote
/// ends it. It ends at its line's end at the latest, and the code in an `f'…'` is skipped whole, with
/// the braces and strings in it.
pub(super) fn scan_python_string(bytes: &[u8], quote: usize, prefix: Prefix) -> (usize, bool) {
    if prefix != Prefix::Format {
        return scan_js_string(bytes, quote);
    }
    let mut i = quote + 1;
    while i < bytes.len() && !line_break_at(bytes, i) {
        match bytes[i] {
            b'\\' if i + 1 < bytes.len() && !line_break_at(bytes, i + 1) => i += 2,
            b'\'' => return (i + 1, true),
            // `{{` is a brace of the text.
            b'{' if bytes.get(i + 1) == Some(&b'{') => i += 2,
            b'{' => i = skip_code(bytes, i + 1).0,
            _ => i += 1,
        }
    }
    (i, false)
}

/// The double-quoted Laros string with the value of the Python string whose text between its quotes
/// is `inner`'s, after `prefix`.
pub(super) fn to_laros_string(inner: Src<'_>, prefix: Prefix) -> Result<String, Unconvertible> {
    let mut parts = Vec::new();
    let mut chars = inner.text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        parts.push(match c {
            '\\' if prefix != Prefix::Raw => decode_escape(&mut chars, prefix)?,
            '{' | '}' if prefix == Prefix::Format => {
                if chars.next_if(|&(_, next)| next == c).is_some() {
                    Part::Char(c)
                } else {
                    let code = code_at(inner, at).ok_or(Unconvertible::Interpolation)?;
                    let close = at + 1 + code.len();
                    while chars.next_if(|&(i, _)| i <= close).is_some() {}
                    Part::Interpolation(code)
                }
            }
            c => Part::Char(c),
        });
    }
    Ok(encode(&parts))
}

/// The Laros string with the value of Python's `f"hi {name}"`, whose text between its quotes is
/// `inside`. `None` where it can't be carried over for certain.
pub(crate) fn format_string_in_laros(file: &FilePath, inside: &str) -> Option<String> {
    let inner = Src { file, text: inside };
    to_laros_string(inner, Prefix::Format).ok()
}

/// The code in the `{…}` at byte `at` of `inner`, where Laros [reads it the same way](reads_alike).
fn code_at(inner: Src<'_>, at: usize) -> Option<&str> {
    let (code, _) = inner.text[at..].strip_prefix('{')?.split_once('}')?;
    let src = Src {
        file: inner.file,
        text: code,
    };
    reads_alike(src).then_some(code)
}

/// The part an escape stands for, read after its `\`. One that Python doesn't know keeps its `\`
/// there, and is likely a mistake.
fn decode_escape<'a>(
    chars: &mut Peekable<CharIndices<'_>>,
    prefix: Prefix,
) -> Result<Part<'a>, Unconvertible> {
    let (_, c) = chars.next().ok_or(Unconvertible::Escape)?;
    let escaped = match c {
        '\\' | '\'' | '"' => return Ok(Part::Char(c)),
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'a' => '\u{7}',
        'b' => '\u{8}',
        'f' => '\u{c}',
        'v' => '\u{b}',
        // `\01` is octal.
        '0' if chars.peek().is_none_or(|&(_, d)| !d.is_digit(8)) => '\0',
        'x' if prefix != Prefix::Bytes => {
            char::from_u32(hex_digits(chars, 2)?).ok_or(Unconvertible::Escape)?
        }
        'u' if prefix != Prefix::Bytes => {
            char::from_u32(hex_digits(chars, 4)?).ok_or(Unconvertible::Escape)?
        }
        'U' if prefix != Prefix::Bytes => {
            char::from_u32(hex_digits(chars, 8)?).ok_or(Unconvertible::Escape)?
        }
        _ => return Err(Unconvertible::Escape),
    };
    Ok(Part::Escaped(escaped))
}
