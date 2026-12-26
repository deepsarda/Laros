//! String-mode lexers (`Mode::StringSingle` and `Mode::StringMulti`)
//! implementing Language specification → Lexical structure → Literals → Strings.

use laros_diagnostics::{
    Diagnostic, Edit,
    messages::{S008, S009},
};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::hole::{Around, starts_hole, wrong_sign};
use crate::lexer::{Lexed, Src, Token, line_break_at, ts};

/// Lexes one piece of a single-line `"..."` string (after the opening `"`).
///
/// Stops with `EOF` at a line break or end of input (leaving the line break for
/// the parser, which says that the string is left open).
pub(crate) fn lex_string_single(src: Src<'_>, offset: usize) -> Lexed {
    lex_text(src, offset, "\"", SyntaxKind::STRING_CLOSE, line_break_at)
}

/// Lexes one piece of a multi-line `"""..."""` string (after the opening `"""`).
///
/// Stops with `EOF` at end of input (the parser emits `S021` anchored at the opening `"""`).
pub(crate) fn lex_string_multi(src: Src<'_>, offset: usize) -> Lexed {
    let close = SyntaxKind::MULTILINE_STRING_CLOSE;
    lex_text(src, offset, "\"\"\"", close, |_, _| false)
}

/// Lexes one piece of a string that `quote`, a token of kind `close`, ends, or a byte that `ends_at` tells.
fn lex_text(
    src: Src<'_>,
    offset: usize,
    quote: &str,
    close: SyntaxKind,
    ends_at: impl Fn(&[u8], usize) -> bool,
) -> Lexed {
    let bytes = src.text.as_bytes();
    let rest = &bytes[offset..];
    let (kind, len, error) = if rest.is_empty() || ends_at(bytes, offset) {
        (SyntaxKind::EOF, 0, None)
    } else if rest.starts_with(quote.as_bytes()) {
        (close, quote.len(), None)
    } else if starts_hole(rest) {
        let error = wrong_sign(src, offset, Around::String);
        (SyntaxKind::AT_BRACE, "@{".len(), error)
    } else if rest[0] == b'\\' {
        let (len, error) = scan_escape(src, offset, close);
        (SyntaxKind::STRING_ESCAPE, len, error)
    } else {
        let is_end = |&at: &usize| {
            let rest = &bytes[at..];
            rest[0] == b'\\'
                || rest.starts_with(quote.as_bytes())
                || starts_hole(rest)
                || ends_at(bytes, at)
        };
        let end = (offset + 1..bytes.len()).find(is_end);
        let len = end.unwrap_or(bytes.len()) - offset;
        (SyntaxKind::STRING_TEXT, len, None)
    };
    Lexed {
        trivia: SmallVec::new(),
        token: Token {
            kind,
            len: ts(len),
            break_before: false,
        },
        errors: error.into_iter().collect(),
    }
}

/// Scans the escape whose `\` stands at byte `offset`, in a string that a token of kind `close` ends: its length,
/// and its error if it's none of Laros's.
fn scan_escape(src: Src<'_>, offset: usize, close: SyntaxKind) -> (usize, Option<Diagnostic>) {
    let behind = &src.text[offset + 1..];
    let at_line_end = line_break_at(src.text.as_bytes(), offset + 1);
    let Some(letter) = behind.chars().next().filter(|_| !at_line_end) else {
        let sign = (offset, offset + 1);
        return if close == SyntaxKind::STRING_CLOSE {
            let error = src.error(S009::LineEnd {}, sign.0, sign.1);
            (1 + break_in_text(behind), Some(error))
        } else {
            let error = src.error(S009::LineEndInSeveralLines {}, sign.0, sign.1);
            let doubled = Edit::unsafe_replace(src.at(sign.0, sign.1), r"\\");
            (1, Some(error.with_edit(doubled)))
        };
    };
    if let Some((len, error)) = number_without_braces(src, offset) {
        return (len, Some(error));
    }
    let len = 1 + letter.len_utf8();
    let end = offset + len;
    let found = src.quote(offset, end);
    let error = match letter {
        '\\' | '"' | '@' | '{' | '}' | 'n' | 'r' | 't' | '0' => return (len, None),
        'u' if behind.starts_with("u{") => return scan_unicode_escape(src, offset),
        '$' => escaped_dollar(src, offset),
        '\'' | '`' => {
            let letter = letter.to_string();
            let message = S009::OtherQuote {
                found,
                letter: letter.clone(),
            };
            src.fixable_error(message, (offset, end), letter)
        }
        _ => {
            let letter = letter.to_string();
            let doubled = Edit::unsafe_replace(src.at(offset, end), format!(r"\\{letter}"));
            src.error(S009::NoSuchEscape { found, letter }, offset, end)
                .with_edit(doubled)
        }
    };
    (len, Some(error))
}

/// How long the line break is that `behind`, the text after a `\` at a line's end, starts with, if the string goes
/// on below it, as in Python and JavaScript: the next line has a quote in it, or ends in such a `\` too.
fn break_in_text(behind: &str) -> usize {
    let len = if behind.starts_with('\r') { 2 } else { 1 };
    let below = behind.get(len..).and_then(|below| below.lines().next());
    let goes_on = below.is_some_and(|line| line.contains('"') || line.ends_with('\\'));
    if goes_on { len } else { 0 }
}

/// The length and the error of the `\u00e9` at byte `offset`, if one stands there: its number has no braces.
/// JavaScript writes an emoji as two such numbers. Half of one alone is no character.
fn number_without_braces(src: Src<'_>, offset: usize) -> Option<(usize, Diagnostic)> {
    const LEN: usize = r"\u00e9".len();
    let number = |at: usize| {
        let digits = src.text.get(at..at + LEN)?.strip_prefix(r"\u")?;
        let is_number = digits.bytes().all(|digit| digit.is_ascii_hexdigit());
        u16::from_str_radix(digits, 16).ok().filter(|_| is_number)
    };
    let first = number(offset)?;
    let second = number(offset + LEN).filter(|_| char::from_u32(first.into()).is_none());
    let mut chars = char::decode_utf16([Some(first), second].into_iter().flatten());
    let Some(Ok(c)) = chars.next() else {
        let end = offset + LEN;
        let found = src.quote(offset, end);
        return Some((LEN, src.error(S008 { found }, offset, end)));
    };
    let (len, digits) = if second.is_some() {
        (2 * LEN, format!("{:X}", u32::from(c)))
    } else {
        (LEN, src.text[offset + r"\u".len()..offset + LEN].to_owned())
    };
    let right = format!("\\u{{{digits}}}");
    let message = S009::NumberWithoutBraces { digits };
    Some((
        len,
        src.fixable_error(message, (offset, offset + len), right),
    ))
}

/// The error of the `\$` at `offset` (`S009`). JavaScript has it for the text `${`, which has its `\` in front
/// of the braces here. A `$` alone means nothing, so it needs none.
///
/// In a pattern, the `\` may be the pattern's own, and that one is written `\\`. So neither edit is safe:
/// `regex("$5")` never matches.
fn escaped_dollar(src: Src<'_>, offset: usize) -> Diagnostic {
    let escape = r"\$".len();
    let sign = src.at(offset, offset + escape);
    let Some(code) = src.text[offset + escape..].strip_prefix('{') else {
        let error = src.error(S009::DollarSign {}, offset, offset + escape);
        return error.with_edit(Edit::unsafe_replace(sign, "$"));
    };
    let error = src.error(S009::DollarSignAndBrace {}, offset, offset + escape);
    let start = offset + escape + "{".len();
    // Only as far as the next escape, so each place is read once.
    let end = code.find(['}', '{', '"', '\\', '\n']);
    let closed = end.filter(|&end| code[end..].starts_with('}'));
    let (end, right) = closed.map_or_else(
        || (start, r"$\{".to_owned()),
        |len| (start + len + "}".len(), format!(r"$\{{{}\}}", &code[..len])),
    );
    error.with_edit(Edit::unsafe_replace(src.at(offset, end), right))
}

/// Scans the `\u{…}` at byte `offset`: `S008` when it names no character.
fn scan_unicode_escape(src: Src<'_>, offset: usize) -> (usize, Option<Diagnostic>) {
    let start = offset + r"\u{".len();
    let rest = &src.text[start..];
    let len = rest.find(['}', '"', '\r', '\n']).unwrap_or(rest.len());
    let (digits, behind) = rest.split_at(len);
    let end = start + len + usize::from(behind.starts_with('}'));
    let is_number = (1..=6).contains(&len) && digits.bytes().all(|digit| digit.is_ascii_hexdigit());
    let code = u32::from_str_radix(digits, 16).ok().filter(|_| is_number);
    let is_character = end > start + len && code.and_then(char::from_u32).is_some();
    let error = (!is_character).then(|| {
        let found = src.quote(offset, end);
        src.error(S008 { found }, offset, end)
    });
    (end - offset, error)
}
