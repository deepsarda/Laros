//! String-mode lexers (`Mode::StringSingle` and `Mode::StringMulti`)
//! implementing Language specification → Lexical structure → Literals → Strings.

use laros_diagnostics::{Arg, Code, Diagnostic, Edit, NoteId};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::hole::{Around, starts_hole, wrong_sign};
use crate::lexer::{Lexed, Src, Token, line_break_at, ts};

/// Lexes one piece of a single-line `"..."` string (after the opening `"`).
///
/// Stops with `EOF` at a line break or end of input (leaving the line break for
/// the parser, which emits `S007` anchored at the opening quote).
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
        let (len, error) = scan_escape(src, offset);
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

/// Scans an escape sequence starting at `\` (`offset`), returning `(byte_len, optional_error)`.
fn scan_escape(src: Src<'_>, offset: usize) -> (usize, Option<Diagnostic>) {
    let text = src.text;
    let bytes = text.as_bytes();
    debug_assert_eq!(bytes[offset], b'\\');
    // `S009`: the escape, and what its backslash stands before.
    let unknown = |len: usize, after: Arg| {
        let escape = src.quote(offset, offset + len);
        let args = [
            Arg::Note(NoteId::NoSuchEscape, [escape.clone()].into()),
            Arg::Note(NoteId::DoubleTheBackslash, [escape, after].into()),
        ];
        src.error(Code::S009, offset, offset + len, args)
    };

    let Some(&next) = bytes.get(offset + 1) else {
        return (1, Some(unknown(1, Arg::Note(NoteId::Nothing, [].into()))));
    };

    if line_break_at(bytes, offset + 1) {
        return (
            1,
            Some(unknown(1, Arg::Note(NoteId::ALineBreak, [].into()))),
        );
    }

    match next {
        b'\\' | b'"' | b'@' | b'{' | b'}' | b'n' | b'r' | b't' | b'0' => (2, None),
        b'$' => (2, Some(escaped_dollar(src, offset))),
        b'u' if bytes.get(offset + 2) == Some(&b'{') => scan_unicode_escape(src, offset),
        _ => {
            let ch = text[offset + 1..].chars().next().expect("valid UTF-8");
            let len = 1 + ch.len_utf8();
            let after = Arg::Note(NoteId::AChar, [src.quote(offset + 1, offset + len)].into());
            (len, Some(unknown(len, after)))
        }
    }
}

/// The error of the `\$` at `offset` (`S009`). JavaScript has it for the text `${`, which has its `\` in front
/// of the braces here. A `$` alone means nothing, so it needs none.
///
/// In a pattern, the `\` may be the pattern's own, and that one is written `\\`. So neither edit is safe:
/// `regex("$5")` never matches.
fn escaped_dollar(src: Src<'_>, offset: usize) -> Diagnostic {
    let escape = r"\$".len();
    let sign = src.at(offset, offset + escape);
    let error = |args: [NoteId; 2]| {
        let args = args.map(|id| Arg::Note(id, [].into()));
        src.error(Code::S009, offset, offset + escape, args)
    };
    let Some(code) = src.text[offset + escape..].strip_prefix('{') else {
        let args = [NoteId::NoBackslashForADollar, NoteId::WriteTheDollarAlone];
        return error(args).with_edit(Edit::unsafe_replace(sign, "$"));
    };
    let error = error([
        NoteId::BackslashInFrontOfTheBraces,
        NoteId::EscapeBothBraces,
    ]);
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

/// Scans a `\u{…}` escape starting at `\` (`offset`): `S008` when it names no character.
fn scan_unicode_escape(src: Src<'_>, offset: usize) -> (usize, Option<Diagnostic>) {
    let text = src.text;
    let bytes = text.as_bytes();
    let hex_start = offset + 3;
    let mut i = hex_start;
    while i < bytes.len() && bytes[i] != b'}' && bytes[i] != b'"' && !line_break_at(bytes, i) {
        i += 1;
    }
    let closed = bytes.get(i) == Some(&b'}');
    let end = if closed { i + 1 } else { i };
    let digits = &text[hex_start..i];

    let fault = if !closed {
        Some(NoteId::EscapeNotClosed)
    } else if digits.is_empty() {
        Some(NoteId::EscapeWithNoDigit)
    } else if digits.len() > 6 {
        Some(NoteId::EscapeTooLong)
    } else if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(NoteId::EscapeNotHex)
    } else {
        let value = u32::from_str_radix(digits, 16).unwrap_or(u32::MAX);
        if value > 0x10_FFFF {
            Some(NoteId::PastHighestCodePoint)
        } else if (0xD800..=0xDFFF).contains(&value) {
            Some(NoteId::Surrogate)
        } else {
            None
        }
    };

    let err = fault.map(|fault| {
        let args = [src.quote(offset, end), Arg::Note(fault, [].into())];
        src.error(Code::S008, offset, end, args)
    });
    (end - offset, err)
}
