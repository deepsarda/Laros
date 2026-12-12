//! Stateless 7-mode lexer driven by the parser (`docs/design.md:28187-28367`).
//!
//! Each call `lex(mode, text, offset)` lexes all preceding trivia for `mode` and
//! the next single non-trivia token (or `EOF`), returning exact byte lengths,
//! `break_before`, and any lexer diagnostics.

mod code;
mod css;
mod markup;
mod number;
mod string;

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code};
use smallvec::SmallVec;

use crate::SyntaxKind;

/// The 7 lexer modes driven by the parser (with string split into single-line
/// and multi-line submodes for stateless simplicity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Default code mode: names, 28 keywords, literals, operators, `@`.
    Code,
    /// Inside `<tag ...>` or `</tag>`: tag names, attribute names (`class:done`), `=`, `"`, `@{`, `>`, `/>`.
    Tag,
    /// Inside a quoted attribute value `"..."`: plain text and `@{`.
    AttrText,
    /// Inside element content `>...</`: markup text (preserving spaces/newlines), `@{`, `@` keywords, `@@`, comments.
    Content,
    /// Inside a single-line `"..."` string: text, escapes, `${`, closing `"`, EOL error.
    StringSingle,
    /// Inside a multi-line `"""..."""` string: text, escapes, `${`, closing `"""`.
    StringMulti,
    /// Inside `style { ... }`: CSS text, strings, unquoted `url(...)`, `{`, `}`, comments.
    Css,
    /// After `:` in `tokens { }` or `theme { }`: one design-token value (e.g. `4px`).
    DesignToken,
}

/// One piece of trivia preceding a token (`WHITESPACE`, `NEWLINE`, `COMMENT`, `BOM`, or `ERROR_CHAR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    pub kind: SyntaxKind,
    pub len: TextSize,
}

/// One non-trivia token (or `EOF` with `len == 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token {
    pub kind: SyntaxKind,
    pub len: TextSize,
    /// `true` if a `NEWLINE` or multi-line `COMMENT` appeared in trivia before this token.
    pub break_before: bool,
}

/// One error reported while lexing trivia or the token.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LexError {
    pub code: Code,
    pub range: TextRange,
    pub args: Box<[Arg]>,
    /// Optional safe replacement text for `laros fix` (e.g. `// note` -> `<!-- note -->`).
    pub safe_replacement: Option<String>,
}

/// Result of a single stateless `lex(mode, text, offset)` call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lexed {
    pub trivia: SmallVec<[Piece; 2]>,
    pub token: Token,
    pub errors: SmallVec<[LexError; 1]>,
}

impl Lexed {
    /// Total byte length consumed by all trivia pieces plus the token itself.
    #[must_use]
    pub fn total_len(&self) -> TextSize {
        let trivia_len: u32 = self.trivia.iter().map(|p| u32::from(p.len)).sum();
        TextSize::from(trivia_len) + self.token.len
    }
}

/// Decodes raw file bytes as UTF-8 per `docs/design.md:28332`:
/// - If valid UTF-8, returns `(String, None)`.
/// - If invalid UTF-8, replaces each invalid byte sequence with U+FFFD and returns
///   one file-level error describing the first offending byte and its 1-based line number.
#[must_use]
pub fn decode_utf8_source(bytes: &[u8]) -> (String, Option<(u8, u32)>) {
    match std::str::from_utf8(bytes) {
        Ok(valid) => (valid.to_owned(), None),
        Err(err) => {
            let valid_up_to = err.valid_up_to();
            let bad_byte = bytes[valid_up_to];
            let line = bytes[..valid_up_to].iter().filter(|&&b| b == b'\n').count() + 1;
            let text = String::from_utf8_lossy(bytes).into_owned();
            #[allow(clippy::cast_possible_truncation)]
            (text, Some((bad_byte, line as u32)))
        }
    }
}

/// Lexes the next token (with all leading trivia) starting at byte `offset` in `text`
/// using the given lexer [`Mode`].
///
/// # Panics
/// Panics if `offset` exceeds `text.len()` or does not lie on a UTF-8 char boundary.
#[must_use]
pub fn lex(mode: Mode, text: &str, offset: TextSize) -> Lexed {
    let start = usize::from(offset);
    assert!(
        start <= text.len() && text.is_char_boundary(start),
        "lex offset {start} is out of bounds or not a UTF-8 char boundary (len={})",
        text.len()
    );

    match mode {
        Mode::Code => code::lex_code(text, start),
        Mode::Tag => markup::lex_tag(text, start),
        Mode::AttrText => markup::lex_attr_text(text, start),
        Mode::Content => markup::lex_content(text, start),
        Mode::StringSingle => string::lex_string_single(text, start),
        Mode::StringMulti => string::lex_string_multi(text, start),
        Mode::Css => css::lex_css(text, start),
        Mode::DesignToken => css::lex_design_token(text, start),
    }
}

/// Scans a nested `<!-- ... -->` comment starting at `start` (which must begin with `<!--`).
///
/// Returns `(byte_len, contains_newline, unclosed_error)`.
pub(crate) fn scan_nested_comment(text: &str, start: usize) -> (usize, bool, Option<LexError>) {
    let bytes = text.as_bytes();
    debug_assert!(bytes[start..].starts_with(b"<!--"));

    let mut i = start + 4;
    let mut depth = 1usize;
    let mut has_newline = false;

    while i < bytes.len() && depth > 0 {
        if bytes[i] == b'\n' {
            has_newline = true;
            i += 1;
        } else if bytes[i..].starts_with(b"<!--") {
            depth += 1;
            i += 4;
        } else if bytes[i..].starts_with(b"-->") {
            depth -= 1;
            i += 3;
        } else {
            i += 1;
        }
    }

    let err = if depth > 0 {
        Some(LexError {
            code: Code::S004,
            range: range_usize(start, start + 4),
            args: Box::new([]),
            safe_replacement: None,
        })
    } else {
        None
    };

    (i - start, has_newline, err)
}

/// Scans a refused `// ...` single-line comment starting at `start` up to (not including) EOL.
pub(crate) fn scan_refused_line_comment(text: &str, start: usize) -> (usize, LexError) {
    let bytes = text.as_bytes();
    debug_assert!(bytes[start..].starts_with(b"//"));
    let mut i = start + 2;
    while i < bytes.len() && bytes[i] != b'\n' && bytes[i] != b'\r' {
        i += 1;
    }
    let body = text[start + 2..i].trim();
    let replacement = if body.is_empty() {
        String::from("<!---->")
    } else {
        format!("<!-- {body} -->")
    };
    let err = LexError {
        code: Code::S003,
        range: range_usize(start, i),
        args: Box::new([Arg::Text("//".into())]),
        safe_replacement: Some(replacement),
    };
    (i - start, err)
}

/// Scans a refused `/* ... */` block comment starting at `start`.
pub(crate) fn scan_refused_block_comment(text: &str, start: usize) -> (usize, bool, LexError) {
    let bytes = text.as_bytes();
    debug_assert!(bytes[start..].starts_with(b"/*"));
    let mut i = start + 2;
    let mut has_newline = false;
    let mut closed = false;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            has_newline = true;
            i += 1;
        } else if bytes[i..].starts_with(b"*/") {
            i += 2;
            closed = true;
            break;
        } else {
            i += 1;
        }
    }
    let inner_end = if closed { i - 2 } else { i };
    let body = text[start + 2..inner_end].trim();
    let replacement = if body.is_empty() {
        String::from("<!---->")
    } else {
        format!("<!-- {body} -->")
    };
    let err = LexError {
        code: Code::S003,
        range: range_usize(start, i),
        args: Box::new([Arg::Text("/* */".into())]),
        safe_replacement: Some(replacement),
    };
    (i - start, has_newline, err)
}

/// Builds an `S002` error for an unexpected character skipped as `ERROR_CHAR` trivia.
pub(crate) fn unexpected_char_error(ch: char, start: usize, end: usize) -> LexError {
    let (subject, detail, fix): (String, String, String) = match ch {
        '“' | '”' | '‘' | '’' => (
            format!("`{ch}`"),
            String::from(": it's a typographic quote, and strings use `\"`"),
            String::from("Write \"…\", with straight quotes."),
        ),
        '\u{00A0}' => (
            String::from("U+00A0, a non-breaking space,"),
            String::new(),
            String::from("Replace it with an ordinary space."),
        ),
        '\r' => (
            String::from("U+000D, a lone carriage return,"),
            String::new(),
            String::from("Use LF (`\\n`) or CRLF (`\\r\\n`) line endings."),
        ),
        '\0' => (
            String::from("U+0000, a NUL character,"),
            String::new(),
            String::from("Remove the NUL byte from the source file."),
        ),
        c if c.is_control() || c.is_whitespace() => (
            format!("U+{:04X}", c as u32),
            String::new(),
            String::from("Remove this invisible character or replace it with an ordinary space."),
        ),
        c => (
            format!("`{c}`"),
            String::new(),
            String::from("Remove this character."),
        ),
    };

    LexError {
        code: Code::S002,
        range: range_usize(start, end),
        args: Box::new([
            Arg::Text(subject.into()),
            Arg::Text(detail.into()),
            Arg::Text(fix.into()),
        ]),
        safe_replacement: None,
    }
}

#[inline]
pub(crate) fn ts(n: usize) -> TextSize {
    TextSize::try_from(n).expect("source file exceeds 4 GiB")
}

#[inline]
pub(crate) fn range_usize(start: usize, end: usize) -> TextRange {
    TextRange::new(ts(start), ts(end))
}
