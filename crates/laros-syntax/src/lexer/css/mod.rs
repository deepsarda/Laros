//! CSS (`Mode::Css`) and Design-Token (`Mode::DesignToken`) lexers
//! implementing Language specification → Styles; Compiler → 10. The front end → The lexers → Eight
//! modes; Compiler → 10. The front end → The lexers → Strings, and CSS.

mod url;

use laros_diagnostics::Diagnostic;
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::address::{address_around, address_in_css};
use crate::lexer::{Lexed, Piece, Src, Token, scan_nested_comment, scan_refused_comment, ts};

use self::url::{is_unquoted_url_start, scan_unquoted_css_url};

/// Lexes one token inside a `style { ... }` block.
pub(crate) fn lex_css(src: Src<'_>, mut offset: usize) -> Lexed {
    let text = src.text;
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
    let mut break_before = false;
    let bytes = text.as_bytes();

    let (kind, len) = loop {
        let rest = &bytes[offset..];
        let Some(first) = rest.first() else {
            break (SyntaxKind::EOF, 0);
        };
        let (piece, piece_len) = match first {
            b' ' | b'\t' => (SyntaxKind::WHITESPACE, blanks_len(rest)),
            b'\n' => {
                break_before = true;
                (SyntaxKind::NEWLINE, 1)
            }
            b'\r' if rest.get(1) == Some(&b'\n') => {
                break_before = true;
                (SyntaxKind::NEWLINE, 2)
            }
            b'<' if rest.starts_with(b"<!--") => {
                let (len, has_newline, error) = scan_nested_comment(src, offset);
                break_before |= has_newline;
                errors.extend(error);
                (SyntaxKind::COMMENT, len)
            }
            b'-' if rest.starts_with(b"-->") => {
                errors.push(src.stray_comment_end(offset));
                (SyntaxKind::COMMENT, 3)
            }
            b'/' if matches!(rest.get(1), Some(b'/' | b'*')) => {
                let (len, has_newline, error) = scan_refused_comment(src, offset);
                break_before |= has_newline;
                errors.push(error);
                (SyntaxKind::COMMENT, len)
            }
            _ => break scan_css_token(src, offset, &mut errors),
        };
        trivia.push(Piece {
            kind: piece,
            len: ts(piece_len),
        });
        offset += piece_len;
    };

    Lexed {
        trivia,
        token: Token {
            kind,
            len: ts(len),
            break_before,
        },
        errors,
    }
}

/// Scans the token of CSS at byte `start`, where neither a blank nor a comment stands: its kind and its length. Its
/// error goes into `errors`.
fn scan_css_token(
    src: Src<'_>,
    start: usize,
    errors: &mut SmallVec<[Diagnostic; 1]>,
) -> (SyntaxKind, usize) {
    let text = src.text;
    let bytes = text.as_bytes();
    match bytes[start] {
        b'{' => return (SyntaxKind::CSS_L_BRACE, 1),
        b'}' => return (SyntaxKind::CSS_R_BRACE, 1),
        b'"' | b'\'' => return (SyntaxKind::CSS_STRING, scan_css_string(bytes, start)),
        _ if is_unquoted_url_start(text, start) => {
            let (kind, len, error) = scan_unquoted_css_url(src, start);
            errors.extend(error);
            return (kind, len);
        }
        _ => {}
    }

    // Ordinary CSS text goes up to braces, strings, comments, whitespace/newlines, or an unquoted
    // `url(`. An escaped one of those is text: `.md\{x\}`. An address without its quotes is a token
    // of its own.
    let mut end = start;
    while end < bytes.len() {
        if let Some(escape) = css_escape_len(text, end) {
            end += escape;
            continue;
        }
        if bytes[end..].starts_with(b"//")
            && let Some((address, address_end)) = address_around(text, start, end)
        {
            if address > start {
                end = address;
                break;
            }
            errors.push(address_in_css(src, (start, address_end)));
            return (SyntaxKind::CSS_BAD_URL, address_end - start);
        }
        if matches!(
            bytes[end],
            b'{' | b'}' | b'"' | b'\'' | b' ' | b'\t' | b'\n' | b'\r'
        ) || bytes[end..].starts_with(b"<!--")
            || bytes[end..].starts_with(b"-->")
            || bytes[end..].starts_with(b"//")
            || bytes[end..].starts_with(b"/*")
            || (end > start && is_unquoted_url_start(text, end))
        {
            break;
        }
        end += 1;
    }
    // Guarantee forward progress even on stray `\r` not followed by `\n`.
    (SyntaxKind::CSS_TEXT, (end - start).max(1))
}

/// How many spaces and tabs `bytes` starts with.
fn blanks_len(bytes: &[u8]) -> usize {
    let blanks = bytes.iter().take_while(|byte| matches!(byte, b' ' | b'\t'));
    blanks.count()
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
    let mut break_before = false;
    let bytes = text.as_bytes();

    let (kind, len) = loop {
        let rest = &bytes[offset..];
        let (piece, piece_len) = match rest.first() {
            // The value stands on its line, so a line break in a comment before it ends the line too.
            _ if break_before => break (SyntaxKind::EOF, 0),
            None | Some(b'\n' | b'\r' | b';' | b'}') => break (SyntaxKind::EOF, 0),
            Some(b' ' | b'\t') => (SyntaxKind::WHITESPACE, blanks_len(rest)),
            Some(b'<') if rest.starts_with(b"<!--") => {
                let (len, has_newline, error) = scan_nested_comment(src, offset);
                break_before = has_newline;
                errors.extend(error);
                (SyntaxKind::COMMENT, len)
            }
            Some(_) => break (SyntaxKind::DESIGN_TOKEN_VALUE, design_token_len(rest)),
        };
        trivia.push(Piece {
            kind: piece,
            len: ts(piece_len),
        });
        offset += piece_len;
    };

    Lexed {
        trivia,
        token: Token {
            kind,
            len: ts(len),
            break_before,
        },
        errors,
    }
}

/// How long the design-token value is that `bytes` starts with, without the blanks behind it: up to the end of
/// its line, or, outside of its parentheses, to a `;`, a `}` or a comment.
fn design_token_len(bytes: &[u8]) -> usize {
    let mut depth = 0_usize;
    let mut end = 0;
    for (at, byte) in bytes.iter().enumerate() {
        match byte {
            b'\n' | b'\r' => break,
            b';' | b'}' if depth == 0 => break,
            b'<' if depth == 0 && bytes[at..].starts_with(b"<!--") => break,
            b' ' | b'\t' => continue,
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        end = at + 1;
    }
    end
}
