//! Strings in the quotes of another language: where one ends, and how `laros fix` writes it in double quotes
//! (Language specification → Lexical structure → Literals → Strings, rule 1).
//!
//! It writes one only where a few signs tell that its text stays the same. An `@{…}` is a value in whatever
//! quotes, and a `${…}` only in backticks.

use laros_base::is_invisible_char;

use crate::lexer::{line_break_at, starts_hole};

/// Where the JavaScript string whose quote stands at `start` ends, and whether a closing
/// quote ends it. It ends at its line's end at the latest (Language specification → Lexical
/// structure → Literals → Strings): [`backticks`](super::backticks) reads on. In a backtick string, a
/// `${…}` is skipped whole, with the braces and strings its code holds, so a backtick inside it
/// doesn't end the string. A regular expression between slashes is read the same way, and a `/` in its `[ ]`
/// doesn't end it.
pub(super) fn scan_js_string(bytes: &[u8], start: usize) -> (usize, bool) {
    laros_base::maybe_grow(|| {
        let delim = bytes[start];
        let mut i = start + 1;
        let mut in_brackets = false;
        while i < bytes.len() && !line_break_at(bytes, i) {
            match bytes[i] {
                // An escape takes the character after it, but never a line break.
                b'\\' if i + 1 < bytes.len() && !line_break_at(bytes, i + 1) => i += 2,
                b if b == delim && !in_brackets => return (i + 1, true),
                sign @ (b'[' | b']') if delim == b'/' => {
                    in_brackets = sign == b'[';
                    i += 1;
                }
                b'$' if delim == b'`' && bytes.get(i + 1) == Some(&b'{') => {
                    i = skip_code(bytes, i + 2).0;
                }
                _ => i += 1,
            }
        }
        (i, false)
    })
}

/// Past the `}` that closes the code at `start`, which stands in a string's `${…}`, or to its line's
/// end, and whether a `}` closes it.
pub(super) fn skip_code(bytes: &[u8], start: usize) -> (usize, bool) {
    let mut depth = 0usize;
    let mut i = start;
    while i < bytes.len() && !line_break_at(bytes, i) {
        match bytes[i] {
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' if depth == 0 => return (i + 1, true),
            b'}' => {
                depth -= 1;
                i += 1;
            }
            b'\'' | b'"' | b'`' => i = scan_js_string(bytes, i).0,
            _ => i += 1,
        }
    }
    (i, false)
}

/// Where the string that the typographic quote at byte `start` opens ends, and whether a quote ends
/// it: `“c d”`, pasted from a document. It ends at its line's end at the latest, as any string does,
/// and a hole in it is skipped whole. `None` where the quote opens none: a `’` or a `”` straight
/// after a letter, as in `it’s`, or with nothing on its line to close, and any quote after which no
/// text stands, as in `f(a “`.
pub(super) fn scan_typographic_string(text: &str, start: usize) -> Option<(usize, bool)> {
    let bytes = text.as_bytes();
    let open = text[start..].chars().next()?;
    let may_close = match open {
        '“' | '‘' => false,
        '”' | '’' => true,
        _ => return None,
    };
    if may_close && text[..start].ends_with(char::is_alphanumeric) {
        return None;
    }
    let mut at = start + open.len_utf8();
    let mut holds_text = false;
    while at < bytes.len() && !line_break_at(bytes, at) {
        if starts_hole(&bytes[at..]) {
            at = skip_code(bytes, at + 2).0;
            holds_text = true;
            continue;
        }
        let c = text[at..].chars().next()?;
        holds_text |= !c.is_whitespace() && !is_invisible_char(c);
        at += c.len_utf8();
        if closes_refused_string(open, c) {
            return Some((at, true));
        }
    }
    (!may_close && holds_text).then_some((at, false))
}

/// Whether `c` ends a string that starts with `open`, a quote Laros's strings don't use. A
/// typographic one ends at either of its kind, and a double one at a `"` too, as in `“c d"`.
pub(crate) fn closes_refused_string(open: char, c: char) -> bool {
    match open {
        '“' | '”' => matches!(c, '“' | '”' | '"'),
        '‘' | '’' => matches!(c, '‘' | '’'),
        _ => c == open,
    }
}

/// The Laros string with the text of a string in other quotes, whose text between them is `inner`. `None` where
/// that may come out as another text: one over several lines, one with an escape that Laros doesn't have, and
/// one with a hole whose code may not be Laros's.
pub(super) fn in_laros(inner: &str, in_backticks: bool) -> Option<String> {
    let mut out = String::from("\"");
    let mut rest = inner;
    while let Some(at) = rest.find(['"', '\\', '$', '@', '\n']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let is_value = rest.starts_with("@{") || (in_backticks && rest.starts_with("${"));
        let len = if is_value {
            let (code, _) = rest["@{".len()..].split_once('}')?;
            if !is_simple_code(code) {
                return None;
            }
            out.push_str(&format!("@{{{code}}}"));
            "@{}".len() + code.len()
        } else if let Some(escaped) = rest.strip_prefix('\\') {
            let (written, len) = escape_in_laros(escaped)?;
            out.push_str(&written);
            len
        } else {
            match rest.as_bytes()[0] {
                b'\n' => return None,
                b'"' => out.push_str("\\\""),
                sign => out.push(char::from(sign)),
            }
            1
        };
        rest = &rest[len..];
    }
    Some(out + rest + "\"")
}

/// Whether the `code` of a hole reads the same in JavaScript and in Laros: names, numbers, calls and sums.
fn is_simple_code(code: &str) -> bool {
    let is_simple = |c: char| c.is_ascii_alphanumeric() || "_.()[], +-*".contains(c);
    !code.trim().is_empty() && code.chars().all(is_simple)
}

/// The JavaScript escape whose `\` stands before `escaped`, as Laros writes it, and how long it is.
fn escape_in_laros(escaped: &str) -> Option<(String, usize)> {
    let c = escaped.chars().next()?;
    match c {
        'n' | 'r' | 't' | '\\' | '"' => Some((format!("\\{c}"), 2)),
        '\'' | '`' => Some((c.to_string(), 2)),
        'x' => {
            let digits = escaped.get(1..3)?;
            let is_number = digits.bytes().all(|digit| digit.is_ascii_hexdigit());
            is_number.then(|| (format!("\\u{{{}}}", digits.to_uppercase()), 4))
        }
        _ => None,
    }
}
