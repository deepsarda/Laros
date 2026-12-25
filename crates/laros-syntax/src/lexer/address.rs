//! An address without its quotes, like `https://example.com/a`, in code and in CSS (Language
//! specification → Lexical structure → Comments, rule 4). Its `//` starts no comment: read as one, it
//! would take what stands after the address with it, a `)` or a `}` too.

use laros_base::is_invisible_char;
use laros_diagnostics::{Diagnostic, enough_to_show, messages::S183};

use crate::lexer::Src;

/// What follows an address's first name.
const AFTER_NAME: &str = "://";

/// The brackets that come in pairs in an address: the one that opens, and the one that closes.
const BRACKETS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// Where an address without quotes stands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Code,
    /// A `style` block, where a `\` takes the character after it into the address, whatever that
    /// one is.
    Css,
}

/// Whether an address ends before `c`, whatever brackets are open.
fn ends_address(c: char) -> bool {
    matches!(
        c,
        ' ' | ',' | ';' | '<' | '"' | '\'' | '`' | '“' | '”' | '‘' | '’'
    ) || is_invisible_char(c)
}

/// How long the address at the start of `text` is: up to a character that ends it, or to a closing
/// bracket that it didn't open.
fn address_len(text: &str, place: Place) -> usize {
    let mut closes = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if place == Place::Css && c == '\\' {
            chars.next_if(|&(_, escaped)| !matches!(escaped, '\n' | '\r'));
        } else if let Some(&(_, close)) = BRACKETS.iter().find(|&&(open, _)| open == c) {
            closes.push(close);
        } else if BRACKETS.iter().any(|&(_, close)| close == c) {
            if closes.pop() != Some(c) {
                return at;
            }
        } else if ends_address(c) {
            return at;
        }
    }
    text.len()
}

/// Where the address ends whose first name ends at byte `name_end`, if one stands there. With a space
/// or the line's end behind the `://`, as in `x:// note`, there's none.
pub(super) fn address_end(text: &str, name_end: usize, place: Place) -> Option<usize> {
    let rest = text[name_end..].strip_prefix(AFTER_NAME)?;
    if rest.is_empty() || rest.starts_with(|c| c == ' ' || is_invisible_char(c)) {
        return None;
    }
    let rest = rest[..address_len(rest, place)].trim_end_matches(['.', ':']);
    Some(name_end + AFTER_NAME.len() + rest.len())
}

/// The address whose `//` is at byte `slashes`, in the CSS text that starts at byte `from`: where it
/// starts and ends. A property's `:` stands before a `//` too, as in `color://red`, so only a scheme
/// of the web starts one.
pub(super) fn address_around(text: &str, from: usize, slashes: usize) -> Option<(usize, usize)> {
    let name_end = slashes.checked_sub(1)?;
    let before = text.get(from..slashes)?.strip_suffix(':')?;
    let outside = before.trim_end_matches(is_in_name);
    // The first character after a `\` is part of an escape.
    if outside.ends_with('\\') || !matches!(&before[outside.len()..], "http" | "https") {
        return None;
    }
    let end = address_end(text, name_end, Place::Css)?;
    Some((from + outside.len(), end))
}

/// Whether `string`, the text of a `BAD_STRING`, is an address: it has no quotes, and all of it is
/// the string's value.
pub(crate) fn is_address(string: &str) -> bool {
    string.starts_with(starts_name)
        && string
            .trim_start_matches(is_in_name)
            .starts_with(AFTER_NAME)
}

const fn starts_name(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

const fn is_in_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The one error of the address from byte `start` to byte `end`, written as `in_quotes` puts it. It
/// may stand in broken code, so `laros fix` leaves it alone.
fn missing_quotes(
    src: Src<'_>,
    (start, end): (usize, usize),
    in_quotes: impl FnOnce(&str) -> String,
) -> Diagnostic {
    let written = enough_to_show(&src.text[start..end]);
    let message = S183 {
        address: src.quote(start, end),
        right: in_quotes(written),
    };
    src.error(message, start, end)
}

/// The error of an address in code, whose advice is a string. A `${id}` in it is a value, as Laros writes one.
pub(super) fn address_in_code(src: Src<'_>, range: (usize, usize)) -> Diagnostic {
    missing_quotes(src, range, |address| {
        let text = address.replace('\\', "\\\\").replace("${", "@{");
        format!("\"{text}\"")
    })
}

/// The error of an address in a `style` block, whose advice is a `url("…")`.
pub(super) fn address_in_css(src: Src<'_>, range: (usize, usize)) -> Diagnostic {
    missing_quotes(src, range, |address| quoted_url("url(", address))
}

/// `url("address")`: the address without the spaces around it, a `"` in it escaped. Its
/// CSS escapes mean the same between quotes, so they stay as written. A `\` at its end escapes
/// nothing, and there it would escape the closing quote.
pub(super) fn quoted_url(opening: &str, address: &str) -> String {
    let mut out = format!("{opening}\"");
    let mut chars = address.trim().chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                out.push('\\');
                out.push(chars.next().unwrap_or('\\'));
            }
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out.push_str("\")");
    out
}
