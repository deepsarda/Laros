//! Unquoted CSS `url(…)` tokens (Language specification → Styles → Syntax, rule 7).

use laros_diagnostics::{Arg, Code, Diagnostic, NoteId};

use crate::SyntaxKind;
use crate::lexer::Src;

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
pub(super) fn scan_unquoted_css_url(
    src: Src<'_>,
    start: usize,
) -> (SyntaxKind, usize, Option<Diagnostic>) {
    let text = src.text;
    let bytes = text.as_bytes();
    let mut i = start + 4;

    while i < bytes.len() {
        match bytes[i] {
            b'\n' | b'\r' => break,
            b')' => {
                let address = &text[start + 4..i];
                i += 1;
                let Some(fault) = unquoted_url_fault(address.as_bytes()) else {
                    return (SyntaxKind::CSS_URL, i - start, None);
                };
                let args = [
                    src.quote(start, i),
                    Arg::Note(fault.note(), [].into()),
                    Arg::Text(quoted_url(&text[start..start + 4], address).into()),
                ];
                let err = src.error(Code::S060, start, i, args);
                return (SyntaxKind::CSS_BAD_URL, i - start, Some(err));
            }
            b'\\' if i + 1 < bytes.len() && !matches!(bytes[i + 1], b'\n' | b'\r') => i += 2,
            _ => i += 1,
        }
    }

    // No `)` before the line's end: the `url(` ends there, so the block's `}` on a later
    // line is never swallowed.
    let fixed = closed_url(&text[start..start + 4], &text[start + 4..i]);
    let err = src.error(Code::S016, start, i, [Arg::Text(fixed.into())]);
    (SyntaxKind::CSS_UNCLOSED_URL, i - start, Some(err))
}

/// The `url(` that never closed, closed where its address ends: before the first
/// unescaped `;` or `}`, which end the declaration or the rule around it (`url(bg.png;`
/// was `url(bg.png);`). An address an unquoted `url(` can't hold is quoted as well, so
/// the fix is valid CSS.
fn closed_url(opening: &str, rest: &str) -> String {
    let bytes = rest.as_bytes();
    let mut end = bytes.len();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b';' | b'}' => {
                end = i;
                break;
            }
            b'\\' => i += 2,
            _ => i += 1,
        }
    }
    let address = &rest[..end.min(rest.len())];
    if unquoted_url_fault(address.as_bytes()).is_some() {
        quoted_url(opening, address)
    } else {
        format!("{opening}{})", address.trim_end())
    }
}

/// `url("address")`: the address without the spaces around it, a `"` in it escaped. Its
/// CSS escapes mean the same between quotes, so they stay as written.
fn quoted_url(opening: &str, address: &str) -> String {
    let mut out = format!("{opening}\"");
    let mut chars = address.trim().chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                out.push('\\');
                out.extend(chars.next());
            }
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out.push_str("\")");
    out
}
