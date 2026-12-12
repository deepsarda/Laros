//! String-mode lexers (`Mode::StringSingle` and `Mode::StringMulti`)
//! implementing `docs/design.md:7584-7675`.

use laros_diagnostics::{Arg, Code};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::{LexError, Lexed, Piece, Token, range_usize, ts};

/// Lexes one piece of a single-line `"..."` string (after the opening `"`).
///
/// Stops with `EOF` at a line break or end of input (leaving the line break for
/// the parser, which emits `S007` anchored at the opening quote).
pub(crate) fn lex_string_single(text: &str, offset: usize) -> Lexed {
    let trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[LexError; 1]> = SmallVec::new();
    let bytes = text.as_bytes();

    if offset >= bytes.len() || bytes[offset] == b'\n' || bytes[offset] == b'\r' {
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
        let (len, err) = scan_escape(text, offset);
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
            b'"' | b'\\' | b'\n' | b'\r' => break,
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
pub(crate) fn lex_string_multi(text: &str, offset: usize) -> Lexed {
    let trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[LexError; 1]> = SmallVec::new();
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
        let (len, err) = scan_escape(text, offset);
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
fn scan_escape(text: &str, offset: usize) -> (usize, Option<LexError>) {
    let bytes = text.as_bytes();
    debug_assert_eq!(bytes[offset], b'\\');

    let Some(&next) = bytes.get(offset + 1) else {
        return (
            1,
            Some(LexError {
                code: Code::S009,
                range: range_usize(offset, offset + 1),
                args: Box::new([Arg::Text("\\".into()), Arg::Text("nothing".into())]),
                safe_replacement: None,
            }),
        );
    };

    if next == b'\n' || next == b'\r' {
        return (
            1,
            Some(LexError {
                code: Code::S009,
                range: range_usize(offset, offset + 1),
                args: Box::new([Arg::Text("\\".into()), Arg::Text("a line break".into())]),
                safe_replacement: None,
            }),
        );
    }

    match next {
        b'\\' | b'"' | b'$' | b'n' | b'r' | b't' | b'0' => (2, None),
        b'u' if bytes.get(offset + 2) == Some(&b'{') => scan_unicode_escape(text, offset),
        _ => {
            let ch = text[offset + 1..].chars().next().expect("valid UTF-8");
            let len = 1 + ch.len_utf8();
            let raw = &text[offset..offset + len];
            let err = LexError {
                code: Code::S009,
                range: range_usize(offset, offset + len),
                args: Box::new([Arg::Text(raw.into()), Arg::Text(format!("a {ch}").into())]),
                safe_replacement: None,
            };
            (len, Some(err))
        }
    }
}

fn scan_unicode_escape(text: &str, offset: usize) -> (usize, Option<LexError>) {
    let bytes = text.as_bytes();
    let hex_start = offset + 3;
    let mut i = hex_start;
    while i < bytes.len()
        && bytes[i] != b'}'
        && bytes[i] != b'"'
        && bytes[i] != b'\n'
        && bytes[i] != b'\r'
    {
        i += 1;
    }
    let closed = bytes.get(i) == Some(&b'}');
    let end = if closed { i + 1 } else { i };
    let raw = &text[offset..end];
    let digits = &text[hex_start..i];

    let reason: Option<&str> = if !closed {
        Some("is missing its closing `}`")
    } else if digits.is_empty() {
        Some("has no hex digits")
    } else if digits.len() > 6 {
        Some("has more than six hex digits")
    } else if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some("contains a character that isn't a hex digit")
    } else {
        let value = u32::from_str_radix(digits, 16).unwrap_or(u32::MAX);
        if value > 0x10_FFFF {
            Some("is past 10FFFF, the highest Unicode code point")
        } else if (0xD800..=0xDFFF).contains(&value) {
            Some("is a surrogate, which isn't a character on its own")
        } else {
            None
        }
    };

    let err = reason.map(|msg| LexError {
        code: Code::S008,
        range: range_usize(offset, end),
        args: Box::new([Arg::Text(raw.into()), Arg::Text(msg.into())]),
        safe_replacement: None,
    });
    (end - offset, err)
}
