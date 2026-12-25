//! `laros fix`'s conversion of a closed single-quoted or backtick string to the
//! double-quoted Laros string with the same value (Language specification → Lexical structure →
//! Literals → Strings, rule 1).
//!
//! The JavaScript text is decoded by JavaScript's rules, then written again by Laros's:
//! `\'` and `` \` `` become plain quotes, a `"` and a `\` are escaped, a `${` that's text
//! becomes `\${`, and a backtick string's `${…}` stays an interpolation. A conversion is
//! offered only where it's certain to keep the value.

use std::iter::Peekable;
use std::str::CharIndices;

use laros_base::is_invisible_char;

use crate::lexer::line_break_at;

/// Why a closed string has no conversion `laros fix` can make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Unconvertible {
    /// An escape Laros can't say the same way, or JavaScript reads more than one way: a
    /// legacy octal escape, a malformed `\x` or `\u`, or a surrogate left on its own.
    Escape,
    /// A backtick string's `${…}` whose code holds a quote, a brace or a backslash, or is never
    /// closed, or the `{…}` of Python's `f'…'` whose code Laros may read another way: its code needs
    /// rewriting by hand.
    Interpolation,
}

/// One part of a string's value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part<'a> {
    /// A character, written as itself or with an escape whose form Laros keeps (`\\`,
    /// `\"`, `\'`, `` \` ``, `\$`).
    Char(char),
    /// A character written as an escape that names it: `\n`, `\t`, `\x41`, `\u{1F600}`, ….
    Escaped(char),
    /// A backtick string's `${…}`, or Python's `{…}`: its code as written.
    Interpolation(&'a str),
}

/// Where the JavaScript string whose quote stands at `start` ends, and whether a closing
/// quote ends it. It ends at its line's end at the latest (Language specification → Lexical
/// structure → Literals → Strings): [`backticks`](super::backticks) reads on. In a backtick string, a
/// `${…}` is skipped whole, with the braces and strings its code holds, so a backtick inside it
/// doesn't end the string.
pub(super) fn scan_js_string(bytes: &[u8], start: usize) -> (usize, bool) {
    laros_base::maybe_grow(|| {
        let delim = bytes[start];
        let mut i = start + 1;
        while i < bytes.len() && !line_break_at(bytes, i) {
            match bytes[i] {
                // An escape takes the character after it, but never a line break.
                b'\\' if i + 1 < bytes.len() && !line_break_at(bytes, i + 1) => i += 2,
                b if b == delim => return (i + 1, true),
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
/// and a `${…}` in it is skipped whole. `None` where the quote opens none: a `’` or a `”` straight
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
        if bytes[at..].starts_with(b"${") {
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

/// Whether `inner`, the text between two typographic quotes, may stand between straight ones as it is:
/// no `"` ends the string early, no `\` takes the quote that ends it, and no typographic quote is left in
/// the code of a `${…}`, where it's a mistake of its own. With a comment in that code, nothing tells for
/// certain where the code ends: a comment may hold a `}`.
pub(super) fn fits_in_straight_quotes(inner: &str) -> bool {
    let mut rest = inner;
    while let Some(at) = rest.find(['"', '\\', '$']) {
        let after = &rest[at + 1..];
        rest = if rest[at..].starts_with('"') {
            return false;
        } else if rest[at..].starts_with('\\') {
            let mut after = after.chars();
            if after.next().is_none() {
                return false;
            }
            after.as_str()
        } else if let Some(code) = after.strip_prefix('{') {
            let (end, closed) = skip_code(code.as_bytes(), 0);
            let (code, after) = code.split_at(end);
            let has_comment = ["<!--", "/*", "//"].iter().any(|open| code.contains(open));
            if !closed || has_comment || code.contains(['"', '“', '”', '‘', '’']) {
                return false;
            }
            after
        } else {
            after
        };
    }
    true
}

/// `string`, a whole refused string, from its opening quote on: without the letter that Python has
/// before one, as in `f'hi {name}'`.
pub(crate) fn from_its_quote(string: &str) -> &str {
    string.trim_start_matches(|c: char| c.is_ascii_alphabetic())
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

/// The double-quoted Laros string with the value of the JavaScript string whose text
/// between its quotes is `inner`: single-quoted, or a backtick string when `template`.
pub(super) fn to_laros_string(inner: &str, template: bool) -> Result<String, Unconvertible> {
    let parts = decode(inner, template)?;
    Ok(encode(&parts))
}

fn decode(inner: &str, template: bool) -> Result<Vec<Part<'_>>, Unconvertible> {
    let mut parts = Vec::new();
    let mut chars = inner.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => parts.push(decode_escape(&mut chars)?),
            '$' if template && chars.peek().is_some_and(|&(_, next)| next == '{') => {
                let code_start = at + 2;
                let code_len = inner[code_start..]
                    .find('}')
                    .ok_or(Unconvertible::Interpolation)?;
                let code = &inner[code_start..code_start + code_len];
                if is_code_to_rewrite(code) {
                    return Err(Unconvertible::Interpolation);
                }
                parts.push(Part::Interpolation(code));
                let close = code_start + code_len;
                while chars.next_if(|&(i, _)| i <= close).is_some() {}
            }
            c => parts.push(Part::Char(c)),
        }
    }
    Ok(parts)
}

/// Whether the `code` of a backtick string's `${…}` may not be Laros code as it's written.
pub(super) fn is_code_to_rewrite(code: &str) -> bool {
    code.trim().is_empty() || code.contains(['{', '\'', '"', '`', '\\'])
}

/// The part an escape stands for, read after its `\`.
fn decode_escape<'a>(chars: &mut Peekable<CharIndices<'_>>) -> Result<Part<'a>, Unconvertible> {
    let (_, c) = chars.next().ok_or(Unconvertible::Escape)?;
    let escaped = match c {
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'b' => '\u{8}',
        'f' => '\u{c}',
        'v' => '\u{b}',
        // `\0` before a digit is a legacy octal escape.
        '0' if chars.peek().is_some_and(|&(_, d)| d.is_ascii_digit()) => {
            return Err(Unconvertible::Escape);
        }
        '0' => '\0',
        '1'..='9' => return Err(Unconvertible::Escape),
        'x' => char::from_u32(hex_digits(chars, 2)?).ok_or(Unconvertible::Escape)?,
        'u' => decode_unicode_escape(chars)?,
        // A `\` before a line separator joins lines in JavaScript: there's no such text.
        '\u{2028}' | '\u{2029}' => return Err(Unconvertible::Escape),
        // `\\`, `\'`, `\"`, `` \` ``, `\$`, and any other character: itself.
        other => return Ok(Part::Char(other)),
    };
    Ok(Part::Escaped(escaped))
}

/// `\u{…}`, or `\uXXXX` with a surrogate pair written as two such escapes, after `\u`.
fn decode_unicode_escape(chars: &mut Peekable<CharIndices<'_>>) -> Result<char, Unconvertible> {
    if chars.next_if(|&(_, c)| c == '{').is_some() {
        let mut value = 0u32;
        let mut digits = 0usize;
        while let Some((_, c)) = chars.next_if(|&(_, c)| c != '}') {
            let digit = c.to_digit(16).ok_or(Unconvertible::Escape)?;
            value = value.saturating_mul(16).saturating_add(digit);
            digits += 1;
        }
        if digits == 0 || chars.next().is_none() {
            return Err(Unconvertible::Escape);
        }
        // `char::from_u32` refuses a surrogate and anything past `10FFFF`.
        return char::from_u32(value).ok_or(Unconvertible::Escape);
    }
    let unit = hex_digits(chars, 4)?;
    if !(0xD800..=0xDBFF).contains(&unit) {
        return char::from_u32(unit).ok_or(Unconvertible::Escape);
    }
    // A high surrogate counts only with the low one written straight after it.
    if chars.next_if(|&(_, c)| c == '\\').is_none() || chars.next_if(|&(_, c)| c == 'u').is_none() {
        return Err(Unconvertible::Escape);
    }
    let low = hex_digits(chars, 4)?;
    if !(0xDC00..=0xDFFF).contains(&low) {
        return Err(Unconvertible::Escape);
    }
    char::from_u32(0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00)).ok_or(Unconvertible::Escape)
}

/// Exactly `count` hex digits, as a number.
pub(super) fn hex_digits(
    chars: &mut Peekable<CharIndices<'_>>,
    count: usize,
) -> Result<u32, Unconvertible> {
    let mut value = 0u32;
    for _ in 0..count {
        let (_, c) = chars.next().ok_or(Unconvertible::Escape)?;
        let digit = c.to_digit(16).ok_or(Unconvertible::Escape)?;
        value = value.saturating_mul(16).saturating_add(digit);
    }
    Ok(value)
}

/// Writes the parts as a Laros string. A character that was written as an escape that names it
/// stays an escape (`\x41` becomes `\u{41}`), so nothing invisible appears.
pub(super) fn encode(parts: &[Part<'_>]) -> String {
    let mut out = String::from("\"");
    for (index, part) in parts.iter().enumerate() {
        match *part {
            Part::Interpolation(code) => {
                out.push_str("${");
                out.push_str(code);
                out.push('}');
            }
            Part::Char(c) | Part::Escaped(c) => match c {
                '\\' => out.push_str("\\\\"),
                '"' => out.push_str("\\\""),
                // `${` that's text: only a `{` written as itself follows the `$` there.
                '$' if parts.get(index + 1) == Some(&Part::Char('{')) => out.push_str("\\$"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' if matches!(part, Part::Escaped(_)) => out.push_str("\\t"),
                '\0' => out.push_str("\\0"),
                '$' => out.push('$'),
                c if matches!(part, Part::Escaped(_)) => {
                    out.push_str(&format!("\\u{{{:X}}}", u32::from(c)));
                }
                c => out.push(c),
            },
        }
    }
    out.push('"');
    out
}
