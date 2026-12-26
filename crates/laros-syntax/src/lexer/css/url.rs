//! Unquoted CSS `url(…)` tokens (Language specification → Styles → Syntax, rule 7).

use laros_diagnostics::{
    Arg, Diagnostic, Edit, NoteId, enough_to_show,
    messages::{S021, S060, S185},
};

use crate::SyntaxKind;
use crate::lexer::Src;
use crate::lexer::address::quoted_url;

/// How long `url(` is, in any letter case.
const OPENING_LEN: usize = "url(".len();

/// How many `(` an address may have open where the `)` around it is still looked for. On a line of
/// many a `url(a(b)` that no `)` closes, each would be read to the line's end otherwise.
const MOST_OPEN: usize = 64;

/// Checks Compiler → 10. The front end → The lexers → Strings, and CSS:
/// - Case-insensitive `url(` not preceded by a CSS ident char (`[a-zA-Z0-9_-]`)
/// - NOT followed (after optional spaces/tabs) by `"` or `'` (which makes it a CSS function with
///   string).
pub(super) fn is_unquoted_url_start(text: &str, offset: usize) -> bool {
    let bytes = text.as_bytes();
    if offset > 0 {
        let prev = bytes[offset - 1];
        if prev.is_ascii_alphanumeric() || prev == b'_' || prev == b'-' {
            return false;
        }
    }
    if bytes.len() - offset < 4 {
        return false;
    }
    if !bytes[offset..offset + 3].eq_ignore_ascii_case(b"url") || bytes[offset + 3] != b'(' {
        return false;
    }
    let mut j = offset + 4;
    while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
        j += 1;
    }
    !matches!(bytes.get(j), Some(b'"' | b'\''))
}

/// What makes a closed unquoted `url(…)` invalid CSS (Language specification → Styles → Syntax,
/// rule 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UrlFault {
    Space,
    DoubleQuote,
    SingleQuote,
    OpenParen,
}

impl UrlFault {
    /// The fault, as the message names it.
    const fn note(self) -> NoteId {
        match self {
            Self::Space => NoteId::ASpace,
            Self::DoubleQuote => NoteId::ADoubleQuote,
            Self::SingleQuote => NoteId::ASingleQuote,
            Self::OpenParen => NoteId::AnOpenParen,
        }
    }
}

/// The first fault in the address between a closed unquoted `url(` and its `)`,
/// respecting CSS backslash escapes; spaces may only surround the address.
fn unquoted_url_fault(address: &[u8]) -> Option<UrlFault> {
    let mut i = 0usize;
    while i < address.len() && matches!(address[i], b' ' | b'\t') {
        i += 1;
    }
    let mut seen_inner_space = false;
    while i < address.len() {
        match address[i] {
            b' ' | b'\t' => {
                seen_inner_space = true;
                i += 1;
                continue;
            }
            b'"' => return Some(UrlFault::DoubleQuote),
            b'\'' => return Some(UrlFault::SingleQuote),
            b'(' => return Some(UrlFault::OpenParen),
            _ if seen_inner_space => return Some(UrlFault::Space),
            b'\\' if i + 1 < address.len() && !matches!(address[i + 1], b'\n' | b'\r') => i += 2,
            _ => i += 1,
        }
    }
    None
}

/// Scans an unquoted CSS `url(…)` token (Language specification → Styles → Syntax, rule 7):
/// `CSS_URL`, `CSS_BAD_URL` for one that closes holding a fault, or `CSS_UNCLOSED_URL` for one
/// that reaches its line's end (or the file's) with no `)` and ends there.
///
/// **One with a fault is all of the address as it was meant**, up to the `)` that closes the `url(`,
/// where CSS ends it at the first `)`. An SVG or a `/photo(1) John's.png` in it is no CSS, and read
/// as some, its quotes and braces would break the block. Where no `)` on the line closes the `url(`,
/// the first one ends the token, as in CSS. But the `)` in an attribute of an SVG,
/// `<path transform='rotate(45)'/>`, is no end of an address.
pub(super) fn scan_unquoted_css_url(
    src: Src<'_>,
    start: usize,
) -> (SyntaxKind, usize, Option<Diagnostic>) {
    let text = src.text;
    let bytes = text.as_bytes();
    let from = start + OPENING_LEN;
    let mut i = from;
    let mut open = 0usize;
    let mut has_close = false;

    while i < bytes.len() && (open <= MOST_OPEN || !has_close) {
        match bytes[i] {
            b'\n' | b'\r' => break,
            b'(' => {
                open += 1;
                i += 1;
            }
            b')' if open == 0 => {
                let len = i + 1 - start;
                return match unquoted_url_fault(&bytes[from..i]) {
                    None => (SyntaxKind::CSS_URL, len, None),
                    Some(fault) => {
                        let err = bad_url(src, (start, i + 1), Some(&text[from..i]), fault);
                        (SyntaxKind::CSS_BAD_URL, len, Some(err))
                    }
                };
            }
            b')' => {
                open -= 1;
                has_close = true;
                i += 1;
            }
            b'\\' if i + 1 < bytes.len() && !matches!(bytes[i + 1], b'\n' | b'\r') => i += 2,
            _ => i += 1,
        }
    }

    // A `(` in the address took the `)` that was meant for the `url(`.
    let first_close = has_close.then(|| find_in_address(&text[from..i], &[')']));
    if let Some(close) = first_close.flatten().map(|close| from + close) {
        let (address, end) = match meant_address(text, from, close) {
            Some((address, end)) => (Some(address), end),
            None => (None, close + 1),
        };
        let fault = unquoted_url_fault(&bytes[from..close]).unwrap_or(UrlFault::OpenParen);
        let err = bad_url(src, (start, end), address, fault);
        return (SyntaxKind::CSS_BAD_URL, close + 1 - start, Some(err));
    }

    // No `)` before the line's end: the `url(` ends there, so the block's `}` on a later
    // line is never swallowed.
    let i = i + text[i..].find(['\n', '\r']).unwrap_or(text.len() - i);
    let (opening, rest) = text[start..i].split_at(OPENING_LEN);
    let address = unclosed_address(rest);
    let err = reads_property(src, (start, i), address).unwrap_or_else(|| {
        let address_end = start + OPENING_LEN + address.len();
        let closed = closed_url(opening, address);
        src.error(S021::AddressInAStyle {}, start, start + OPENING_LEN)
            .with_edit(Edit::safe_replace(src.at(start, address_end), closed))
    });
    (SyntaxKind::CSS_UNCLOSED_URL, i - start, Some(err))
}

/// The one error of the closed `url(…)` over `range`, whose `address` holds `fault`. It has no
/// `address` where that's longer than a message shows.
fn bad_url(
    src: Src<'_>,
    range: (usize, usize),
    address: Option<&str>,
    fault: UrlFault,
) -> Diagnostic {
    let (start, end) = range;
    let from = start + OPENING_LEN;
    let written = address.unwrap_or(&src.text[from..end]);
    if let Some(error) = reads_property(src, range, written) {
        return error;
    }
    let shown = address.map_or("…", enough_to_show);
    let message = S060 {
        address: src.quote(start, end),
        what: Arg::Note(fault.note(), [].into()),
        right: quoted_url(&src.text[start..from], shown),
    };
    src.error(message, start, end)
}

/// The address from byte `from` as it was meant, where one `)` is missing on its line and the first
/// stands at byte `close`, and where the text of the mistake ends. It goes on to a space or to what
/// ends its declaration, and a `)` there is the one around it: `url(a(b);`, but `url(photo(1).png;`.
/// `None` when that's further than a message shows: a text may have a `url(` every few letters, so
/// none looks far.
fn meant_address(text: &str, from: usize, close: usize) -> Option<(&str, usize)> {
    let rest = &text[close..];
    let seen = enough_to_show(rest);
    let len = seen
        .find([' ', '\t', ',', ';', '}', '\n', '\r'])
        .or_else(|| (seen.len() == rest.len()).then_some(rest.len()))?;
    let end = close + len;
    let address = &text[from..end];
    Some((address.strip_suffix(')').unwrap_or(address), end))
}

/// The error of a `url(` over `range` whose `address` reads a property, as in `url(var(--hero))`. CSS
/// reads none there, with quotes or without, so quotes are no advice for it. `None` for any other.
fn reads_property(src: Src<'_>, range: (usize, usize), address: &str) -> Option<Diagnostic> {
    let property = property_read(address)?;
    let message = S185 {
        found: src.quote(range.0, range.1),
        property,
    };
    Some(src.error(message, range.0, range.1))
}

/// The property that the first `var(--…)` in `address` names.
fn property_read(address: &str) -> Option<&str> {
    const VAR: &str = "var(";
    let is_in_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_') || !c.is_ascii();
    address.match_indices('(').find_map(|(open, _)| {
        let name = open + 1 - VAR.len().min(open + 1);
        let is_var = address
            .get(name..=open)
            .is_some_and(|name| name.eq_ignore_ascii_case(VAR));
        if !is_var || address[..name].ends_with(is_in_name) {
            return None;
        }
        let property = address[open + 1..].trim_start_matches([' ', '\t']);
        let len = property.find(|c| !is_in_name(c)).unwrap_or(property.len());
        (len > 2 && property.starts_with("--")).then(|| &property[..len])
    })
}

/// The address of a `url(` that never closed, in the `rest` of its line. It ends before the first `;` or
/// `}`, which end the declaration or the rule around it: `url(bg.png;` was `url(bg.png);`.
fn unclosed_address(rest: &str) -> &str {
    let end = find_in_address(rest, &[';', '}']);
    &rest[..end.unwrap_or(rest.len())]
}

/// Where the first of `ends` stands in the text of an address, neither escaped nor in an attribute's value,
/// as an SVG has them: `<svg style='a{b:c}'/>`.
fn find_in_address(text: &str, ends: &[char]) -> Option<usize> {
    let is_stop = |c| matches!(c, '\\' | '\'' | '"') || ends.contains(&c);
    let mut at = 0;
    while let Some(next) = text[at..].find(is_stop) {
        at += next;
        let mut after = text[at..].chars();
        let stop = after.next()?;
        if ends.contains(&stop) {
            return Some(at);
        }
        let after = after.as_str();
        let passed = if stop == '\\' {
            after.chars().next().map_or(0, char::len_utf8)
        } else if text[..at].ends_with('=') {
            after.find(stop).map_or(0, |close| close + 1)
        } else {
            0
        };
        at += 1 + passed;
    }
    None
}

/// `address` in a closed `url(…)`, and in quotes if it needs them, so the fix is valid CSS.
fn closed_url(opening: &str, address: &str) -> String {
    if unquoted_url_fault(address.as_bytes()).is_some() {
        quoted_url(opening, address)
    } else {
        format!("{opening}{})", address.trim_end())
    }
}
