//! Markup lexers: `Mode::Tag` (in [`tag`]), `Mode::AttrText`, and `Mode::Content`.

mod at_keyword;
mod borrowed;
mod tag;

use laros_diagnostics::{Diagnostic, Edit, messages::S015};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::hole::{Around, escape_len, starts_hole, wrong_sign};
use crate::lexer::{Lexed, Piece, Src, Token, line_break_at, scan_nested_comment, ts};

use self::at_keyword::check_at_keyword;
pub(crate) use self::at_keyword::{AtKeyword, ends_at_keyword, starts_at_keyword};
pub(crate) use self::borrowed::{else_if_word, one_word_else_if};
pub(crate) use self::tag::{lex_tag, quoted_word_end, tag_name_len};

/// Lexes one token in `Mode::AttrText` (inside `"..."` of a tag attribute).
///
/// Only `"` (closing quote) and a [hole](starts_hole) switch out; everything else up to EOL is `ATTR_TEXT`,
/// with each [escape](escape_len) a token of its own. A value may go on below its line, but no single token
/// can tell whether this one does, so the parser reads the text of a value itself (`QuotedValue` in
/// `parser/markup/quoted_value.rs`).
pub(crate) fn lex_attr_text(src: Src<'_>, offset: usize) -> Lexed {
    let text = src.text;
    let bytes = text.as_bytes();
    let rest = &bytes[offset..];
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
    let (kind, len) = if rest.is_empty() || line_break_at(bytes, offset) {
        (SyntaxKind::EOF, 0)
    } else if rest[0] == b'"' {
        (SyntaxKind::STRING_CLOSE, 1)
    } else if let Some(len) = escape_len(text, offset) {
        (SyntaxKind::ATTR_TEXT, len)
    } else if starts_hole(rest) {
        errors.extend(wrong_sign(src, offset, Around::Markup));
        (SyntaxKind::AT_BRACE, 2)
    } else {
        let is_end = |&at: &usize| {
            bytes[at] == b'"'
                || line_break_at(bytes, at)
                || escape_len(text, at).is_some()
                || starts_hole(&bytes[at..])
        };
        let end = (offset..bytes.len()).find(is_end);
        let len = end.unwrap_or(bytes.len()) - offset;
        (SyntaxKind::ATTR_TEXT, len)
    };
    Lexed {
        trivia: SmallVec::new(),
        token: Token {
            kind,
            len: ts(len),
            break_before: false,
        },
        errors,
    }
}

/// Lexes one token in `Mode::Content` (element children).
///
/// Rules (Language specification → Markup → Modes → Back to code with @; Compiler → 10. The front
/// end → The lexers → Eight modes):
/// - Only `<!-- ... -->` comments are trivia; spaces and newlines are `MARKUP_TEXT`.
/// - At `<` starting a tag (`<name`, `</`, or the refused `<>`), returns `EOF` (len 0) so the
///   parser switches to `Mode::Tag`.
/// - At a stray `<` (neither tag nor comment, e.g. `a < b`), emits `MARKUP_TEXT` with `S015`.
/// - At a [hole](starts_hole), emits `AT_BRACE`.
/// - At an [escape](escape_len), like `\@`, `\{` or `\}`, emits it alone as `MARKUP_TEXT`. Bare braces stay
///   in the text around them: whether they're a mistake depends on the element they're in, so the parser
///   tells (`parser/markup/braces.rs`).
/// - At `@if`, `@for`, `@match`, `@catch`, emits the control-flow token when
///   followed by its construct, or by white space and a `{` further on its line (`@if x {`), which the
///   parser reports. With no `{`, it's a word of a sentence, and stays `MARKUP_TEXT`, with `S025`.
///   A misspelled keyword, or a word of another template language, is read as the one that's
///   meant, with `S189`, where parentheses and a `{` follow it (`@foreach (…) {`).
///   Otherwise treats `@` as ordinary `MARKUP_TEXT` (e.g. `bob@match.com`).
/// - At an `@else`, emits its `@` alone, as `AT`: it's an error wherever it stands, and the
///   parser reads the rest of it as code. An `else` that continues an `@if` never gets here:
///   the parser reads it before it leaves the block's code.
pub(crate) fn lex_content(src: Src<'_>, mut offset: usize) -> Lexed {
    let text = src.text;
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
    let mut break_before = false;

    // Only comments are trivia in Content mode.
    while text[offset..].starts_with("<!--") {
        let (len, has_newline, error) = scan_nested_comment(src, offset);
        trivia.push(Piece {
            kind: SyntaxKind::COMMENT,
            len: ts(len),
        });
        break_before |= has_newline;
        errors.extend(error);
        offset += len;
    }
    let (kind, len) = scan_content(src, offset, &mut errors);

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

/// Scans the token of an element's content at byte `start`, where no comment stands: its kind and its length. Its
/// error goes into `errors`.
fn scan_content(
    src: Src<'_>,
    start: usize,
    errors: &mut SmallVec<[Diagnostic; 1]>,
) -> (SyntaxKind, usize) {
    let text = src.text;
    let bytes = text.as_bytes();
    let Some(&first) = bytes.get(start) else {
        return (SyntaxKind::EOF, 0);
    };
    if first == b'<' {
        // The parser switches to `Mode::Tag` before a tag.
        if starts_tag(text, start) {
            return (SyntaxKind::EOF, 0);
        }
        errors.push(stray_sign(src, start));
        return (SyntaxKind::MARKUP_TEXT, 1);
    }
    if let Some(len) = escape_len(text, start) {
        return (SyntaxKind::MARKUP_TEXT, len);
    }
    if starts_hole(&bytes[start..]) {
        errors.extend(wrong_sign(src, start, Around::Markup));
        return (SyntaxKind::AT_BRACE, 2);
    }
    if first == b'@'
        && let Some((kind, len, error)) = check_at_keyword(src, start)
    {
        errors.extend(error);
        return (kind, len);
    }

    // Plain text goes up to the next `<` or special `@`. An `@` that it starts with is text, as in
    // `@example.com`.
    let mut end = start + usize::from(first == b'@');
    while end < bytes.len() {
        match bytes[end] {
            b'<' => break,
            b'\\' if escape_len(text, end).is_some() => break,
            b'@' if check_at_keyword(src, end).is_some() => break,
            _ if starts_hole(&bytes[end..]) => break,
            _ => end += 1,
        }
    }
    (SyntaxKind::MARKUP_TEXT, end - start)
}

/// The error of the `<` at `offset` in text, which starts no tag (Markup → Text, rule 1). With a space
/// behind it, a tag may have been meant.
fn stray_sign(src: Src<'_>, offset: usize) -> Diagnostic {
    const SIGN: &str = "&lt;";
    let end = offset + 1;
    if src.text[end..].starts_with([' ', '\t']) {
        let edit = Edit::unsafe_replace(src.at(offset, end), SIGN);
        return src.error(S015::Space {}, offset, end).with_edit(edit);
    }
    src.fixable_error(S015::Sign {}, (offset, end), SIGN)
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

/// Names to the lexer that have a value after them: the words before a loop's list, and those that join or
/// turn tests in other languages. So the `<` of `x of <ul>` starts a tag.
pub(crate) const WORDS_BEFORE_VALUES: [&str; 6] = ["of", "in", "as", "and", "or", "not"];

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
