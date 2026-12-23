//! An address without its quotes, like `https://example.com/a`, in code and in CSS (Language
//! specification → Lexical structure → Comments, rule 4). Its `//` starts no comment: read as one, it
//! would take what stands after the address with it, a `)` or a `}` too.

use laros_base::is_invisible_char;
use laros_diagnostics::{Arg, Code, Diagnostic, enough_to_show};

use crate::lexer::Src;

/// What follows an address's first name.
const AFTER_NAME: &str = "://";

/// Where the address ends whose first name ends at byte `name_end`, if one stands there. With a space
/// or the line's end behind the `://`, as in `x:// note`, there's none.
pub(super) fn address_end(text: &str, name_end: usize) -> Option<usize> {
    let rest = text[name_end..].strip_prefix(AFTER_NAME)?;
    let mut closes = Vec::new();
    let mut ends_before = |c: char| {
        match c {
            '(' => closes.push(')'),
            '[' => closes.push(']'),
            '{' => closes.push('}'),
            ')' | ']' | '}' => return closes.pop() != Some(c),
            ' ' | ',' | ';' | '<' | '"' | '\'' | '`' | '“' | '”' | '‘' | '’' => {
                return true;
            }
            _ => return is_invisible_char(c),
        }
        false
    };
    if rest.is_empty() || rest.starts_with(|c| c == ' ' || is_invisible_char(c)) {
        return None;
    }
    let end = rest.find(&mut ends_before).unwrap_or(rest.len());
    let rest = rest[..end].trim_end_matches(['.', ':']);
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
    let end = address_end(text, name_end)?;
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
    let written = enough_to_show(&src.text[start..end]).replace('\\', "\\\\");
    let args = [src.quote(start, end), Arg::Text(in_quotes(&written).into())];
    src.error(Code::S183, start, end, args)
}

/// The error of an address in code, whose advice is a string.
pub(super) fn address_in_code(src: Src<'_>, range: (usize, usize)) -> Diagnostic {
    missing_quotes(src, range, |address| format!("\"{address}\""))
}

/// The error of an address in a `style` block, whose advice is a `url("…")`.
pub(super) fn address_in_css(src: Src<'_>, range: (usize, usize)) -> Diagnostic {
    missing_quotes(src, range, |address| format!("url(\"{address}\")"))
}
