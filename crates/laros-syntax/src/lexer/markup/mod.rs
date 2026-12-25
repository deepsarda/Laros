//! Markup lexers: `Mode::Tag` (in [`tag`]), `Mode::AttrText`, and `Mode::Content`.

mod at_keyword;
mod borrowed;
mod tag;

use laros_diagnostics::{Arg, Code, Diagnostic, Edit, NoteId};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::{Lexed, Piece, Src, Token, line_break_at, scan_nested_comment, ts};

use self::at_keyword::check_at_keyword;
pub(crate) use self::at_keyword::{
    AtKeyword, BareHeader, bare_header, ends_at_keyword, starts_at_keyword,
};
pub(crate) use self::borrowed::{ELSE_IFS, else_if_word, one_word_else_if};
pub(crate) use self::tag::{
    CommentEnd, lex_tag, quoted_word_end, refused_comment_end, tag_name_len,
};

/// Lexes one token in `Mode::AttrText` (inside `"..."` of a tag attribute).
///
/// Only `"` (closing quote) and a hole's sign switch out; everything else up to EOL is `ATTR_TEXT`, with
/// each [escape](escape_len) a token of its own. The sign is `@{`, or a string's `${` with `S193`. A value
/// may go on below its line, but no single token can tell whether this one does, so the parser reads the
/// text of a value itself (`QuotedValue` in `parser/markup/quoted_value.rs`).
pub(crate) fn lex_attr_text(src: Src<'_>, offset: usize) -> Lexed {
    let text = src.text;
    let trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();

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
    if let Some(len) = escape_len(text, offset) {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::ATTR_TEXT,
                len: ts(len),
                break_before: false,
            },
            errors,
        };
    }
    if starts_hole(&bytes[offset..]) {
        errors.extend(string_sign(src, offset));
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
    if line_break_at(bytes, offset) {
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
            || line_break_at(bytes, i)
            || escape_len(text, i).is_some()
            || starts_hole(&bytes[i..])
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

/// The error of the hole of an attribute's value that starts at byte `at`, if it has a string's sign.
fn string_sign(src: Src<'_>, at: usize) -> Option<Diagnostic> {
    let (before, sign) = src.text.split_at(at);
    if sign.starts_with('@') {
        return None;
    }
    let end = at + "${".len();
    // JavaScript's `\${` is text, and `\@{` would be text here too. So nothing is written there.
    let is_behind_backslash = before.ends_with('\\');
    let help = if is_behind_backslash {
        [NoteId::DollarAndBraceAsText, NoteId::InsertBehindABackslash]
    } else {
        [NoteId::InsertInAnAttribute, NoteId::DollarAndBraceAsText]
    };
    let error = src.error(
        Code::S193,
        at,
        end,
        help.map(|line| Arg::Note(line, [].into())),
    );
    if is_behind_backslash {
        return Some(error);
    }
    // It's a guess even so: the two may be meant as text.
    Some(error.with_edit(Edit::unsafe_replace(src.at(at, end), "@{")))
}

/// Whether a hole starts where `rest` does, in an attribute's quoted value. Markup writes a value as
/// `@{…}`, and a string as `${…}`. That one is a hole here too, with an error (`S193`), so what follows is
/// read as it was most likely meant.
pub(crate) const fn starts_hole(rest: &[u8]) -> bool {
    matches!(rest, [b'$' | b'@', b'{', ..])
}

/// Whether `text`, of a quoted value, has a [hole](starts_hole) in it.
pub(crate) fn holds_hole(text: &str) -> bool {
    text.as_bytes().windows("@{".len()).any(starts_hole)
}

/// How long the escape at byte `at` of markup's `text` is, if one starts there: a `\` in front of an `@`, a
/// `{` or a `}`, which writes the sign itself (Language specification → Markup → Modes → Back to code with
/// @, rule 8). In a row of `\` in front of a sign, each two write one, and one that's left over belongs to
/// the sign. So **an escape stands for its second half**: `\{` for `{`, `\\` for `\`, `\\\{` for `\{`.
///
/// With no sign behind them, they're text. A place inside such a row starts nothing, so each row is read once.
pub(crate) fn escape_len(text: &str, at: usize) -> Option<usize> {
    let rest = text.as_bytes().get(at..)?;
    if rest.first() != Some(&b'\\') || (at > 0 && text.as_bytes()[at - 1] == b'\\') {
        return None;
    }
    let slashes = rest.iter().take_while(|&&byte| byte == b'\\').count();
    let before_sign = matches!(rest.get(slashes), Some(b'@' | b'{' | b'}'));
    before_sign.then_some(slashes + slashes % 2)
}

/// Lexes one token in `Mode::Content` (element children).
///
/// Rules (Language specification → Markup → Modes → Back to code with @; Compiler → 10. The front
/// end → The lexers → Eight modes):
/// - Only `<!-- ... -->` comments are trivia; spaces and newlines are `MARKUP_TEXT`.
/// - At `<` starting a tag (`<name`, `</`, or the refused `<>`), returns `EOF` (len 0) so the
///   parser switches to `Mode::Tag`.
/// - At a stray `<` (neither tag nor comment, e.g. `a < b`), emits `MARKUP_TEXT` with `S015`.
/// - At `@{`, emits `AT_BRACE`.
/// - At an [escape](escape_len), like `\@`, `\{` or `\}`, emits it alone as `MARKUP_TEXT`. Bare braces stay
///   in the text around them: whether they're a mistake depends on the element they're in, so the parser
///   tells (`parser/markup/braces.rs`).
/// - At `@if`, `@for`, `@match`, `@catch`, emits the control-flow token when
///   followed by its construct, or, with `S025`, by white space and a `{` further on its line
///   (`@if x {`). With `S025` and no `{`, it's a word of a sentence, and stays `MARKUP_TEXT`.
///   A misspelled keyword, or a word of another template language, is read as the one that's
///   meant, with `S159`, where parentheses and a `{` follow it on its line (`@foreach (…) {`).
///   Otherwise treats `@` as ordinary `MARKUP_TEXT` (e.g. `bob@match.com`).
/// - At an `@else`, emits its `@` alone, as `AT`: it's an error wherever it stands, and the
///   parser reads the rest of it as code. An `else` that continues an `@if` never gets here:
///   the parser reads it before it leaves the block's code.
pub(crate) fn lex_content(src: Src<'_>, mut offset: usize) -> Lexed {
    let text = src.text;
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
    let mut break_before = false;

    let bytes = text.as_bytes();

    // Only comments are trivia in Content mode.
    while offset < bytes.len() && bytes[offset..].starts_with(b"<!--") {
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
        if starts_tag(text, offset) {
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
        let example = Arg::Text(escaped_example(text, offset).into());
        errors.push(src.fixable_error(Code::S015, (offset, offset + 1), [example], "&lt;"));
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

    if let Some(len) = escape_len(text, offset) {
        return Lexed {
            trivia,
            token: Token {
                kind: SyntaxKind::MARKUP_TEXT,
                len: ts(len),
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
        if let Some((kind, kw_len, err)) = check_at_keyword(src, offset) {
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
            b'\\' if escape_len(text, offset).is_some() => break,
            b'@' => {
                if bytes[offset..].starts_with(b"@{") || check_at_keyword(src, offset).is_some() {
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

/// Whether the `<` at `offset` of markup starts a tag: a `/` or a name follows it directly. A
/// name starting with a letter outside `a` to `z` and `A` to `Z` is a name still, with its own
/// error (Language specification → Lexical structure → Names, rule 1). So does a `>`: `<>` is
/// JSX's tag with no name, which the parser refuses as one.
pub(crate) fn starts_tag(text: &str, offset: usize) -> bool {
    text[offset + 1..]
        .chars()
        .next()
        .is_some_and(|c| matches!(c, '/' | '>' | '_') || c.is_alphabetic())
}

/// Whether the `<` at `offset` of code starts a tag, where a value can start: a name follows it
/// directly, or a `>` ([`starts_tag`]). The name is read whole, so `<is-land>` is a tag, though
/// `is` is a word of the language (Language specification → Markup → Modes → Where a tag can start,
/// rule 1). Such a word alone is no name: in `<string>b` a type stands in the brackets.
///
/// This is the one place that tells, from the text alone, since code's tokens cut such a name up.
pub(crate) fn starts_tag_in_code(text: &str, offset: usize) -> bool {
    let name = offset + 1;
    if text[name..].starts_with('>') {
        return true;
    }
    let written = &text[name..name + tag_name_len(text, name)];
    // `<self.b` is no tag, and `<Card.Header>` is meant for one.
    let first = written.split('.').next().unwrap_or_default();
    !first.is_empty() && !SyntaxKind::from_keyword(first).is_reserved_keyword()
}

/// How the fix line of a stray `<` at `offset` ends: a colon and the person's own text around
/// it, with the `<` escaped (`: a &lt; b`), or nothing when it stands alone (Language
/// specification → Markup → Text, rule 1). At most a few words on each side, all of them text:
/// a tag, a hole or the line's end bounds them.
fn escaped_example(text: &str, offset: usize) -> String {
    const MAX_SIDE_CHARS: usize = 20;
    let bounds = |c: char| matches!(c, '<' | '>' | '@' | '{' | '}' | '\n' | '\r');
    let before: String = {
        let kept = text[..offset].chars().rev().take(MAX_SIDE_CHARS);
        let mut reversed: Vec<char> = kept.take_while(|&c| !bounds(c)).collect();
        if reversed.len() == MAX_SIDE_CHARS {
            // Cut at a word.
            let word = reversed.iter().rposition(|c| c.is_whitespace());
            reversed.truncate(word.unwrap_or(0));
        }
        reversed.into_iter().rev().collect()
    };
    let after: String = {
        let kept = text[offset + 1..].chars().take(MAX_SIDE_CHARS);
        let mut kept: String = kept.take_while(|&c| !bounds(c)).collect();
        if kept.chars().count() == MAX_SIDE_CHARS {
            kept.truncate(kept.rfind(char::is_whitespace).unwrap_or(0));
        }
        kept
    };
    let example = format!("{before}&lt;{after}");
    match example.trim() {
        "&lt;" => String::new(),
        example => format!(": {example}"),
    }
}
