//! CSS (`Mode::Css`) and Design-Token (`Mode::DesignToken`) lexers
//! implementing `docs/design.md:11302-11360, 28216-28217, 28353-28366`.

use laros_diagnostics::{Arg, Code};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::{
    LexError, Lexed, Piece, Token, range_usize, scan_nested_comment, scan_refused_block_comment,
    scan_refused_line_comment, ts,
};

/// Lexes one token inside a `style { ... }` block.
pub(crate) fn lex_css(text: &str, mut offset: usize) -> Lexed {
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[LexError; 1]> = SmallVec::new();
    let mut break_before = false;
    let bytes = text.as_bytes();

    // Consume CSS trivia: whitespace, newlines, `<!-- -->` comments, and refused JS/CSS comments.
    while offset < bytes.len() {
        match bytes[offset] {
            b' ' | b'\t' => {
                let start = offset;
                while offset < bytes.len() && (bytes[offset] == b' ' || bytes[offset] == b'\t') {
                    offset += 1;
                }
                trivia.push(Piece {
                    kind: SyntaxKind::WHITESPACE,
                    len: ts(offset - start),
                });
            }
            b'\n' => {
                trivia.push(Piece {
                    kind: SyntaxKind::NEWLINE,
                    len: ts(1),
                });
                break_before = true;
                offset += 1;
            }
            b'\r' if bytes.get(offset + 1) == Some(&b'\n') => {
                trivia.push(Piece {
                    kind: SyntaxKind::NEWLINE,
                    len: ts(2),
                });
                break_before = true;
                offset += 2;
            }
            b'<' if bytes[offset..].starts_with(b"<!--") => {
                let (len, has_nl, err) = scan_nested_comment(text, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                if has_nl {
                    break_before = true;
                }
                if let Some(e) = err {
                    errors.push(e);
                }
                offset += len;
            }
            b'-' if bytes[offset..].starts_with(b"-->") => {
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(3),
                });
                errors.push(LexError {
                    code: Code::S005,
                    range: range_usize(offset, offset + 3),
                    args: Box::new([]),
                    safe_replacement: None,
                });
                offset += 3;
            }
            b'/' if bytes[offset..].starts_with(b"//") => {
                let (len, err) = scan_refused_line_comment(text, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                errors.push(err);
                offset += len;
            }
            b'/' if bytes[offset..].starts_with(b"/*") => {
                let (len, has_nl, err) = scan_refused_block_comment(text, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                if has_nl {
                    break_before = true;
                }
                errors.push(err);
                offset += len;
            }
            _ => break,
        }
    }

    if offset >= bytes.len() {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::EOF,
                len: ts(0),
                break_before,
            },
            errors,
        };
    }

    match bytes[offset] {
        b'{' => Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::CSS_L_BRACE,
                len: ts(1),
                break_before,
            },
            errors,
        },
        b'}' => Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::CSS_R_BRACE,
                len: ts(1),
                break_before,
            },
            errors,
        },
        b'"' | b'\'' => {
            let len = scan_css_string(bytes, offset);
            Lexed {
                trivia,
                token: Token {
                    kind: SyntaxKind::CSS_STRING,
                    len: ts(len),
                    break_before,
                },
                errors,
            }
        }
        _ => {
            if is_unquoted_url_start(text, offset) {
                let (len, err) = scan_unquoted_css_url(text, offset);
                if let Some(e) = err {
                    errors.push(e);
                }
                return Lexed {
                    trivia,
                    token: Token {
                        kind: SyntaxKind::CSS_URL,
                        len: ts(len),
                        break_before,
                    },
                    errors,
                };
            }

            // Consume ordinary CSS text up to braces, strings, comments, whitespace/newlines,
            // or an unquoted `url(`.
            let start = offset;
            while offset < bytes.len() {
                if matches!(
                    bytes[offset],
                    b'{' | b'}' | b'"' | b'\'' | b' ' | b'\t' | b'\n' | b'\r'
                ) || bytes[offset..].starts_with(b"<!--")
                    || bytes[offset..].starts_with(b"-->")
                    || bytes[offset..].starts_with(b"//")
                    || bytes[offset..].starts_with(b"/*")
                    || (offset > start && is_unquoted_url_start(text, offset))
                {
                    break;
                }
                offset += 1;
            }
            // Guarantee forward progress even on stray `\r` not followed by `\n`.
            if offset == start {
                offset += 1;
            }
            Lexed {
                trivia,
                token: Token {
                    kind: SyntaxKind::CSS_TEXT,
                    len: ts(offset - start),
                    break_before,
                },
                errors,
            }
        }
    }
}

fn scan_css_string(bytes: &[u8], start: usize) -> usize {
    let delim = bytes[start];
    let mut i = start + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
        } else if bytes[i] == delim {
            i += 1;
            break;
        } else if bytes[i] == b'\n' || bytes[i] == b'\r' {
            // Unescaped newline terminates CSS string so closing `}` isn't swallowed.
            break;
        } else {
            i += 1;
        }
    }
    i - start
}

/// Checks `docs/design.md:28359-28361`:
/// - Case-insensitive `url(` not preceded by a CSS ident char (`[a-zA-Z0-9_-]`)
/// - NOT followed (after optional spaces/tabs) by `"` or `'` (which makes it a CSS function with string).
fn is_unquoted_url_start(text: &str, offset: usize) -> bool {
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

/// Scans an unquoted CSS `url(...)` token per `docs/design.md:28355-28365`.
fn scan_unquoted_css_url(text: &str, start: usize) -> (usize, Option<LexError>) {
    let bytes = text.as_bytes();
    let mut i = start + 4;
    // Skip leading spaces/tabs inside `url(  ...)`.
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }

    let mut seen_inner_space = false;
    let mut invalid_char_reason: Option<&'static str> = None;

    while i < bytes.len() {
        match bytes[i] {
            b'\n' | b'\r' => {
                // Rule 7: line break terminates `url(` with S016 so `}` on next line isn't swallowed.
                let err = LexError {
                    code: Code::S016,
                    range: range_usize(start, i),
                    args: Box::new([
                        Arg::Text(
                            "this url( is never closed, so it ends at the end of its line".into(),
                        ),
                        Arg::Text("Close it with ) on the same line.".into()),
                    ]),
                    safe_replacement: None,
                };
                return (i - start, Some(err));
            }
            b')' => {
                i += 1;
                let err = invalid_char_reason.map(|reason| {
                    let raw = &text[start..i];
                    LexError {
                        code: Code::S016,
                        range: range_usize(start, i),
                        args: Box::new([
                            Arg::Text(
                                format!(
                                    "{raw} holds {reason}, which an address outside quotes can't"
                                )
                                .into(),
                            ),
                            Arg::Text("Put the address in quotes: url(\"...\").".into()),
                        ]),
                        safe_replacement: None,
                    }
                });
                return (i - start, err);
            }
            b'\\' => {
                if seen_inner_space && invalid_char_reason.is_none() {
                    invalid_char_reason = Some("a space");
                }
                if i + 1 < bytes.len() && bytes[i + 1] != b'\n' && bytes[i + 1] != b'\r' {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            b' ' | b'\t' => {
                seen_inner_space = true;
                i += 1;
            }
            b'"' | b'\'' | b'(' => {
                if invalid_char_reason.is_none() {
                    invalid_char_reason = Some(match bytes[i] {
                        b'"' => "a `\"`",
                        b'\'' => "a `'`",
                        _ => "a `(`",
                    });
                }
                i += 1;
            }
            _ => {
                if seen_inner_space && invalid_char_reason.is_none() {
                    invalid_char_reason = Some("a space");
                }
                i += 1;
            }
        }
    }

    // Reached EOF without `)`.
    let err = LexError {
        code: Code::S016,
        range: range_usize(start, i),
        args: Box::new([
            Arg::Text("this url( is never closed".into()),
            Arg::Text("Close it with ) on the same line.".into()),
        ]),
        safe_replacement: None,
    };
    (i - start, Some(err))
}

/// Lexes one design-token value after `:` inside `tokens { }` or `theme { }`.
pub(crate) fn lex_design_token(text: &str, mut offset: usize) -> Lexed {
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[LexError; 1]> = SmallVec::new();
    let bytes = text.as_bytes();

    // Skip spaces/tabs and comments before the value (do not cross newlines).
    while offset < bytes.len() {
        match bytes[offset] {
            b' ' | b'\t' => {
                let start = offset;
                while offset < bytes.len() && (bytes[offset] == b' ' || bytes[offset] == b'\t') {
                    offset += 1;
                }
                trivia.push(Piece {
                    kind: SyntaxKind::WHITESPACE,
                    len: ts(offset - start),
                });
            }
            b'<' if bytes[offset..].starts_with(b"<!--") => {
                let (len, has_nl, err) = scan_nested_comment(text, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                if let Some(e) = err {
                    errors.push(e);
                }
                offset += len;
                if has_nl {
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::EOF,
                            len: ts(0),
                            break_before: true,
                        },
                        errors,
                    };
                }
            }
            _ => break,
        }
    }

    if offset >= bytes.len() || matches!(bytes[offset], b'\n' | b'\r' | b';' | b'}') {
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

    let start = offset;
    let mut paren_depth = 0usize;
    let mut end = start;
    while offset < bytes.len() {
        match bytes[offset] {
            b'\n' | b'\r' => break,
            b';' | b'}' if paren_depth == 0 => break,
            b'<' if paren_depth == 0 && bytes[offset..].starts_with(b"<!--") => break,
            b'(' => {
                paren_depth += 1;
                offset += 1;
                end = offset;
            }
            b')' => {
                paren_depth = paren_depth.saturating_sub(1);
                offset += 1;
                end = offset;
            }
            b' ' | b'\t' => {
                offset += 1;
            }
            _ => {
                offset += 1;
                end = offset;
            }
        }
    }

    Lexed {
        trivia,
        token: Token {
            kind: SyntaxKind::DESIGN_TOKEN_VALUE,
            len: ts(end - start),
            break_before: false,
        },
        errors,
    }
}
