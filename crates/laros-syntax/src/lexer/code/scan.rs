//! Code-mode scanning loop and identifier / bad-string recovery helpers.

use laros_diagnostics::{
    Diagnostic, Edit, Message, NoteId,
    messages::{S006, S037, S186},
};
use logos::Logos;
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::address::{Place, address_end, address_in_code};
use crate::lexer::code::backticks;
use crate::lexer::code::joined_names::{self, JOINT, joins_names};
use crate::lexer::code::js_string;
use crate::lexer::code::tagging_value::ends_untagged_value;
use crate::lexer::code::{CodeToken, map_simple_code_token};
use crate::lexer::name::{NameChars, scan_name};
use crate::lexer::{
    Lexed, Piece, Src, Token, number, run_of, scan_nested_comment, scan_refused_comment, ts,
    unexpected_char_error,
};

pub(crate) fn lex_code(src: Src<'_>, mut offset: usize) -> Lexed {
    let text = src.text;
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
    let mut break_before = false;

    // Leading UTF-8 BOM at byte 0 is trivia (`BOM`). Anywhere else it's `ERROR_CHAR`.
    if offset == 0 && text.starts_with('\u{feff}') {
        trivia.push(Piece {
            kind: SyntaxKind::BOM,
            len: ts(3),
        });
        offset = 3;
    }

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
        let mut lexer = CodeToken::lexer(slice);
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
        let raw_str = &slice[..raw_len];

        match next {
            Ok(CodeToken::Whitespace) => {
                trivia.push(Piece {
                    kind: SyntaxKind::WHITESPACE,
                    len: ts(raw_len),
                });
                offset += raw_len;
            }
            Ok(CodeToken::Newline) => {
                trivia.push(Piece {
                    kind: SyntaxKind::NEWLINE,
                    len: ts(raw_len),
                });
                break_before = true;
                offset += raw_len;
            }
            Ok(CodeToken::CommentStart) => {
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
            Ok(CodeToken::StrayCommentEnd) => {
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(raw_len),
                });
                errors.push(src.stray_comment_end(offset));
                offset += raw_len;
            }
            _ if starts_refused_comment(text, offset) => {
                let (len, has_nl, err) = scan_refused_comment(src, offset);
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

            // --- Non-trivia tokens ---
            Ok(CodeToken::Name) => {
                // Non-ASCII letters right after an ASCII start (`gr` + `öße`) are the name's.
                if let Some((full_len, Some(error))) =
                    scan_name(src, offset, raw_len, NameChars::Code)
                {
                    errors.push(error);
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::NAME,
                            len: ts(full_len),
                            break_before,
                        },
                        errors,
                    };
                }

                if raw_str == "_" {
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::UNDERSCORE,
                            len: ts(1),
                            break_before,
                        },
                        errors,
                    };
                }

                let kw = SyntaxKind::from_keyword(raw_str);
                if kw == SyntaxKind::NAME
                    && let Some(end) = address_end(text, offset + raw_len, Place::Code)
                {
                    errors.push(address_in_code(src, (offset, end)));
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::BAD_STRING,
                            len: ts(end - offset),
                            break_before,
                        },
                        errors,
                    };
                }
                // Tagged string: identifier directly followed by `"` or `"""` with no whitespace, or by
                // JavaScript's string in backticks, whose one error is then the string's.
                if kw == SyntaxKind::NAME && starts_tagged_string(text, offset + raw_len) {
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::TAGGED_STRING_NAME,
                            len: ts(raw_len),
                            break_before,
                        },
                        errors,
                    };
                }

                return Lexed {
                    trivia,
                    token: Token {
                        kind: kw,
                        len: ts(raw_len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(CodeToken::NumberLike) => {
                let res = number::classify_number(src, raw_str, offset);
                if let Some(e) = res.error {
                    errors.push(e);
                }
                return Lexed {
                    trivia,
                    token: Token {
                        kind: res.kind,
                        len: ts(res.len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(CodeToken::DotDigit) => {
                let res = number::classify_dot_digit(src, raw_str, offset);
                if let Some(e) = res.error {
                    errors.push(e);
                }
                return Lexed {
                    trivia,
                    token: Token {
                        kind: res.kind,
                        len: ts(res.len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(CodeToken::Colon) if joins_names(text, offset) => {
                errors.push(joined_names::error_of(src, offset));
                return Lexed {
                    trivia,
                    token: Token {
                        kind: SyntaxKind::DOT,
                        len: ts(JOINT.len()),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(CodeToken::SingleQuote | CodeToken::Backtick) => {
                let (len, error) = scan_refused_string(src, offset);
                errors.push(error);
                return Lexed {
                    trivia,
                    token: Token {
                        kind: SyntaxKind::BAD_STRING,
                        len: ts(len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(tok) => {
                let Some((kind, maybe_err)) = map_simple_code_token(src, tok, offset, raw_len)
                else {
                    // Each token `map_simple_code_token` leaves to the scanner has its own arm
                    // above; should one ever reach here, it stays in the tree as an error.
                    let first_ch = slice.chars().next().unwrap_or(char::REPLACEMENT_CHARACTER);
                    trivia.push(Piece {
                        kind: SyntaxKind::ERROR_CHAR,
                        len: ts(raw_len),
                    });
                    errors.push(unexpected_char_error(
                        src,
                        first_ch,
                        offset,
                        offset + raw_len,
                    ));
                    offset += raw_len;
                    continue;
                };
                if let Some(e) = maybe_err {
                    errors.push(e);
                }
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
                // A non-ASCII letter starting a name (`über`): the whole word is the name.
                let first_ch = slice.chars().next().expect("non-empty slice");
                if let Some((full_len, error)) = scan_name(src, offset, 0, NameChars::Code) {
                    errors.extend(error);
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::NAME,
                            len: ts(full_len),
                            break_before,
                        },
                        errors,
                    };
                }

                if let Some((len, error)) = scan_typographic_string(src, offset) {
                    errors.push(error);
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::BAD_STRING,
                            len: ts(len),
                            break_before,
                        },
                        errors,
                    };
                }

                // Unexpected characters skipped as `ERROR_CHAR` trivia.
                let len = run_of(slice, first_ch);
                trivia.push(Piece {
                    kind: SyntaxKind::ERROR_CHAR,
                    len: ts(len),
                });
                errors.push(unexpected_char_error(src, first_ch, offset, offset + len));
                offset += len;
            }
        }
    }
}

/// Whether a comment as another language writes one starts at byte `at`: a `//`, a `/*`, or Python's `#`, which
/// has a space and a text behind it, or is the first sign on its line and starts no color.
fn starts_refused_comment(text: &str, at: usize) -> bool {
    let Some(behind) = text[at..].strip_prefix('#') else {
        return text[at..].starts_with("//") || text[at..].starts_with("/*");
    };
    let before = text[..at].trim_end_matches([' ', '\t']);
    let note = behind.lines().next().unwrap_or_default();
    let has_note = note.starts_with([' ', '\t']) && !note.trim().is_empty();
    let after_color = behind.trim_start_matches(|c: char| c.is_ascii_hexdigit());
    let is_color = matches!(behind.len() - after_color.len(), 3 | 4 | 6 | 8);
    has_note || (!is_color && (before.is_empty() || before.ends_with('\n')))
}

/// Whether the string that a name tags starts at byte `at`, right behind it. A backtick that nothing
/// closes may be one too many, so it starts none.
fn starts_tagged_string(text: &str, at: usize) -> bool {
    match text.as_bytes().get(at) {
        Some(b'"') => true,
        Some(b'`') => backticks::string_end(text, at).1,
        _ => false,
    }
}

/// A string in single quotes or in backticks, over several lines too: its length, and its one error. `laros fix`
/// writes it in double quotes where [its text stays the same](js_string::in_laros).
fn scan_refused_string(src: Src<'_>, start: usize) -> (usize, Diagnostic) {
    let in_backticks = src.text[start..].starts_with('`');
    let (end, closed) = if in_backticks {
        backticks::string_end(src.text, start)
    } else {
        js_string::scan_js_string(src.text.as_bytes(), start)
    };
    let inner = &src.text[start + 1..end - usize::from(closed)];
    let mut right = js_string::in_laros(inner, in_backticks).filter(|_| closed);
    let message = if in_backticks && ends_untagged_value(&src.text[..start]) {
        right = right.map(|string| format!("({string})"));
        Message::from(S006::BehindADot {})
    } else if inner.contains('\n') {
        S186 {}.into()
    } else {
        let words = if in_backticks {
            NoteId::Backticks
        } else {
            NoteId::SingleQuotes
        };
        S006::Quotes { words }.into()
    };
    let error = src.error(message, start, end);
    let edit = right.map(|right| Edit::safe_replace(src.at(start, end), right));
    (end - start, Diagnostic { edit, ..error })
}

/// A string in typographic quotes, like `“c d”`: its length, and its error. The text between them was pasted with
/// them. `None` where the quote at `start` opens no string.
fn scan_typographic_string(src: Src<'_>, start: usize) -> Option<(usize, Diagnostic)> {
    let (end, closed) = js_string::scan_typographic_string(src.text, start)?;
    let mut inner = src.text[start..end].chars();
    let open = inner.next()?;
    let message = S037 {
        found: src.quote(start, start + open.len_utf8()),
    };
    let mut error = src.error(message, start, end);
    if closed {
        inner.next_back();
        let right = js_string::in_laros(inner.as_str(), false);
        error.edit = right.map(|right| Edit::safe_replace(src.at(start, end), right));
    }
    Some((end - start, error))
}
