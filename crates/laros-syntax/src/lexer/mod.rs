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
use laros_diagnostics::{
    Anchor, Arg, Code, Diagnostic, Edit, Message, NoteId,
    messages::{S002, S003, S004, S037, S038, S039, S040, S041, S042},
};
use smallvec::SmallVec;

use crate::SyntaxKind;

pub(crate) use address::is_address;
pub(crate) use code::{
    closes_refused_string, format_string_in_laros, from_its_quote, refused, string_of,
    type_args_start,
};
pub(crate) use comment_ends::CommentEnds;
pub(crate) use hole::{escape_len, holds_hole, starts_hole};
pub(crate) use markup::{
    AtKeyword, BareHeader, CommentEnd, ELSE_IFS, WORDS_BEFORE_VALUES, bare_header, else_if_word,
    ends_at_keyword, one_word_else_if, quoted_word_end, refused_comment_end, starts_at_keyword,
    starts_tag, starts_tag_in_code, tag_name_len,
};
pub(crate) use units::SaidUnit;
pub use units::{DurationUnit, SizeUnit, Unit};

/// The lexer modes the parser drives. A string has two, single-line and multi-line, so lexing one
/// needs no state (The lexers → Eight modes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Default code mode: names, 28 keywords, literals, operators, `@`.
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

/// Scans a refused `// ...` single-line comment starting at `start` up to (not including) EOL.
pub(crate) fn scan_refused_line_comment(src: Src<'_>, start: usize) -> (usize, Diagnostic) {
    let bytes = src.text.as_bytes();
    debug_assert!(bytes[start..].starts_with(b"//"));
    let mut i = start + 2;
    while i < bytes.len() && !line_break_at(bytes, i) {
        i += 1;
    }
    let err = refused_comment_error(src, (start, i), &src.text[start + 2..i], true);
    (i - start, err)
}

/// Scans a refused `/* ... */` block comment starting at `start`.
pub(crate) fn scan_refused_block_comment(src: Src<'_>, start: usize) -> (usize, bool, Diagnostic) {
    debug_assert!(src.text[start..].starts_with("/*"));
    let close = src.end_of_block_comment(start);
    let end = close.unwrap_or(src.text.len());
    let has_newline = src.text[start..end].contains('\n');
    let body_end = close.map_or(end, |close| close - "*/".len());
    let body = &src.text[start + "/*".len()..body_end];
    let error = refused_comment_error(src, (start, end), body, close.is_some());
    (end - start, has_newline, error)
}

/// The error for a `//` or `/* */` comment spanning `start..end`, whose text is `body`. `laros
/// fix` rewrites it as a `<!-- -->` comment only when that's safe: `S003`. Otherwise the
/// fix line says what to write by hand: where a `/*` never closed was meant to end is a guess
/// (`S041`), and inside a comment a `<!--` opens another one and a `-->` ends it early (`S042`).
fn refused_comment_error(
    src: Src<'_>,
    (start, end): (usize, usize),
    body: &str,
    closed: bool,
) -> Diagnostic {
    let body = body.trim();
    let opener = src.quote(start, start + 2);
    if !closed {
        return src.error(S041 { sign: opener }, start, end);
    }
    if body.contains("<!--") || body.contains("-->") {
        return src.error(S042 { sign: opener }, start, end);
    }
    let written = if body.is_empty() {
        String::from("<!---->")
    } else {
        format!("<!-- {body} -->")
    };
    let message = S003 {
        sign: opener,
        fix: NoteId::PutInCommentMarks,
    };
    src.fixable_error(message, (start, end), written)
}

/// Makes `error`, if it's a comment's `S003`, that of one whose end is a guess: a `<!-- -->` around all of
/// it might hold code. So `laros fix` leaves it alone, and the advice says to close it where it ends.
pub(crate) fn leave_comments_end_open(error: &mut Diagnostic) {
    if error.code() == Code::S003
        && let Some(sign) = error.message.word("sign").cloned()
    {
        let fix = NoteId::PutInCommentMarksWhereItEnds;
        error.message = S003 { sign, fix }.into();
        error.edit = None;
    }
}

/// The error for a character no token of the mode takes, skipped as `ERROR_CHAR` trivia
/// (Language specification → Lexical structure → Source text). A visible one is quoted; an
/// invisible one ([`is_invisible_char`], which diagnostics print the same way) is named by its
/// code point, with what kind of character it is.
pub(crate) fn unexpected_char_error(
    src: Src<'_>,
    ch: char,
    start: usize,
    end: usize,
) -> Diagnostic {
    let code = format!("{:04X}", ch as u32);
    let of_control = |code, what| src.error(S038 { code, what }, start, end);
    let of_space = |code, what| src.error(S039 { code, what }, start, end);
    match ch {
        '“' | '”' | '‘' | '’' => src.error(
            S037 {
                found: src.quote(start, end),
            },
            start,
            end,
        ),
        '\r' => src.error(S040 {}, start, end),
        c if !is_invisible_char(c) => src.error(
            S002 {
                found: src.quote(start, end),
            },
            start,
            end,
        ),
        '\u{00A0}' => of_space(code, NoteId::NonBreakingSpace),
        '\0' => of_control(code, NoteId::NulCharacter),
        // Only a file's first character is a byte-order mark (Compiler → 10. The front end → The
        // lexers → Errors the lexer finds).
        '\u{FEFF}' => of_control(code, NoteId::MisplacedByteOrderMark),
        c if c.is_control() => of_control(code, NoteId::ControlCharacter),
        c if c.is_whitespace() => of_space(code, NoteId::SpaceCharacter),
        // The rest print as nothing: quoting one would show an empty pair of quotes.
        _ => of_control(code, NoteId::InvisibleCharacter),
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
