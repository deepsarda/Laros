//! Unquoted CSS `url(…)` tokens (Language specification → Styles → Syntax, rule 7).

use laros_diagnostics::{Arg, Code, Diagnostic, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::lexer::Src;
use crate::lexer::address::{IN_URL, address_len, quoted_url};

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
    let mut i = start + OPENING_LEN;

    while i < bytes.len() {
        match bytes[i] {
            b'\n' | b'\r' => break,
            b')' => {
                let len = i + 1 - start;
                return match unquoted_url_fault(&bytes[start + OPENING_LEN..i]) {
                    None => (SyntaxKind::CSS_URL, len, None),
                    Some(fault) => {
                        let err = bad_url(src, start, i, fault);
                        (SyntaxKind::CSS_BAD_URL, len, Some(err))
                    }
                };
            }
            b'\\' if i + 1 < bytes.len() && !matches!(bytes[i + 1], b'\n' | b'\r') => i += 2,
            _ => i += 1,
        }
    }

    // No `)` before the line's end: the `url(` ends there, so the block's `}` on a later
    // line is never swallowed.
    let (opening, rest) = text[start..i].split_at(OPENING_LEN);
    let address = unclosed_address(rest);
    let err = reads_property(src, (start, i), address).unwrap_or_else(|| {
        let fixed = closed_url(opening, address);
        src.error(Code::S016, start, i, [Arg::Text(fixed.into())])
    });
    (SyntaxKind::CSS_UNCLOSED_URL, i - start, Some(err))
}

/// The one error of the `url(` at byte `start`, whose token ends with the `)` at byte `close` and
/// holds `fault`. It's over the whole address as it was meant, `url(/photo(1).png)`: the rest of it,
/// behind the token, is left over from this mistake.
fn bad_url(src: Src<'_>, start: usize, close: usize, fault: UrlFault) -> Diagnostic {
    let from = start + OPENING_LEN;
    let meant = MeantUrl::at(src.text, from, close);
    let (address, end) = match meant {
        Some(MeantUrl { address_end, end }) => (&src.text[from..address_end], end),
        None => (&src.text[from..close], close + 1),
    };
    if let Some(error) = reads_property(src, (start, end), address) {
        return error;
    }
    let address = if meant.is_some() { address } else { "…" };
    let args = [
        src.quote(start, end),
        Arg::Note(fault.note(), [].into()),
        Arg::Text(quoted_url(&src.text[start..from], address).into()),
    ];
    src.error(Code::S060, start, end, args)
}

/// A `url(…)` as it was meant, where the token ends early, at the first `)` of a `/photo(1).png`.
#[derive(Clone, Copy)]
struct MeantUrl {
    address_end: usize,
    /// Past the `)` around the address, if it has one.
    end: usize,
}

impl MeantUrl {
    /// The one whose address starts at byte `from`, and whose first `)` is at byte `close`. `None`
    /// when it goes on for longer than a message shows: a text may have a `url(` every few letters,
    /// so none looks far.
    fn at(text: &str, from: usize, close: usize) -> Option<Self> {
        let seen = close + enough_to_show(&text[close..]).len();
        let end = from + address_len(&text[from..seen], &IN_URL);
        if text[end..seen].starts_with(')') {
            return Some(Self {
                address_end: end,
                end: end + 1,
            });
        }
        if end == seen && seen < text.len() {
            return None;
        }
        // One `)` is missing on this line. The address ends where its text does, and a `)` there is
        // the one around it: `url(a(b);`, but `url(photo(1).png;`.
        let rest = &text[close..end];
        let rest = &rest[..rest.find([' ', '\t', ',', ';', '}']).unwrap_or(rest.len())];
        let end = close + rest.len();
        Some(Self {
            address_end: end - usize::from(rest.ends_with(')')),
            end,
        })
    }
}

/// The error of a `url(` over `range` whose `address` reads a property, as in `url(var(--hero))`. CSS
/// reads none there, with quotes or without, so quotes are no advice for it. `None` for any other.
fn reads_property(src: Src<'_>, range: (usize, usize), address: &str) -> Option<Diagnostic> {
    let property = property_read(address)?;
    let args = [src.quote(range.0, range.1), Arg::Text(property.into())];
    Some(src.error(Code::S185, range.0, range.1, args))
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

/// The address of a `url(` that never closed, in the `rest` of its line. It ends before the first
/// unescaped `;` or `}`, which end the declaration or the rule around it: `url(bg.png;` was
/// `url(bg.png);`.
fn unclosed_address(rest: &str) -> &str {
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
    &rest[..end]
}

/// `address` in a closed `url(…)`, and in quotes if it needs them, so the fix is valid CSS.
fn closed_url(opening: &str, address: &str) -> String {
    if unquoted_url_fault(address.as_bytes()).is_some() {
        quoted_url(opening, address)
    } else {
        format!("{opening}{})", address.trim_end())
    }
}
