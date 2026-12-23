//! String-mode lexers (`Mode::StringSingle` and `Mode::StringMulti`)
//! implementing Language specification → Lexical structure → Literals → Strings.

use laros_diagnostics::{Arg, Code, Diagnostic, NoteId};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::{Lexed, Piece, Src, Token, line_break_at, ts};

/// Lexes one piece of a single-line `"..."` string (after the opening `"`).
///
/// Stops with `EOF` at a line break or end of input (leaving the line break for
/// the parser, which emits `S007` anchored at the opening quote).
pub(crate) fn lex_string_single(src: Src<'_>, offset: usize) -> Lexed {
    let text = src.text;
    let trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
    let bytes = text.as_bytes();

    if offset >= bytes.len() || line_break_at(bytes, offset) {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::EOF,
                len: ts(0),
                break_before: false,
            },
            errors,
        };
    }

    if bytes[offset] == b'"' {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::STRING_CLOSE,
                len: ts(1),
                break_before: false,
            },
            errors,
        };
    }

    if bytes[offset..].starts_with(b"${") {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::DOLLAR_L_BRACE,
                len: ts(2),
                break_before: false,
            },
            errors,
        };
    }

    if bytes[offset] == b'\\' {
        let (len, err) = scan_escape(src, offset);
        if let Some(e) = err {
            errors.push(e);
        }
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::STRING_ESCAPE,
                len: ts(len),
                break_before: false,
            },
            errors,
        };
    }

    let mut i = offset;
    while i < bytes.len() {
        match bytes[i] {
            b'"' | b'\\' | b'\n' => break,
            b'\r' if line_break_at(bytes, i) => break,
            b'$' if bytes[i..].starts_with(b"${") => break,
            _ => i += 1,
        }
    }

    Lexed {
        trivia,
        token: Token {
            kind: SyntaxKind::STRING_TEXT,
            len: ts(i - offset),
            break_before: false,
        },
        errors,
    }
}

/// Lexes one piece of a multi-line `"""..."""` string (after the opening `"""`).
///
/// Stops with `EOF` at end of input (the parser emits `S007` anchored at the opening `"""`).
pub(crate) fn lex_string_multi(src: Src<'_>, offset: usize) -> Lexed {
    let text = src.text;
    let trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
    let bytes = text.as_bytes();

    if offset >= bytes.len() {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::EOF,
                len: ts(0),
                break_before: false,
            },
            errors,
        };
    }

    if bytes[offset..].starts_with(b"\"\"\"") {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::MULTILINE_STRING_CLOSE,
                len: ts(3),
                break_before: false,
            },
            errors,
        };
    }

    if bytes[offset..].starts_with(b"${") {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::DOLLAR_L_BRACE,
                len: ts(2),
                break_before: false,
            },
            errors,
        };
    }

    if bytes[offset] == b'\\' {
        let (len, err) = scan_escape(src, offset);
        if let Some(e) = err {
            errors.push(e);
        }
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::STRING_ESCAPE,
                len: ts(len),
                break_before: false,
            },
            errors,
        };
    }

    let mut i = offset;
    while i < bytes.len() {
        if bytes[i] == b'\\' || bytes[i..].starts_with(b"${") || bytes[i..].starts_with(b"\"\"\"") {
            break;
        }
        i += 1;
    }

    Lexed {
        trivia,
        token: Token {
            kind: SyntaxKind::STRING_TEXT,
            len: ts(i - offset),
            break_before: false,
        },
        errors,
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
        src.error(Code::S009, offset, offset + len, [escape, after])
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
        b'\\' | b'"' | b'$' | b'n' | b'r' | b't' | b'0' => (2, None),
        b'u' if bytes.get(offset + 2) == Some(&b'{') => scan_unicode_escape(src, offset),
        _ => {
            let ch = text[offset + 1..].chars().next().expect("valid UTF-8");
            let len = 1 + ch.len_utf8();
            let after = Arg::Note(NoteId::AChar, [src.quote(offset + 1, offset + len)].into());
            (len, Some(unknown(len, after)))
        }
    }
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
