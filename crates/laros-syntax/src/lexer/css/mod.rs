//! CSS (`Mode::Css`) and Design-Token (`Mode::DesignToken`) lexers
//! implementing Language specification → Styles; Compiler → 10. The front end → The lexers → Eight
//! modes; Compiler → 10. The front end → The lexers → Strings, and CSS.

mod url;

use laros_diagnostics::{Diagnostic, messages::S005};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::address::{address_around, address_in_css};
use crate::lexer::{
    Lexed, Piece, Src, Token, scan_nested_comment, scan_refused_block_comment,
    scan_refused_line_comment, ts,
};

use self::url::{is_unquoted_url_start, scan_unquoted_css_url};

/// Lexes one token inside a `style { ... }` block.
pub(crate) fn lex_css(src: Src<'_>, mut offset: usize) -> Lexed {
    let text = src.text;
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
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
                let (len, has_nl, err) = scan_nested_comment(src, offset);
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
                errors.push(src.error(S005 {}, offset, offset + 3));
                offset += 3;
            }
            b'/' if bytes[offset..].starts_with(b"//") => {
                let (len, err) = scan_refused_line_comment(src, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                errors.push(err);
                offset += len;
            }
            b'/' if bytes[offset..].starts_with(b"/*") => {
                let (len, has_nl, err) = scan_refused_block_comment(src, offset);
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
                let (kind, len, err) = scan_unquoted_css_url(src, offset);
                if let Some(e) = err {
                    errors.push(e);
                }
                return Lexed {
                    trivia,
                    token: Token {
                        kind,
                        len: ts(len),
                        break_before,
                    },
                    errors,
                };
            }

            // Consume ordinary CSS text up to braces, strings, comments, whitespace/newlines,
            // or an unquoted `url(`. An escaped one of those is text: `.md\{x\}`. An address
            // without its quotes is a token of its own.
            let start = offset;
            while offset < bytes.len() {
                if let Some(escape) = css_escape_len(text, offset) {
                    offset += escape;
                    continue;
                }
                if bytes[offset..].starts_with(b"//")
                    && let Some((address, end)) = address_around(text, start, offset)
                {
                    if address > start {
                        offset = address;
                        break;
                    }
                    errors.push(address_in_css(src, (start, end)));
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::CSS_BAD_URL,
                            len: ts(end - start),
                            break_before,
                        },
                        errors,
                    };
                }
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

/// How long the escape at `offset`, outside a string, is: a `\` and the character after it, which
/// is part of a name whatever it is (`.w-1\/2`, `.\[\'a\'\]`). `None` when none stands there: a `\`
/// before a line break escapes nothing outside a string.
fn css_escape_len(text: &str, offset: usize) -> Option<usize> {
    if text.as_bytes()[offset] != b'\\' {
        return None;
    }
    let escaped = text[offset + 1..].chars().next()?;
    (!matches!(escaped, '\n' | '\r')).then(|| 1 + escaped.len_utf8())
}

fn scan_css_string(bytes: &[u8], start: usize) -> usize {
    let delim = bytes[start];
    let mut i = start + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'\r' && bytes.get(i + 2) == Some(&b'\n') {
                i += 3;
            } else {
                i += 2;
            }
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

/// Lexes one design-token value after `:` inside `tokens { }` or `theme { }`.
pub(crate) fn lex_design_token(src: Src<'_>, mut offset: usize) -> Lexed {
    let text = src.text;
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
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
                let (len, has_nl, err) = scan_nested_comment(src, offset);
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
