//! A string's value: the one decoder of string text, for every stage that reads one
//! (Language specification → Lexical structure → Literals → Strings).

use laros_diagnostics::{Arg, Code, NoteId};

use crate::ast::{AstNode, StringExpr, StringInterp};
use crate::lexer::{closes_refused_string, from_its_quote, is_address};
use crate::{SyntaxElement, SyntaxKind};

/// One piece of a string's value, in order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StringPart {
    /// Text, its escapes decoded and, in a `"""` string, its shared indentation removed.
    /// Two pieces of text are never next to each other.
    Text(String),
    /// An `@{…}` hole.
    Hole(StringInterp),
}

/// A `"""` string's layout mistake (Language specification → Lexical structure → Literals →
/// Strings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MultilineStringError {
    /// Text follows the opening `"""` on its line (`S030`).
    TextAfterOpening,
    /// Text precedes the closing `"""` on its line (`S063`).
    TextBeforeClosing,
    /// Line `line` of the string, counting the opening's as line 1, is indented with
    /// `indent`, and line `first_line` with `first_indent`, so they share no indentation
    /// (`S064`).
    MixedIndentation {
        line: u32,
        indent: Indent,
        first_line: u32,
        first_indent: Indent,
    },
}

/// The character a line's indentation differs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Indent {
    Tab,
    Spaces,
}

impl Indent {
    fn of(c: char) -> Self {
        if c == '\t' { Self::Tab } else { Self::Spaces }
    }

    fn note(self) -> Arg {
        let id = match self {
            Self::Tab => NoteId::ATab,
            Self::Spaces => NoteId::Spaces,
        };
        Arg::Note(id, [].into())
    }
}

impl MultilineStringError {
    /// Its code, and the arguments its message takes.
    #[must_use]
    pub fn code_and_args(self) -> (Code, Box<[Arg]>) {
        match self {
            Self::TextAfterOpening => (Code::S030, [].into()),
            Self::TextBeforeClosing => (Code::S063, [].into()),
            Self::MixedIndentation {
                line,
                indent,
                first_line,
                first_indent,
            } => (
                Code::S064,
                [
                    Arg::Count(line),
                    indent.note(),
                    Arg::Count(first_line),
                    first_indent.note(),
                ]
                .into(),
            ),
        }
    }
}

/// What a string's text means.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StringValue {
    pub parts: Vec<StringPart>,
    /// The layout mistakes of a `"""` string. An unclosed `"""` has none: its own error is
    /// the one.
    pub errors: Vec<MultilineStringError>,
}

impl StringValue {
    /// Whether the string has an `@{…}` hole.
    #[must_use]
    pub fn has_holes(&self) -> bool {
        self.parts
            .iter()
            .any(|part| matches!(part, StringPart::Hole(_)))
    }

    /// The text of the string, its holes left out.
    #[must_use]
    pub fn plain_text(&self) -> String {
        let mut out = String::new();
        for part in &self.parts {
            if let StringPart::Text(text) = part {
                out.push_str(text);
            }
        }
        out
    }
}

impl StringExpr {
    /// Whether its text has an escape in it. Its [value](Self::value) doesn't tell: `\{` is a `{` there.
    #[must_use]
    pub fn has_escapes(&self) -> bool {
        let mut parts = self.syntax().children_with_tokens();
        parts.any(|part| part.kind() == SyntaxKind::STRING_ESCAPE)
    }

    /// The string's value: its escapes decoded, the quotes of a refused `'…'` or `` `…` ``
    /// string removed, and a `"""` string's lines laid out by its rules.
    #[must_use]
    pub fn value(&self) -> StringValue {
        let mut is_multiline = false;
        let mut is_closed = false;
        let mut pieces = Pieces::default();
        for element in self.syntax().children_with_tokens() {
            match element {
                SyntaxElement::Token(token) => {
                    #[expect(
                        clippy::wildcard_enum_match_arm,
                        reason = "the other tokens of a string are its quotes"
                    )]
                    match token.kind() {
                        SyntaxKind::MULTILINE_STRING_OPEN => is_multiline = true,
                        SyntaxKind::MULTILINE_STRING_CLOSE => is_closed = true,
                        SyntaxKind::STRING_TEXT => pieces.text(token.text()),
                        SyntaxKind::STRING_ESCAPE => pieces.escape(token.text()),
                        // One in backticks may have several lines, whose breaks are `\n` as in a
                        // `"""` string.
                        SyntaxKind::BAD_STRING => {
                            pieces.text(&strip_refused_quotes(token.text()).replace("\r\n", "\n"))
                        }
                        _ => {}
                    }
                }
                SyntaxElement::Node(node) => {
                    if let Some(hole) = StringInterp::cast(node) {
                        pieces.0.push(Piece::Hole(hole));
                    }
                }
            }
        }
        if is_multiline && is_closed {
            let (parts, errors) = lay_out_lines(pieces.0);
            StringValue { parts, errors }
        } else {
            StringValue {
                parts: decode(pieces.0),
                errors: Vec::new(),
            }
        }
    }
}

/// A piece of a string before its lines are laid out. An escape stays apart from text
/// until then, so `\n` written as an escape never breaks a line or changes indentation.
#[derive(Debug, Clone)]
enum Piece {
    Text(String),
    Escape(String),
    Hole(StringInterp),
}

#[derive(Debug, Default)]
struct Pieces(Vec<Piece>);

impl Pieces {
    fn text(&mut self, text: &str) {
        push_text(&mut self.0, text);
    }

    fn escape(&mut self, raw: &str) {
        self.0.push(Piece::Escape(raw.to_owned()));
    }
}

fn push_text(out: &mut Vec<Piece>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(Piece::Text(last)) = out.last_mut() {
        last.push_str(text);
    } else {
        out.push(Piece::Text(text.to_owned()));
    }
}

/// The value of laid-out pieces: escapes decoded, and text joined.
fn decode(pieces: Vec<Piece>) -> Vec<StringPart> {
    let mut out: Vec<StringPart> = Vec::new();
    for piece in pieces {
        let text = match piece {
            Piece::Text(text) => text,
            Piece::Escape(raw) => decode_escape(&raw),
            Piece::Hole(hole) => {
                out.push(StringPart::Hole(hole));
                continue;
            }
        };
        if text.is_empty() {
            continue;
        }
        if let Some(StringPart::Text(last)) = out.last_mut() {
            last.push_str(&text);
        } else {
            out.push(StringPart::Text(text));
        }
    }
    out
}

/// The text inside a refused string, in single, backtick or typographic quotes, which is read as a
/// string. An [address](is_address) without its quotes is all text.
fn strip_refused_quotes(raw: &str) -> &str {
    if is_address(raw) {
        return raw;
    }
    let mut inside = from_its_quote(raw).chars();
    match (inside.next(), inside.next_back()) {
        (Some(open), Some(last)) if closes_refused_string(open, last) => inside.as_str(),
        _ => raw,
    }
}

/// Decodes one escape (`\\`, `\"`, `\@`, `\{`, `\}`, `\n`, `\r`, `\t`, `\0`, `\u{…}`). One the lexer
/// already refused keeps its text.
fn decode_escape(raw: &str) -> String {
    match raw {
        r"\\" => String::from("\\"),
        r#"\""# => String::from("\""),
        r"\@" => String::from("@"),
        r"\{" => String::from("{"),
        r"\}" => String::from("}"),
        r"\n" => String::from("\n"),
        r"\r" => String::from("\r"),
        r"\t" => String::from("\t"),
        r"\0" => String::from("\0"),
        other => other
            .strip_prefix(r"\u{")
            .and_then(|s| s.strip_suffix('}'))
            .filter(|hex| (1..=6).contains(&hex.len()))
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
            .and_then(char::from_u32)
            .map_or_else(|| other.to_owned(), String::from),
    }
}

/// Lays out a closed `"""` string's lines (Language specification → Lexical structure →
/// Literals → Strings → Multi-line strings):
/// 1. The opening `"""` ends its line: only spaces and tabs may follow it.
/// 2. The closing `"""` starts its line, and its indentation counts as shared.
/// 3. A line of only spaces and tabs is blank: it shares nothing, and is empty.
/// 4. Indentation is compared a character at a time: a tab against spaces shares nothing,
///    and is an error.
/// 5. The line break before the closing `"""` is dropped; every other becomes `\n`.
/// 6. Spaces and tabs at the end of a line stay.
fn lay_out_lines(pieces: Vec<Piece>) -> (Vec<StringPart>, Vec<MultilineStringError>) {
    let mut errors = Vec::new();
    let mut lines = split_lines(pieces);

    if lines.len() <= 1 {
        errors.push(MultilineStringError::TextAfterOpening);
        return (decode(lines.into_iter().flatten().collect()), errors);
    }

    let first_line = lines.remove(0);
    if !is_blank(&first_line) {
        errors.push(MultilineStringError::TextAfterOpening);
    }

    let closing_line = lines.pop().unwrap_or_default();
    let closing_indent = if is_blank(&closing_line) {
        indent_of(&closing_line)
    } else {
        errors.push(MultilineStringError::TextBeforeClosing);
        String::new()
    };

    // Each non-blank line's indentation with its line number in the string, the opening
    // line being line 1, then the closing line's.
    let mut indents: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| !is_blank(line))
        .map(|(idx, line)| (idx + 2, indent_of(line)))
        .collect();
    indents.push((lines.len() + 2, closing_indent));
    let (shared, mismatch) = shared_indent(&indents);
    errors.extend(mismatch);

    let mut out: Vec<Piece> = Vec::new();
    let last = lines.len();
    for (idx, mut line) in lines.into_iter().enumerate() {
        if !is_blank(&line) {
            strip_leading_chars(&mut line, shared);
            out.extend(line);
        }
        if idx + 1 < last {
            push_text(&mut out, "\n");
        }
    }
    (decode(out), errors)
}

/// Splits pieces into lines at their line breaks, `\n` and `\r\n` (Language specification →
/// Lexical structure → Source text): a `\r` with no `\n` after it is a character of its line.
/// No text piece of a line holds a line break.
fn split_lines(pieces: Vec<Piece>) -> Vec<Vec<Piece>> {
    let mut lines: Vec<Vec<Piece>> = vec![Vec::new()];
    for piece in pieces {
        let Piece::Text(text) = piece else {
            lines.last_mut().expect("lines is never empty").push(piece);
            continue;
        };
        let normalized = text.replace("\r\n", "\n");
        for (idx, segment) in normalized.split('\n').enumerate() {
            if idx > 0 {
                lines.push(Vec::new());
            }
            push_text(lines.last_mut().expect("lines is never empty"), segment);
        }
    }
    lines
}

/// How many leading characters every line in `indents` shares, and the error of the first
/// line whose indentation mixes a tab with spaces against the first line's.
fn shared_indent(indents: &[(usize, String)]) -> (usize, Option<MultilineStringError>) {
    let Some(((first_no, first), rest)) = indents.split_first() else {
        return (0, None);
    };
    let mut prefix: Vec<char> = first.chars().collect();
    let mut mismatch = None;
    for (line_no, indent) in rest {
        let matched = prefix
            .iter()
            .zip(indent.chars())
            .take_while(|&(&a, b)| a == b)
            .count();
        if mismatch.is_none()
            && let Some(theirs) = indent.chars().nth(matched)
            && let Some(&ours) = prefix.get(matched)
        {
            let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
            mismatch = Some(MultilineStringError::MixedIndentation {
                line: count(*line_no),
                indent: Indent::of(theirs),
                first_line: count(*first_no),
                first_indent: Indent::of(ours),
            });
        }
        prefix.truncate(matched);
    }
    (prefix.len(), mismatch)
}

fn is_blank(line: &[Piece]) -> bool {
    line.iter().all(|piece| match piece {
        Piece::Text(text) => text.bytes().all(|b| b == b' ' || b == b'\t'),
        Piece::Escape(_) | Piece::Hole(_) => false,
    })
}

fn indent_of(line: &[Piece]) -> String {
    let mut out = String::new();
    for piece in line {
        let Piece::Text(text) = piece else {
            return out;
        };
        let indent = text.len() - text.trim_start_matches([' ', '\t']).len();
        out.push_str(&text[..indent]);
        if indent < text.len() {
            return out;
        }
    }
    out
}

/// Removes the first `count` characters of a line, all of them spaces or tabs.
fn strip_leading_chars(line: &mut Vec<Piece>, mut count: usize) {
    for piece in line.iter_mut() {
        if count == 0 {
            break;
        }
        let Piece::Text(text) = piece else {
            break;
        };
        let cut = text
            .char_indices()
            .nth(count)
            .map_or(text.len(), |(byte, _)| byte);
        count -= text[..cut].chars().count();
        text.drain(..cut);
    }
    line.retain(|piece| !matches!(piece, Piece::Text(text) if text.is_empty()));
}
