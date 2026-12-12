//! Markup lexers: `Mode::Tag`, `Mode::AttrText`, and `Mode::Content`.

use laros_diagnostics::{Arg, Code};
use logos::Logos;
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::{
    LexError, Lexed, Piece, Token, range_usize, scan_nested_comment, ts, unexpected_char_error,
};

#[derive(Logos, Debug, Clone, Copy, PartialEq, Eq)]
enum TagToken {
    #[regex(r"[ \t]+")]
    Whitespace,
    #[regex(r"\r\n|\n")]
    Newline,
    #[token("<!--")]
    CommentStart,
    #[token("</")]
    LtSlash,
    #[token("/>")]
    SlashGt,
    #[token("<")]
    Lt,
    #[token(">")]
    Gt,
    #[token("=")]
    Eq,
    #[token("\"")]
    Quote,
    #[token("@{")]
    AtBrace,
    // Attribute & tag names: allow `-` and `:` (e.g. `my-widget`, `class:done`, `on:click`, `aria-label`).
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_:-]*")]
    Ident,
}

/// Lexes one token in `Mode::Tag` (`<tag attr="val" class:done=@{x} />`).
pub(crate) fn lex_tag(text: &str, mut offset: usize) -> Lexed {
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[LexError; 1]> = SmallVec::new();
    let mut break_before = false;

    loop {
        if offset >= text.len() {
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

        let slice = &text[offset..];
        let mut lexer = TagToken::lexer(slice);
        let Some(next) = lexer.next() else {
            return Lexed {
                trivia,
                token: Token {
                    kind: SyntaxKind::EOF,
                    len: ts(0),
                    break_before,
                },
                errors,
            };
        };
        let raw_len = lexer.span().end;

        match next {
            Ok(TagToken::Whitespace) => {
                trivia.push(Piece {
                    kind: SyntaxKind::WHITESPACE,
                    len: ts(raw_len),
                });
                offset += raw_len;
            }
            Ok(TagToken::Newline) => {
                trivia.push(Piece {
                    kind: SyntaxKind::NEWLINE,
                    len: ts(raw_len),
                });
                break_before = true;
                offset += raw_len;
            }
            Ok(TagToken::CommentStart) => {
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
            Ok(tok) => {
                let kind = match tok {
                    TagToken::LtSlash => SyntaxKind::LT_SLASH,
                    TagToken::SlashGt => SyntaxKind::SLASH_GT,
                    TagToken::Lt => SyntaxKind::LT,
                    TagToken::Gt => SyntaxKind::GT,
                    TagToken::Eq => SyntaxKind::EQ,
                    TagToken::Quote => SyntaxKind::STRING_OPEN,
                    TagToken::AtBrace => SyntaxKind::AT_BRACE,
                    TagToken::Ident => SyntaxKind::ATTR_NAME,
                    TagToken::Whitespace | TagToken::Newline | TagToken::CommentStart => {
                        unreachable!()
                    }
                };
                return Lexed {
                    trivia,
                    token: Token {
                        kind,
                        len: ts(raw_len),
                        break_before,
                    },
                    errors,
                };
            }
            Err(()) => {
                let ch = slice.chars().next().expect("non-empty slice");
                let ch_len = ch.len_utf8();
                trivia.push(Piece {
                    kind: SyntaxKind::ERROR_CHAR,
                    len: ts(ch_len),
                });
                errors.push(unexpected_char_error(ch, offset, offset + ch_len));
                offset += ch_len;
            }
        }
    }
}

/// Lexes one token in `Mode::AttrText` (inside `"..."` of a tag attribute).
///
/// Only `"` (closing quote) and `@{` switch out; everything else up to EOL is `ATTR_TEXT`.
pub(crate) fn lex_attr_text(text: &str, offset: usize) -> Lexed {
    let trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let errors: SmallVec<[LexError; 1]> = SmallVec::new();

    if offset >= text.len() {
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

    let bytes = text.as_bytes();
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
    if bytes[offset..].starts_with(b"@@") {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::ATTR_TEXT,
                len: ts(2),
                break_before: false,
            },
            errors,
        };
    }
    if bytes[offset..].starts_with(b"@{") {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::AT_BRACE,
                len: ts(2),
                break_before: false,
            },
            errors,
        };
    }
    if bytes[offset] == b'\n' || bytes[offset] == b'\r' {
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

    let mut i = offset;
    while i < bytes.len() {
        if bytes[i] == b'"'
            || bytes[i] == b'\n'
            || bytes[i] == b'\r'
            || bytes[i..].starts_with(b"@@")
            || bytes[i..].starts_with(b"@{")
        {
            break;
        }
        i += 1;
    }

    Lexed {
        trivia,
        token: Token {
            kind: SyntaxKind::ATTR_TEXT,
            len: ts(i - offset),
            break_before: false,
        },
        errors,
    }
}

/// Lexes one token in `Mode::Content` (element children).
///
/// Rules (`docs/design.md:10799-10847, 28214`):
/// - Only `<!-- ... -->` comments are trivia; spaces and newlines are `MARKUP_TEXT`.
/// - At `<` starting a tag (`<name` or `</`), returns `EOF` (len 0) so the parser
///   switches to `Mode::Tag`.
/// - At a stray `<` (neither tag nor comment, e.g. `a < b`), emits `MARKUP_TEXT` with `S015`.
/// - At `@{`, emits `AT_BRACE`.
/// - At `@@`, emits `MARKUP_TEXT` (2 bytes).
/// - At `@if`, `@else`, `@for`, `@match`, `@catch`, emits the control-flow token when
///   followed by its construct (or with `S025` when followed by whitespace + non-construct);
///   otherwise treats `@` as ordinary `MARKUP_TEXT` (e.g. `bob@match.com`).
pub(crate) fn lex_content(text: &str, mut offset: usize) -> Lexed {
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[LexError; 1]> = SmallVec::new();
    let mut break_before = false;

    let bytes = text.as_bytes();

    // Only comments are trivia in Content mode.
    while offset < bytes.len() && bytes[offset..].starts_with(b"<!--") {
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

    // Stop at `<` starting an opening or closing tag so the parser switches to `Mode::Tag`.
    if bytes[offset] == b'<' {
        if starts_tag(bytes, offset) {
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
        // Stray `<` in text (rule 1 of Markup -> Text).
        errors.push(LexError {
            code: Code::S015,
            range: range_usize(offset, offset + 1),
            args: Box::new([]),
            safe_replacement: Some(String::from("&lt;")),
        });
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::MARKUP_TEXT,
                len: ts(1),
                break_before,
            },
            errors,
        };
    }

    if bytes[offset] == b'@' {
        if bytes[offset..].starts_with(b"@{") {
            return Lexed {
                trivia,
                token: Token {
                    kind: SyntaxKind::AT_BRACE,
                    len: ts(2),
                    break_before,
                },
                errors,
            };
        }
        if bytes[offset..].starts_with(b"@@") {
            return Lexed {
                trivia,
                token: Token {
                    kind: SyntaxKind::MARKUP_TEXT,
                    len: ts(2),
                    break_before,
                },
                errors,
            };
        }
        if let Some((kind, kw_len, err)) = check_at_keyword(text, offset) {
            if let Some(e) = err {
                errors.push(e);
            }
            return Lexed {
                trivia,
                token: Token {
                    kind,
                    len: ts(kw_len),
                    break_before,
                },
                errors,
            };
        }
    }

    // Consume plain markup text up to the next `<` or special `@`.
    let start = offset;
    // Always consume at least 1 character if we started on a plain `@` (like `@example.com`).
    if bytes[offset] == b'@' {
        offset += 1;
    }
    while offset < bytes.len() {
        match bytes[offset] {
            b'<' => break,
            b'@' => {
                if bytes[offset..].starts_with(b"@{")
                    || bytes[offset..].starts_with(b"@@")
                    || check_at_keyword(text, offset).is_some()
                {
                    break;
                }
                offset += 1;
            }
            _ => offset += 1,
        }
    }

    Lexed {
        trivia,
        token: Token {
            kind: SyntaxKind::MARKUP_TEXT,
            len: ts(offset - start),
            break_before,
        },
        errors,
    }
}

fn starts_tag(bytes: &[u8], offset: usize) -> bool {
    match bytes.get(offset + 1).copied() {
        Some(b'/') => true,
        Some(b) if b.is_ascii_alphabetic() || b == b'_' => true,
        _ => false,
    }
}

/// Tests whether `@` at `offset` introduces one of the five markup control-flow
/// keywords (`@if`, `@else`, `@for`, `@match`, `@catch`).
///
/// Returns `Some((kind, token_len, optional_typo_error))` or `None` if it is plain text.
fn check_at_keyword(text: &str, offset: usize) -> Option<(SyntaxKind, usize, Option<LexError>)> {
    let rest = &text[offset + 1..];
    let (kw, kind, expect_desc, fix_example): (&str, SyntaxKind, &str, &str) =
        if rest.starts_with("if") {
            (
                "if",
                SyntaxKind::AT_IF,
                "the parentheses around its condition",
                "@if (x) {",
            )
        } else if rest.starts_with("else") {
            (
                "else",
                SyntaxKind::AT_ELSE,
                "a `{` or `if (...)`",
                "@else {",
            )
        } else if rest.starts_with("for") {
            (
                "for",
                SyntaxKind::AT_FOR,
                "the parentheses around its header",
                "@for (T x of xs; key x.id) {",
            )
        } else if rest.starts_with("match") {
            (
                "match",
                SyntaxKind::AT_MATCH,
                "the parentheses around its value",
                "@match (x) {",
            )
        } else if rest.starts_with("catch") {
            (
                "catch",
                SyntaxKind::AT_CATCH,
                "the parentheses around its parameters",
                "@catch (err, ctx) {",
            )
        } else {
            return None;
        };

    let after_kw = &rest[kw.len()..];
    // If immediately followed by identifier char (e.g. `@format`, `@elsewhere`, `@match.com`),
    // it's plain text (not a keyword).
    if let Some(first) = after_kw.as_bytes().first().copied()
        && (first.is_ascii_alphanumeric() || first == b'_' || first == b'.' || first == b'-')
    {
        return None;
    }

    let ws_len = after_kw
        .as_bytes()
        .iter()
        .take_while(|&&b| b == b' ' || b == b'\t')
        .count();
    let after_ws = &after_kw[ws_len..];

    let valid_construct = if kind == SyntaxKind::AT_ELSE {
        if after_ws.starts_with('{') {
            true
        } else if let Some(after_if) = after_ws.strip_prefix("if") {
            let is_ident_boundary = after_if
                .as_bytes()
                .first()
                .is_none_or(|&b| !(b.is_ascii_alphanumeric() || b == b'_'));
            let inner_ws = after_if
                .as_bytes()
                .iter()
                .take_while(|&&b| b == b' ' || b == b'\t')
                .count();
            is_ident_boundary && after_if[inner_ws..].starts_with('(')
        } else {
            false
        }
    } else {
        after_ws.starts_with('(')
    };

    let kw_token_len = 1 + kw.len();
    if valid_construct {
        return Some((kind, kw_token_len, None));
    }

    // Rule 3 of Back to code with @: keyword followed by whitespace and something
    // that isn't its construct is a typo error (`@if x {`), NOT plain text.
    if ws_len > 0
        && !after_ws.is_empty()
        && !after_ws.starts_with('\n')
        && !after_ws.starts_with('\r')
    {
        let line_slice = match after_ws.find(['\n', '\r']) {
            Some(pos) => &after_ws[..pos],
            None => after_ws,
        };
        let preview_tail: String = line_slice.chars().take(24).collect();
        let preview = format!("@{kw}{}{preview_tail}", &after_kw[..ws_len]);
        let err = LexError {
            code: Code::S025,
            range: range_usize(offset, offset + kw_token_len),
            args: Box::new([
                Arg::Text(preview.into()),
                Arg::Text(kw.into()),
                Arg::Text(expect_desc.into()),
                Arg::Text(fix_example.into()),
            ]),
            safe_replacement: None,
        };
        return Some((kind, kw_token_len, Some(err)));
    }

    None
}
