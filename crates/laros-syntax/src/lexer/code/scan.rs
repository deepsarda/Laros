//! Code-mode scanning loop and identifier / bad-string recovery helpers.

use laros_diagnostics::{
    Diagnostic, Edit, Message, NoteId,
    messages::{S006, S037, S186},
    words,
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
use crate::lexer::name::{NameChars, is_in_name, scan_name};
use crate::lexer::{
    Lexed, Piece, Src, Token, number, run_of, scan_nested_comment, scan_refused_comment, ts,
    unexpected_char_error,
};

/// The signs that a value has to follow, so that a `/` behind one divides nothing.
const BEFORE_A_VALUE: [&str; 9] = ["(", "[", ",", ":", "=", "!", "&&", "||", "=>"];

/// How many bytes a pattern may have. Otherwise each `/` of a long line could be read through all of it.
const MOST_OF_A_PATTERN: usize = 500;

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

    let (kind, len) = loop {
        let slice = &text[offset..];
        let mut lexer = CodeToken::lexer(slice);
        let Some(next) = lexer.next() else {
            break (SyntaxKind::EOF, 0);
        };
        let raw_len = lexer.span().end;

        let (piece, piece_len) = match next {
            Ok(CodeToken::Whitespace) => (SyntaxKind::WHITESPACE, raw_len),
            Ok(CodeToken::Newline) => {
                break_before = true;
                (SyntaxKind::NEWLINE, raw_len)
            }
            Ok(CodeToken::CommentStart) => {
                let (len, has_newline, error) = scan_nested_comment(src, offset);
                break_before |= has_newline;
                errors.extend(error);
                (SyntaxKind::COMMENT, len)
            }
            Ok(CodeToken::StrayCommentEnd) => {
                errors.push(src.stray_comment_end(offset));
                (SyntaxKind::COMMENT, raw_len)
            }
            _ if starts_refused_comment(text, offset) => {
                let (len, has_newline, error) = scan_refused_comment(src, offset);
                break_before |= has_newline;
                errors.push(error);
                (SyntaxKind::COMMENT, len)
            }
            Ok(CodeToken::Name) => break scan_word(src, offset, raw_len, &mut errors),
            Ok(CodeToken::NumberLike) => {
                let number = number::classify_number(src, &slice[..raw_len], offset);
                errors.extend(number.error);
                break (number.kind, number.len);
            }
            Ok(CodeToken::DotDigit) => {
                let number = number::classify_dot_digit(src, &slice[..raw_len], offset);
                errors.extend(number.error);
                break (number.kind, number.len);
            }
            Ok(CodeToken::Colon) if joins_names(text, offset) => {
                errors.push(joined_names::error_of(src, offset));
                break (SyntaxKind::DOT, JOINT.len());
            }
            Ok(CodeToken::SingleQuote | CodeToken::Backtick) => {
                let (len, error) = scan_refused_string(src, offset);
                errors.push(error);
                break (SyntaxKind::BAD_STRING, len);
            }
            Ok(CodeToken::Slash) if let Some(end) = pattern_end(text, offset) => {
                let at = src.at(offset, end);
                errors.push(Diagnostic::of_known_word("/…/", words::Place::Before, at));
                break (SyntaxKind::BAD_STRING, end - offset);
            }
            Ok(token) => {
                if let Some((kind, error)) = map_simple_code_token(src, token, offset, raw_len) {
                    if let Some(error) = error {
                        errors.push(error);
                    }
                    break (kind, raw_len);
                }
                // Each token `map_simple_code_token` leaves to the scanner has its own arm
                // above; should one ever reach here, it stays in the tree as an error.
                let ch = slice.chars().next().unwrap_or(char::REPLACEMENT_CHARACTER);
                errors.push(unexpected_char_error(src, ch, offset, offset + raw_len));
                (SyntaxKind::ERROR_CHAR, raw_len)
            }
            Err(()) => {
                // A non-ASCII letter starting a name (`über`): the whole word is the name.
                if let Some((len, error)) = scan_name(src, offset, 0, NameChars::Code) {
                    errors.extend(error);
                    break (SyntaxKind::NAME, len);
                }
                if let Some((len, error)) = scan_typographic_string(src, offset) {
                    errors.push(error);
                    break (SyntaxKind::BAD_STRING, len);
                }
                let ch = slice.chars().next().expect("non-empty slice");
                let len = run_of(slice, ch);
                errors.push(unexpected_char_error(src, ch, offset, offset + len));
                (SyntaxKind::ERROR_CHAR, len)
            }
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

/// Scans the word of `len` bytes at byte `start`, ASCII letters, digits and `_`: its kind, and its length, which
/// is more for a name with other letters in it and for an address. Its error goes into `errors`.
fn scan_word(
    src: Src<'_>,
    start: usize,
    len: usize,
    errors: &mut SmallVec<[Diagnostic; 1]>,
) -> (SyntaxKind, usize) {
    // Non-ASCII letters right after an ASCII start (`gr` + `öße`) are the name's.
    if let Some((len, Some(error))) = scan_name(src, start, len, NameChars::Code) {
        errors.push(error);
        return (SyntaxKind::NAME, len);
    }
    let end = start + len;
    let word = &src.text[start..end];
    if word == "_" {
        return (SyntaxKind::UNDERSCORE, len);
    }
    let kind = SyntaxKind::from_keyword(word);
    if kind != SyntaxKind::NAME {
        return (kind, len);
    }
    if let Some(end) = address_end(src.text, end, Place::Code) {
        errors.push(address_in_code(src, (start, end)));
        return (SyntaxKind::BAD_STRING, end - start);
    }
    // Tagged string: a name directly followed by `"` or `"""` with no whitespace, or by JavaScript's string in
    // backticks, whose one error is then the string's.
    if starts_tagged_string(src.text, end) {
        return (SyntaxKind::TAGGED_STRING_NAME, len);
    }
    (kind, len)
}

/// Where the regular expression ends that the `/` at byte `start` opens, as JavaScript writes one: `/[a-z]+/gi`.
/// No value of Laros starts with a `/`, so it's one token with one error, whatever brackets and quotes it holds.
/// `None` where the `/` divides, as behind the field in `item.return / 2`, and where nothing on its line closes
/// it.
fn pattern_end(text: &str, start: usize) -> Option<usize> {
    let before = text[..start].trim_end();
    let most = text.len().min(start + MOST_OF_A_PATTERN);
    let (end, closed) = js_string::scan_js_string(&text.as_bytes()[..most], start);
    let behind = text.get(end..)?.trim_start_matches(char::is_alphabetic);
    let returns = before
        .strip_suffix("return")
        .is_some_and(|before| !before.ends_with(is_in_name) && !before.trim_end().ends_with('.'));
    let is_value = returns || BEFORE_A_VALUE.iter().any(|sign| before.ends_with(sign));
    (is_value && closed).then_some(text.len() - behind.len())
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
