//! The stateless lexer the parser drives, one mode at a time (Compiler → 10. The front end →
//! The lexers).
//!
//! Each call `lex(file, mode, text, offset)` lexes all preceding trivia for `mode` and
//! the next single non-trivia token (or `EOF`), returning exact byte lengths,
//! `break_before`, and any lexer diagnostics, anchored in `file`.

mod address;
mod code;
mod comment_ends;
mod css;
mod hole;
mod markup;
mod name;
mod number;
mod string;
mod units;

use laros_base::{FilePath, TextRange, TextSize, is_invisible_char};
use laros_diagnostics::words::{self, Place};
use laros_diagnostics::{
    Anchor, Arg, Diagnostic, Edit, Message,
    messages::{S002, S004, S022, S037, S038},
};
use smallvec::SmallVec;

use crate::SyntaxKind;

pub(crate) use address::is_address;
pub(crate) use code::{closes_refused_string, type_args_start};
pub(crate) use comment_ends::CommentEnds;
pub(crate) use hole::{escape_len, starts_hole};
pub(crate) use markup::{
    AtKeyword, else_if_word, ends_at_keyword, one_word_else_if, quoted_word_end, starts_at_keyword,
    starts_tag, starts_tag_in_code, tag_name_len,
};
pub(crate) use name::{is_in_name, is_in_tag_name, starts_name};
pub(crate) use number::is_decimal;
pub use units::{DurationUnit, SizeUnit, Unit};

/// The lexer modes the parser drives. A string has two, single-line and multi-line, so lexing one
/// needs no state (The lexers → Eight modes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Default code mode: names, keywords, literals, operators, `@`.
    Code,
    /// Inside `<tag ...>` or `</tag>`: tag names, attribute names (`class:done`), `=`, `"`, `@{`,
    /// `>`, `/>`.
    Tag,
    /// Inside a quoted attribute value `"..."`: plain text and `@{`.
    AttrText,
    /// Inside element content `>...</`: markup text (preserving spaces/newlines), `@{`, `@`
    /// keywords, escapes, comments.
    Content,
    /// Inside a single-line `"..."` string: text, escapes, `@{`, closing `"`, EOL error.
    StringSingle,
    /// Inside a multi-line `"""..."""` string: text, escapes, `@{`, closing `"""`.
    StringMulti,
    /// Inside `style { ... }`: CSS text, strings, unquoted `url(...)`, `{`, `}`, comments.
    Css,
    /// After `:` in `tokens { }` or `theme { }`: one design-token value (e.g. `4px`).
    DesignToken,
}

/// One piece of trivia preceding a token (`WHITESPACE`, `NEWLINE`, `COMMENT`, `BOM`, or
/// `ERROR_CHAR`).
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

/// Result of a single stateless `lex(file, mode, text, offset)` call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lexed {
    pub trivia: SmallVec<[Piece; 2]>,
    pub token: Token,
    /// What the trivia and the token break, each anchored in the lexed file.
    pub errors: SmallVec<[Diagnostic; 1]>,
}

/// The file being lexed: where each of its errors, and the code they quote, are anchored.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Src<'a> {
    pub(crate) file: &'a FilePath,
    pub(crate) text: &'a str,
    /// Where the comments end of the text that `text` is the start of, when a parser reads it. Otherwise
    /// the end of each is searched for.
    pub(crate) comments: Option<&'a CommentEnds<'a>>,
}

impl<'a> Src<'a> {
    /// `text`, which is no parser's.
    pub(crate) const fn of(file: &'a FilePath, text: &'a str) -> Self {
        Self {
            file,
            text,
            comments: None,
        }
    }

    /// The text from byte `start` to byte `end`, as an anchor.
    pub(crate) fn at(self, start: usize, end: usize) -> Anchor {
        syntax_anchor(self.file, range_usize(start, end))
    }

    /// The code from byte `start` to byte `end`, quoted.
    pub(crate) fn quote(self, start: usize, end: usize) -> Arg {
        Arg::Quote(self.at(start, end))
    }

    /// An error at the text from byte `start` to byte `end`.
    pub(crate) fn error(self, message: impl Into<Message>, start: usize, end: usize) -> Diagnostic {
        Diagnostic::new(message, self.at(start, end))
    }

    /// The error of the `-->` at byte `start`, which no `<!--` stands before.
    pub(crate) fn stray_comment_end(self, start: usize) -> Diagnostic {
        const SIGN: &str = "-->";
        let end = start + SIGN.len();
        let message = S022 {
            close: SIGN,
            open: "<!--",
        };
        self.error(message, start, end)
            .with_edit(Edit::unsafe_replace(self.at(start, end), ""))
    }

    /// An error at the text from byte `start` to byte `end`, which `laros fix` safely
    /// replaces with `replacement`.
    pub(crate) fn fixable_error(
        self,
        message: impl Into<Message>,
        (start, end): (usize, usize),
        replacement: impl Into<String>,
    ) -> Diagnostic {
        self.error(message, start, end)
            .with_edit(Edit::safe_replace(self.at(start, end), replacement))
    }
}

/// Whether a line break starts at byte `i` of `bytes`: a line feed, or a carriage return
/// and a line feed (Language specification → Lexical structure → Source text). A carriage
/// return with no line feed after it is no line break: in a string, a comment or markup text
/// it's a character, and anywhere else an error.
pub(crate) fn line_break_at(bytes: &[u8], i: usize) -> bool {
    match bytes.get(i) {
        Some(b'\n') => true,
        Some(b'\r') => bytes.get(i + 1) == Some(&b'\n'),
        _ => false,
    }
}

/// `range` of `file`, as the anchor of a syntax error or of the code it quotes.
pub(crate) fn syntax_anchor(file: &FilePath, range: TextRange) -> Anchor {
    Anchor::Syntax {
        file: file.clone(),
        range,
    }
}

impl Lexed {
    /// Total byte length consumed by all trivia pieces plus the token itself.
    #[must_use]
    pub fn total_len(&self) -> TextSize {
        let trivia_len: u32 = self.trivia.iter().map(|p| u32::from(p.len)).sum();
        TextSize::from(trivia_len) + self.token.len
    }
}

/// Lexes the next token (with all leading trivia) starting at byte `offset` in `text`
/// using the given lexer [`Mode`]. `file` is the file `text` is: its errors are anchored there.
///
/// # Panics
/// Panics if `offset` exceeds `text.len()` or does not lie on a UTF-8 char boundary.
#[must_use]
pub fn lex(file: &FilePath, mode: Mode, text: &str, offset: TextSize) -> Lexed {
    lex_src(Src::of(file, text), mode, usize::from(offset))
}

/// [`lex`], from byte `start` of `src`.
pub(crate) fn lex_src(src: Src<'_>, mode: Mode, start: usize) -> Lexed {
    let text = src.text;
    assert!(
        start <= text.len() && text.is_char_boundary(start),
        "lex offset {start} is out of bounds or not a UTF-8 char boundary (len={})",
        text.len()
    );

    match mode {
        Mode::Code => code::lex_code(src, start),
        Mode::Tag => markup::lex_tag(src, start),
        Mode::AttrText => markup::lex_attr_text(src, start),
        Mode::Content => markup::lex_content(src, start),
        Mode::StringSingle => string::lex_string_single(src, start),
        Mode::StringMulti => string::lex_string_multi(src, start),
        Mode::Css => css::lex_css(src, start),
        Mode::DesignToken => css::lex_design_token(src, start),
    }
}

/// Where the spaces, line breaks and comments that start at byte `start` end. No other lexer
/// runs, so text that isn't code, like a `/*`, costs nothing to look at.
pub(crate) fn blanks_end(src: Src<'_>, start: usize) -> usize {
    let bytes = src.text.as_bytes();
    let mut i = start;
    loop {
        if matches!(bytes.get(i), Some(b' ' | b'\t')) || line_break_at(bytes, i) {
            i += 1;
        } else if bytes[i..].starts_with(b"<!--") {
            i += scan_nested_comment(src, i).0;
        } else {
            return i;
        }
    }
}

/// Scans a nested `<!-- ... -->` comment starting at `start` (which must begin with `<!--`).
///
/// Returns `(byte_len, contains_newline, unclosed_error)`.
pub(crate) fn scan_nested_comment(src: Src<'_>, start: usize) -> (usize, bool, Option<Diagnostic>) {
    debug_assert!(src.text[start..].starts_with("<!--"));
    let close = src.end_of_nested_comment(start);
    let end = close.unwrap_or(src.text.len());
    let has_newline = src.text[start..end].contains('\n');
    let error = close
        .is_none()
        .then(|| src.error(S004 {}, start, start + 4));
    (end - start, has_newline, error)
}

/// Scans the comment as another language writes one, `// …`, `# …` or `/* … */`, that starts at byte `start`:
/// its length, whether it has a line break in it, and its error.
pub(crate) fn scan_refused_comment(src: Src<'_>, start: usize) -> (usize, bool, Diagnostic) {
    let bytes = src.text.as_bytes();
    let close = if bytes[start..].starts_with(b"/*") {
        src.end_of_block_comment(start)
    } else {
        (start..=bytes.len()).find(|&at| at == bytes.len() || line_break_at(bytes, at))
    };
    let end = close.unwrap_or(bytes.len());
    if let Some((word, place, len)) = word_behind_a_hash(&src.text[start..end]) {
        let error = Diagnostic::of_known_word(word, place, src.at(start, start + len));
        // What stands behind an attribute of Rust's may be code.
        let skipped = if place == Place::Import {
            end - start
        } else {
            len
        };
        return (skipped, false, error);
    }
    let error = refused_comment_error(src, start, end, close.is_some());
    (end - start, src.text[start..end].contains('\n'), error)
}

/// What `line`, which would be a comment by its `#`, starts with if that's a word of Rust or C, as its row in
/// the table of words has it, and how long it is.
fn word_behind_a_hash(line: &str) -> Option<(&'static str, Place, usize)> {
    if line.starts_with("#[derive(") {
        Some(("#[derive(…)]", Place::Declaration, line.find(']')? + 1))
    } else if line.starts_with("#[test]") {
        Some(("#[test]", Place::Declaration, "#[test]".len()))
    } else if line.starts_with("#include") {
        Some(("#include", Place::Import, "#include".len()))
    } else {
        None
    }
}

/// The error of the comment as another language writes one from byte `start` to byte `end`, marked at its sign.
/// `laros fix` writes it as a `<!-- -->` comment, except where it holds a part of one, or where its end isn't
/// certain, as of a `/*` that nothing closes. The text of such a one, up to the file's end, isn't looked at.
fn refused_comment_error(
    src: Src<'_>,
    start: usize,
    end: usize,
    is_end_certain: bool,
) -> Diagnostic {
    let written = &src.text[start..end];
    let (sign, body) = written.split_at(if written.starts_with('#') { 1 } else { 2 });
    let error = Diagnostic::of_known_word(sign, Place::Comment, src.at(start, start + sign.len()));
    if !is_end_certain || body.contains("<!--") || body.contains("-->") {
        return error;
    }
    let body = body
        .strip_suffix("*/")
        .filter(|_| sign == "/*")
        .unwrap_or(body);
    let right = match body.trim() {
        "" => String::from("<!---->"),
        body => format!("<!-- {body} -->"),
    };
    error.with_edit(Edit::safe_replace(src.at(start, end), right))
}

/// The error for a run of `ch`, a character that no token of the mode takes, from byte `start` to byte `end`,
/// which is skipped as `ERROR_CHAR` trivia (Language specification → Lexical structure → Source text). One that
/// nobody can see ([`is_invisible_char`]) is named by its code point, and `laros fix` writes what it looks like.
pub(crate) fn unexpected_char_error(
    src: Src<'_>,
    ch: char,
    start: usize,
    end: usize,
) -> Diagnostic {
    if !is_invisible_char(ch) {
        return visible_char_error(src, ch, start, end);
    }
    let code = format!("U+{:04X}", u32::from(ch));
    let (message, instead) = match ch {
        '\r' | '\u{2028}' | '\u{2029}' => (Message::from(S038::LineBreak { code }), "\n"),
        ch if ch.is_whitespace() && !ch.is_control() => (S038::Space { code }.into(), " "),
        _ => (S038::Invisible { code }.into(), ""),
    };
    let count = src.text[start..end].chars().count();
    src.fixable_error(message, (start, end), instead.repeat(count))
}

/// [`unexpected_char_error`] for one that everybody can see.
fn visible_char_error(src: Src<'_>, ch: char, start: usize, end: usize) -> Diagnostic {
    let found = src.quote(start, end);
    let left_over = Edit::unsafe_replace(src.at(start, end), "");
    match ch {
        '“' | '”' | '‘' | '’' => src.error(S037 { found }, start, end),
        '\\' => src
            .error(S002::Backslash {}, start, end)
            .with_edit(left_over),
        '$' if end - start == 1
            && let Some(name) = name_at(&src.text[end..]) =>
        {
            dollar_before_name(src, start, name)
        }
        '$' if end - start == 1 && src.text[end..].starts_with('"') => {
            Diagnostic::of_known_word("$", Place::Before, src.at(start, end))
        }
        _ => src
            .error(S002::OtherCharacter { found }, start, end)
            .with_edit(left_over),
    }
}

/// The error of the `$` at byte `start` in front of `name`: a word of Svelte's, like `$state`, or a name as PHP
/// writes one.
fn dollar_before_name(src: Src<'_>, start: usize, name: &str) -> Diagnostic {
    let end = start + "$".len() + name.len();
    if let Some(row) = words::row(&src.text[start..end], Place::Name) {
        return Diagnostic::of_word(row, &src.text[start..end], src.at(start, end));
    }
    let sign = (start, start + "$".len());
    src.fixable_error(S002::NameWithADollar { name }, sign, "")
}

/// The name that `text` starts with, if it does with one.
fn name_at(text: &str) -> Option<&str> {
    let end = text.find(|c| !is_in_name(c)).unwrap_or(text.len());
    let name = &text[..end];
    let is_name = !name.is_empty() && !name.starts_with(|c: char| c.is_numeric());
    is_name.then_some(name)
}

/// How many bytes the run of `ch` is long that `text` starts with.
pub(crate) fn run_of(text: &str, ch: char) -> usize {
    text.len() - text.trim_start_matches(ch).len()
}

#[inline]
pub(crate) fn ts(n: usize) -> TextSize {
    TextSize::try_from(n).expect("source file exceeds 4 GiB")
}

#[inline]
pub(crate) fn range_usize(start: usize, end: usize) -> TextRange {
    TextRange::new(ts(start), ts(end))
}
