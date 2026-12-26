//! Unquoted CSS `url(…)` tokens (Language specification → Styles → Syntax, rule 7).

use laros_diagnostics::{
    Diagnostic, Edit,
    messages::{S021, S060, S185},
};

use crate::SyntaxKind;
use crate::lexer::Src;
use crate::lexer::address::quoted_url;

/// How long `url(` is, in any letter case.
const OPENING_LEN: usize = "url(".len();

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

/// Where the first of the characters that `stops` stands in `address`, outside CSS's escapes.
fn find_unescaped(address: &str, stops: impl Fn(char) -> bool) -> Option<usize> {
    let mut chars = address.char_indices();
    while let Some((at, c)) = chars.next() {
        if stops(c) {
            return Some(at);
        }
        if c == '\\' {
            chars.next();
        }
    }
    None
}

/// Scans an unquoted CSS `url(…)` token (Language specification → Styles → Syntax, rule 7):
/// `CSS_URL`, `CSS_BAD_URL` for one that closes and needs quotes, or `CSS_UNCLOSED_URL` for one
/// with no `)` on its line. That ends before the `;` and the `}` at the line's end.
///
/// CSS ends an address at its first `)`. One with a `(` in it, like `/photo(1).png`, was meant to go on to the
/// last `)` of its declaration, so all of that is the one mistake.
pub(super) fn scan_unquoted_css_url(
    src: Src<'_>,
    start: usize,
) -> (SyntaxKind, usize, Option<Diagnostic>) {
    let from = start + OPENING_LEN;
    let line = src.text[from..].lines().next().unwrap_or_default();
    let Some(close) = find_unescaped(line, |c| c == ')') else {
        let address = line.split("<!--").next().unwrap_or_default();
        let address = address.trim_end_matches([' ', '\t', ';', '}']);
        let end = from + address.len();
        let closed = format!("{})", &src.text[start..end]);
        let error = src
            .error(S021::AddressInAStyle {}, start, from)
            .with_edit(Edit::safe_replace(src.at(start, end), closed));
        return (SyntaxKind::CSS_UNCLOSED_URL, end - start, Some(error));
    };
    let blanks = [' ', '\t'];
    let needs_quotes = |c| blanks.contains(&c) || matches!(c, '"' | '\'' | '(');
    if find_unescaped(line[..close].trim_matches(blanks), needs_quotes).is_none() {
        return (SyntaxKind::CSS_URL, OPENING_LEN + close + 1, None);
    }
    let rest = &line[close..];
    let declaration = &rest[..rest.find([';', '}']).unwrap_or(rest.len())];
    let goes_on = line[..close].contains('(');
    let close = close + declaration.rfind(')').filter(|_| goes_on).unwrap_or(0);
    let address = &line[..close];
    let end = from + close + 1;
    let error = if address.contains("var(--") {
        src.error(S185 {}, start, end)
    } else {
        let right = quoted_url(&src.text[start..from], address);
        src.fixable_error(S060 {}, (start, end), right)
    };
    (SyntaxKind::CSS_BAD_URL, end - start, Some(error))
}
