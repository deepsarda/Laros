//! Code-mode scanning loop and identifier / bad-string recovery helpers.

use std::ops::Range;

use laros_diagnostics::{
    Arg, Diagnostic, Message, NoteId,
    messages::{S005, S006, S021, S037, S043, S044, S045, S187},
};
use logos::Logos;
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::address::{Place, address_end, address_in_code};
use crate::lexer::code::backticks;
use crate::lexer::code::joined_names::{self, JOINT, joins_names};
use crate::lexer::code::js_string::{self, Unconvertible};
use crate::lexer::code::python_string::{self, Prefix};
use crate::lexer::code::tagging_value::value_before;
use crate::lexer::code::{CodeToken, map_simple_code_token};
use crate::lexer::hole::{Around, wrong_sign};
use crate::lexer::name::{NameChars, scan_name};
use crate::lexer::{
    Lexed, Piece, Src, Token, number, scan_nested_comment, scan_refused_block_comment,
    scan_refused_line_comment, ts, unexpected_char_error,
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
                errors.push(src.error(S005 {}, offset, offset + raw_len));
                offset += raw_len;
            }
            Ok(CodeToken::RefusedLineComment) => {
                let (len, err) = scan_refused_line_comment(src, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                errors.push(err);
                offset += len;
            }
            Ok(CodeToken::RefusedBlockComment) => {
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

            // --- Non-trivia tokens ---
            Ok(CodeToken::Name) if joined_names::is_namespace_of_type(text, offset + raw_len) => {
                let end = offset + raw_len + JOINT.len();
                trivia.push(Piece {
                    kind: SyntaxKind::ERROR_CHAR,
                    len: ts(end - offset),
                });
                errors.push(joined_names::error_of_namespace(src, offset, end));
                offset = end;
            }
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

                if text.as_bytes().get(offset + raw_len) == Some(&b'\'')
                    && let Some(prefix) = Prefix::of(raw_str)
                {
                    let (len, err) = scan_prefixed_string(src, offset, prefix);
                    errors.push(err);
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
                errors.extend(joined_names::error_of(src, offset));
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
            Ok(CodeToken::SingleQuote) => {
                let (len, found) = scan_single_quoted_string(src, offset);
                errors.extend(found);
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
            Ok(CodeToken::Backtick) => {
                let (len, err) = scan_backtick_string(src, offset);
                errors.push(err);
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

                if let Some((len, found)) = scan_typographic_string(src, offset) {
                    errors.extend(found);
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

                // Unexpected character skipped as `ERROR_CHAR` trivia.
                let ch_len = first_ch.len_utf8();
                trivia.push(Piece {
                    kind: SyntaxKind::ERROR_CHAR,
                    len: ts(ch_len),
                });
                errors.push(unexpected_char_error(
                    src,
                    first_ch,
                    offset,
                    offset + ch_len,
                ));
                offset += ch_len;
            }
        }
    }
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

/// A string in single quotes: its length, and its errors.
fn scan_single_quoted_string(src: Src<'_>, start: usize) -> (usize, Vec<Diagnostic>) {
    let (end, closed) = js_string::scan_js_string(src.text.as_bytes(), start);
    let inner = start + 1..end - usize::from(closed);
    let fixed = closed.then(|| js_string::single_quoted_in_laros(&src.text[inner.clone()]));
    let error = refused_string(src, (start, end), NoteId::SingleQuotes, fixed);
    (end - start, with_signs_left(src, error, inner))
}

/// The errors of a string whose quotes have the `error`, and whose text between them is at `inner`. An
/// edit changes only the quotes, so each `${` that it leaves has an error too, as in double quotes.
fn with_signs_left(src: Src<'_>, error: Diagnostic, inner: Range<usize>) -> Vec<Diagnostic> {
    let has_edit = error.edit.is_some();
    let mut errors = vec![error];
    if has_edit {
        let holes = js_string::closed_holes(&src.text[inner.clone()]);
        let signs = holes
            .into_iter()
            .filter_map(|at| wrong_sign(src, inner.start + at, Around::String));
        errors.extend(signs);
    }
    errors
}

/// A string in backticks, over several lines too: its length, and its one error. A `${` left open at
/// its end is that error, as in any other string (Language specification → Lexical structure →
/// Literals → Strings, rule 5).
fn scan_backtick_string(src: Src<'_>, start: usize) -> (usize, Diagnostic) {
    let (end, closed) = backticks::string_end(src.text, start);
    let range = (start, end);
    if !closed {
        let error = refused_string(src, range, NoteId::Backticks, None);
        return (end - start, error);
    }
    let inner = &src.text[start + 1..end - 1];
    let tagged_by = value_before(src.text, start);
    let error = if let Some(hole) = backticks::hole_left_open(inner) {
        let open = start + 1 + hole;
        let open = (open, open + "${".len());
        let message = S021 {
            open: src.quote(open.0, open.1),
            close: NoteId::CloseHole,
        };
        src.error(message, open.0, open.1)
    } else if inner.contains('\n') {
        backticks::error_over_lines(src, range, tagged_by.is_some())
    } else {
        let fixed = js_string::template_in_laros(inner);
        match tagged_by {
            Some(value) => tagged_by_value(src, range, &value, fixed.ok()),
            None => refused_string(src, range, NoteId::Backticks, Some(fixed)),
        }
    };
    (end - start, error)
}

/// The one error of the string in backticks at `range` that `value` tags, whose advice is a call. In
/// Laros it's the string `fixed`, if its text carries over for certain. It has no edit: a call hands
/// the function its text another way than JavaScript's tag does.
fn tagged_by_value(
    src: Src<'_>,
    (start, end): (usize, usize),
    value: &str,
    fixed: Option<String>,
) -> Diagnostic {
    let string = fixed.unwrap_or_else(|| "\"…\"".to_owned());
    let call = Arg::Text(format!("{value}({string})").into());
    src.error(
        S187 {
            found: src.quote(start, end),
            right: call,
        },
        start,
        end,
    )
}

/// Python's string in single quotes at `start`, with the `prefix` it starts with: its length, and
/// [its one error](refused_string).
fn scan_prefixed_string(src: Src<'_>, start: usize, prefix: Prefix) -> (usize, Diagnostic) {
    let quote = start + 1;
    let (end, closed) = python_string::scan_python_string(src.text.as_bytes(), quote, prefix);
    let fixed = closed.then(|| {
        let inner = Src::of(src.file, &src.text[quote + 1..end - 1]);
        python_string::to_laros_string(inner, prefix)
    });
    let error = refused_string(src, (start, end), NoteId::SingleQuotes, fixed);
    (end - start, error)
}

/// The one error of the string at `range`, in the `quotes` of another language. `fixed` is the
/// string in Laros, if it's closed. `laros fix` writes it in double quotes when its text carries over
/// for certain (`S006`). Otherwise the fix line says what to write by hand: where a string
/// that never closed was meant to end is a guess (`S043`), and some escapes (`S044`) and
/// `${…}` code (`S045`) can't be carried over for certain (Language specification → Lexical
/// structure → Literals → Strings).
fn refused_string(
    src: Src<'_>,
    range: (usize, usize),
    quotes: NoteId,
    fixed: Option<Result<String, Unconvertible>>,
) -> Diagnostic {
    let (start, end) = range;
    let quote = src.quote(start, end);
    let may_have_lines = quotes == NoteId::Backticks;
    let message: Message = match fixed {
        Some(Ok(fixed)) => {
            let message = Message::from(S006 {
                found: quote,
                words: quotes,
                right: &fixed,
            });
            return src.fixable_error(message, range, fixed);
        }
        Some(Err(Unconvertible::Escape)) => S044 {
            found: quote,
            words: quotes,
        }
        .into(),
        Some(Err(Unconvertible::Interpolation)) => S045 {
            found: quote,
            words: quotes,
        }
        .into(),
        None => {
            let or_lines: Arg = if may_have_lines {
                NoteId::OrBetweenTripleQuotes.into()
            } else {
                "".into()
            };
            return src.error(
                S043 {
                    found: quote,
                    words: quotes,
                    or: or_lines,
                },
                start,
                end,
            );
        }
    };
    src.error(message, start, end)
}

/// A string in typographic quotes, like `“c d”`: its length, and its errors. The text between
/// them was pasted with them, so `laros fix` writes both as `"` and keeps it, where it
/// [fits between those](js_string::fits_in_straight_quotes). `None` where the quote at `start` opens no
/// string.
fn scan_typographic_string(src: Src<'_>, start: usize) -> Option<(usize, Vec<Diagnostic>)> {
    let (end, closed) = js_string::scan_typographic_string(src.text, start)?;
    let written = &src.text[start..end];
    let mut inner = written.chars();
    let open = inner.next()?;
    inner.next_back();
    let inner = inner.as_str();
    let inner_at = start + open.len_utf8();
    let message = S037 {
        found: src.quote(start, inner_at),
    };
    let err = if closed && js_string::fits_in_straight_quotes(inner) {
        src.fixable_error(message, (start, end), format!("\"{inner}\""))
    } else {
        src.error(message, start, end)
    };
    let errors = with_signs_left(src, err, inner_at..inner_at + inner.len());
    Some((written.len(), errors))
}
