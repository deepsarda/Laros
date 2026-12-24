//! `Mode::Tag`: a start tag's name and attributes, and a closing tag.

use laros_diagnostics::Diagnostic;
use logos::Logos;
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::name::{NameChars, scan_name};
use crate::lexer::{
    Lexed, Piece, Src, Token, leave_comments_end_open, line_break_at, refused_comment_error,
    scan_nested_comment, ts, unexpected_char_error,
};

#[derive(Logos, Debug, Clone, Copy, PartialEq, Eq)]
enum TagToken {
    #[regex(r"[ \t]+")]
    Whitespace,
    #[regex(r"\r\n|\n")]
    Newline,
    #[token("<!--")]
    CommentStart,
    #[token("//")]
    RefusedLineComment,
    #[token("/*")]
    RefusedBlockComment,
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
    /// JSX's `{` around a value (`name={…}`): the parser refuses it as one unit.
    #[token("{")]
    LBrace,
    // Attribute & tag names: allow `-` and `:` (e.g. `my-widget`, `class:done`, `on:click`,
    // `aria-label`).
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_:-]*")]
    Ident,
}

/// Lexes one token in `Mode::Tag` (`<tag attr="val" class:done=@{x} />`).
///
/// A visible character that starts no token of a tag gives an `ATTR_TEXT` token, the whole
/// word it starts, with no error: whether that's an attribute's value (`src=/a.png`) or junk
/// among the attributes (`...props`) is the parser's to say, once for the word (Compiler → 10.
/// The front end → The parser → Recovery, rule 1). An invisible one is `ERROR_CHAR` trivia with
/// its error, as in code. A `//` or a `/* */` is a refused comment, which ends no later than its
/// tag does.
pub(crate) fn lex_tag(src: Src<'_>, mut offset: usize) -> Lexed {
    let text = src.text;
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[Diagnostic; 1]> = SmallVec::new();
    let mut break_before = false;

    let (kind, len) = loop {
        let slice = &text[offset..];
        let mut lexer = TagToken::lexer(slice);
        let Some(next) = lexer.next() else {
            break (SyntaxKind::EOF, 0);
        };
        let raw_len = lexer.span().end;

        let (piece, piece_len) = match next {
            Ok(TagToken::Whitespace) => (SyntaxKind::WHITESPACE, raw_len),
            Ok(TagToken::Newline) => {
                break_before = true;
                (SyntaxKind::NEWLINE, raw_len)
            }
            Ok(TagToken::CommentStart) => {
                let (len, has_newline, error) = scan_nested_comment(src, offset);
                break_before |= has_newline;
                errors.extend(error);
                (SyntaxKind::COMMENT, len)
            }
            Ok(TagToken::RefusedLineComment | TagToken::RefusedBlockComment) => {
                let (len, error) = scan_refused_comment_in_tag(src, offset);
                break_before |= text[offset..offset + len].contains('\n');
                errors.push(error);
                (SyntaxKind::COMMENT, len)
            }
            Ok(TagToken::LtSlash) => break (SyntaxKind::LT_SLASH, raw_len),
            Ok(TagToken::SlashGt) => break (SyntaxKind::SLASH_GT, raw_len),
            Ok(TagToken::Lt) => break (SyntaxKind::LT, raw_len),
            Ok(TagToken::Gt) => break (SyntaxKind::GT, raw_len),
            Ok(TagToken::Eq) => break (SyntaxKind::EQ, raw_len),
            Ok(TagToken::Quote) => break (SyntaxKind::STRING_OPEN, raw_len),
            Ok(TagToken::AtBrace) => break (SyntaxKind::AT_BRACE, raw_len),
            Ok(TagToken::LBrace) => break (SyntaxKind::L_BRACE, raw_len),
            Ok(TagToken::Ident) => {
                // Non-ASCII letters right after an ASCII start are the name's.
                let (len, error) =
                    scan_name(src, offset, raw_len, NameChars::Tag).unwrap_or((raw_len, None));
                errors.extend(error);
                break (SyntaxKind::ATTR_NAME, len);
            }
            Err(()) => {
                // A non-ASCII letter starting a name (`<größe>`): the whole word is the name.
                if let Some((len, error)) = scan_name(src, offset, 0, NameChars::Tag) {
                    errors.extend(error);
                    break (SyntaxKind::ATTR_NAME, len);
                }
                let ch = slice.chars().next().expect("non-empty slice");
                if !laros_base::is_invisible_char(ch) {
                    break (SyntaxKind::ATTR_TEXT, junk_word_end(text, offset) - offset);
                }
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

/// How many bytes the run of `ch` that `text` starts with takes.
fn run_of(text: &str, ch: char) -> usize {
    text.len() - text.trim_start_matches(ch).len()
}

/// Where the word ends that starts at byte `start` of a tag with a character none of its tokens
/// takes: at white space, or at a character a tag reads on its own (`<`, `>`, a `/>`, `=`, `"`,
/// `{` or `@{`). A word in quotes a tag doesn't take (`'a b'`) runs to its closing quote.
fn junk_word_end(text: &str, start: usize) -> usize {
    if let Some(end) = quoted_word_end(text, start) {
        return end;
    }
    let rest = &text[start..];
    rest.char_indices()
        .skip(1)
        .find(|&(at, c)| {
            c.is_whitespace()
                || matches!(c, '<' | '>' | '=' | '"' | '{')
                || rest[at..].starts_with("/>")
                || rest[at..].starts_with("@{")
        })
        .map_or(text.len(), |(at, _)| start + at)
}

/// Where the text in quotes that starts at byte `start` ends, on its line, when those are quotes
/// Laros's text doesn't take: single ones, backticks, or typographic ones, which close at any
/// typographic quote of their kind or at a `"`. `None` when none starts or closes there.
pub(crate) fn quoted_word_end(text: &str, start: usize) -> Option<usize> {
    let mut chars = text[start..].char_indices();
    let closes: &[char] = match chars.next()?.1 {
        '\'' => &['\''],
        '`' => &['`'],
        '“' | '”' => &['“', '”', '"'],
        '‘' | '’' => &['‘', '’'],
        _ => return None,
    };
    chars
        .take_while(|&(_, c)| c != '\n')
        .find(|(_, c)| closes.contains(c))
        .map(|(at, c)| start + at + c.len_utf8())
}

/// How a `//` or a `/*` ends in a tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommentEnd {
    /// At its own `*/`.
    Closed,
    /// Before the `>` or the `/>` that ends the tag, on its line, so the element stays whole.
    AtTagEnd,
    /// With its line, or with the text.
    AtLineEnd,
    /// Before another comment: a `/*` or a `<!--`.
    AtAnother,
}

/// Where the `//` or the `/*` at byte `start` of a tag ends, and how. A `/*` closes at its `*/`,
/// on whichever line, unless the tag's `>` stands on a line before that. One never closed ends before
/// the first of [the tag's end](tag_end_at), another comment, and its line's end; a `//` before the
/// tag's end or its line's. The `>` of a `=>` is a handler's, and ends no tag.
///
/// The search for the `*/` stops at another `/*`, so however many are left open, each byte is
/// looked at once. A `<!--` ends an open one in the same place, so it ends where it did once `laros
/// fix` has made a `<!-- -->` of the `/* */` after it.
pub(crate) fn refused_comment_end(text: &str, start: usize) -> (usize, CommentEnd) {
    let bytes = text.as_bytes();
    let is_block = bytes[start..].starts_with(b"/*");
    let body = start + 2;
    // The first place where it ends unless it's closed.
    let mut open_end = None;
    let (mut past_tag, mut past_line, mut past_laros_comment) = (false, false, false);
    for at in body..bytes.len() {
        let rest = &bytes[at..];
        let mut at_block = false;
        let place = if is_block && rest.starts_with(b"*/") {
            return (at + 2, CommentEnd::Closed);
        } else if is_block && rest.starts_with(b"/*") {
            at_block = true;
            (at, CommentEnd::AtAnother)
        } else if is_block && rest.starts_with(b"<!--") {
            past_laros_comment = true;
            (at, CommentEnd::AtAnother)
        } else if line_break_at(bytes, at) {
            past_line = true;
            (at, CommentEnd::AtLineEnd)
        } else if rest[0] == b'>' && !past_tag {
            // The `>` of a `-->` is that of the comment in this one.
            let ends_a_comment = past_laros_comment && bytes[body..at].ends_with(b"--");
            if bytes[at - 1] == b'=' || ends_a_comment {
                continue;
            }
            past_tag = true;
            (tag_end_at(&text[body..at], at), CommentEnd::AtTagEnd)
        } else {
            continue;
        };
        let end = *open_end.get_or_insert(place);
        if !is_block || at_block || (past_tag && past_line) {
            return end;
        }
    }
    open_end.unwrap_or((bytes.len(), CommentEnd::AtLineEnd))
}

/// Where the tag ends whose `>` stands at byte `gt`, after the text `comment`: at the `/` of a `/>`.
/// The `/` that ends an address or a path is the comment's, as in `// see https://example.com/>`: its
/// word holds another one.
fn tag_end_at(comment: &str, gt: usize) -> usize {
    let Some(before) = comment.strip_suffix('/') else {
        return gt;
    };
    let word = before.rsplit(char::is_whitespace).next();
    let is_path = word.is_some_and(|word| word.contains('/'));
    if is_path { gt } else { gt - 1 }
}

/// The length of the `//` or the `/*` at byte `start` of a tag, and its error. A `/*` with no `*/`
/// was left open (`S041`), wherever the tag ends it: that keeps the tag whole, and doesn't tell where
/// the comment was meant to end. The end of a `//` is a guess where a [path](tag_end_at) stands before
/// the tag's `>`, since its last `/` may be the tag's.
fn scan_refused_comment_in_tag(src: Src<'_>, start: usize) -> (usize, Diagnostic) {
    let (end, how) = refused_comment_end(src.text, start);
    let is_closed = how == CommentEnd::Closed;
    let is_line_comment = src.text[start..].starts_with("//");
    let body = &src.text[start + 2..if is_closed { end - 2 } else { end }];
    let ends_there = is_closed || is_line_comment;
    let mut error = refused_comment_error(src, (start, end), body, ends_there);
    if how == CommentEnd::AtTagEnd && body.ends_with('/') {
        leave_comments_end_open(&mut error);
    }
    (end - start, error)
}

/// How long the tag's name at byte `start` is, with what stands in a name that isn't one: the
/// `:` of `svg:rect` and the `.` of `Card.Header`, a name on each side of it. Zero when no name
/// starts there.
pub(crate) fn tag_name_len(text: &str, start: usize) -> usize {
    let name_len = |from: usize| {
        let rest = &text[from..];
        let starts = rest.starts_with(|c: char| c == '_' || c.is_alphabetic());
        let end = rest.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | ':')));
        if starts { end.unwrap_or(rest.len()) } else { 0 }
    };
    let mut end = start + name_len(start);
    while end > start && text[end..].starts_with('.') {
        let part = name_len(end + 1);
        if part == 0 {
            break;
        }
        end += 1 + part;
    }
    end - start
}
