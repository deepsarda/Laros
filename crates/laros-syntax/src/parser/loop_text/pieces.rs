//! The code of a header, token by token, for an error that writes the header anew. **A string is one
//! token**, with the holes in it, **and so is an element**, with its tags and all that's between them.
//! So nothing takes a `;` or an ` of ` in their text for the header's, and an error that quotes an
//! element has it as the person wrote it.

use std::borrow::Cow;
use std::ops::Range;

use laros_diagnostics::Change;

use crate::SyntaxKind;
use crate::lexer::{Lexed, Mode};
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, is_left_open, rest_of_string};
use crate::parser::cursor::Step;
use crate::parser::tag_starts::TagStarts;

use super::names::is_value_name;

/// Operators that the lexer of code has no one token for, or none that ends where it does in another
/// language: the `0.` of `0..3` is a number there. The longer of two that start alike stands first.
const SIGNS: [&str; 13] = [
    "..=", "..<", "...", "..", "->", "<-", ":=", "::", "<>", "<<", ">=", "?:", "--",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// A name, a keyword or a number.
    Word,
    /// A string, with its quotes.
    Text,
    /// An element, with its tags.
    Element,
    /// A string that nothing closes, with all that's after it.
    OpenText,
    /// A comment of another language.
    Comment,
    /// An operator, a bracket, or any other character.
    Sign,
}

/// A token of a header.
#[derive(Debug, Clone)]
pub(crate) struct Piece<'a> {
    pub(super) kind: Kind,
    /// As it's written, but for a string in quotes that Laros doesn't use, which is as Laros writes it.
    text: Cow<'a, str>,
    /// The blanks before it, with Laros's comments in them.
    before: &'a str,
    start: usize,
    end: usize,
}

impl Piece<'_> {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) const fn range(&self) -> Range<usize> {
        self.start..self.end
    }

    /// The blanks before it, on one line.
    pub(super) fn blanks(&self) -> &str {
        if self.is_on_new_line() {
            " "
        } else {
            self.before
        }
    }

    pub(super) fn is_on_new_line(&self) -> bool {
        self.before.contains('\n')
    }

    pub(super) fn is_number(&self) -> bool {
        self.text.starts_with(|c: char| c.is_ascii_digit())
    }

    /// The type of the value that it starts, where it shows that.
    pub(super) fn type_shown(&self) -> Option<&'static str> {
        match self.kind {
            Kind::Text => Some("string"),
            Kind::Element => Some("Markup"),
            _ => self.is_number().then_some("number"),
        }
    }

    pub(super) fn starts_value(&self) -> bool {
        match self.kind {
            Kind::Word => self.text() != "is",
            Kind::Text | Kind::Element | Kind::OpenText => true,
            Kind::Sign => matches!(self.text(), "(" | "[" | "!" | "-" | "$"),
            Kind::Comment => false,
        }
    }

    pub(super) fn ends_value(&self) -> bool {
        match self.kind {
            Kind::Word => self.text() != "is",
            Kind::Text | Kind::Element | Kind::OpenText => true,
            Kind::Sign => matches!(self.text(), ")" | "]" | "}" | "?"),
            Kind::Comment => false,
        }
    }
}

impl<'a> Parser<'a> {
    /// The tokens of the code in `range`.
    pub(in crate::parser) fn pieces_in(&mut self, range: Range<usize>) -> Vec<Piece<'a>> {
        let mut pieces = Vec::new();
        let mut tags = TagStarts::default();
        let mut at = range.start;
        while let Some(piece) = piece_at(self, at, range.end, &mut tags) {
            at = piece.end;
            pieces.push(piece);
        }
        pieces
    }

    /// The tokens of a loop's header in `range`, as Laros has them where only their spelling differs:
    /// PHP's names without their `$`, and a `.` for the `->` before its fields and C++'s. Java's
    /// lambda has a space before its own. The comments of other languages are left out, and so are a
    /// `)` whose `(` is missing and the `do` or `then` that ends a header.
    pub(in crate::parser) fn pieces_of_loop(&mut self, range: Range<usize>) -> Vec<Piece<'a>> {
        let mut pieces: Vec<Piece<'a>> = Vec::new();
        let mut blanks = None;
        for mut piece in self.pieces_in(range) {
            if piece.kind == Kind::Comment || piece.text() == "$" {
                blanks = blanks.or(Some(piece.before));
                continue;
            }
            piece.before = blanks.take().unwrap_or(piece.before);
            if piece.text() == "->" && piece.before.is_empty() {
                piece.text = Cow::Borrowed(".");
            }
            pieces.push(piece);
        }
        let header = Tokens::of(&pieces).without_extra_close();
        let mut before_word = ["do", "then"]
            .iter()
            .filter_map(|word| header.before(&[word]));
        // `of do` goes over a list called `do`.
        let kept = before_word
            .find(|before| before.0.len() > 2)
            .unwrap_or(header);
        let kept = kept.0.len();
        pieces.truncate(kept);
        pieces
    }
}

/// The first token at or after byte `at`, when the code ends at byte `end`. `tags` has read the code
/// before it, and goes on past it.
fn piece_at<'a>(
    p: &mut Parser<'a>,
    at: usize,
    end: usize,
    tags: &mut TagStarts,
) -> Option<Piece<'a>> {
    p.count_step(Step::Look);
    let text = &p.text()[..end];
    let start = blanks_end(text, at);
    let rest = &text[start..];
    let piece = |kind: Kind, len: usize| Piece {
        kind,
        text: Cow::Borrowed(&rest[..len]),
        before: &text[at..start],
        start,
        end: start + len,
    };
    let token = |kind: SyntaxKind, len: usize| Ahead {
        kind,
        start,
        end: start + len,
        break_before: text[at..start].contains('\n'),
    };
    if rest.starts_with('<') {
        let sign = token(SyntaxKind::LT, 1);
        if let Some(element_end) = p.end_of_element_within(end, sign, tags) {
            tags.pass(SyntaxKind::SLASH_GT);
            return Some(piece(Kind::Element, element_end - start));
        }
    }
    if let Some(sign) = SIGNS.iter().find(|sign| rest.starts_with(**sign)) {
        tags.pass(SyntaxKind::COMMA); // a value may follow each of them
        return Some(piece(Kind::Sign, sign.len()));
    }
    let lexed = p.lex_text(Mode::Code, start, Some(end));
    if let Some(trivia) = lexed.trivia.first() {
        let kind = if trivia.kind == SyntaxKind::COMMENT {
            Kind::Comment
        } else {
            Kind::Sign
        };
        return Some(piece(kind, trivia.len.into()));
    }
    let len = usize::from(lexed.token.len);
    tags.pass_token(p, token(lexed.token.kind, len));
    let mode = match lexed.token.kind {
        SyntaxKind::EOF => return None,
        SyntaxKind::STRING_OPEN => Mode::StringSingle,
        SyntaxKind::MULTILINE_STRING_OPEN => Mode::StringMulti,
        SyntaxKind::BAD_STRING if is_left_open(&rest[..len]) => {
            return Some(piece(Kind::OpenText, rest.len()));
        }
        SyntaxKind::BAD_STRING => {
            let written = piece(Kind::Text, len);
            let text = in_laros(&lexed).map_or(written.text, Cow::Owned);
            return Some(Piece { text, ..written });
        }
        _ => {
            let is_word = rest.starts_with(|c: char| c.is_alphanumeric() || c == '_');
            let kind = if is_word { Kind::Word } else { Kind::Sign };
            // The `.` of `0..3` is the operator's.
            let is_cut = is_word && rest[..len].ends_with('.') && rest[len..].starts_with('.');
            return Some(piece(kind, len - usize::from(is_cut)));
        }
    };
    let (string_end, is_closed) = rest_of_string(p, mode, start + len);
    Some(if is_closed && string_end <= end {
        piece(Kind::Text, string_end - start)
    } else {
        piece(Kind::OpenText, rest.len())
    })
}

/// Where the blanks at byte `at` of `text` end, with Laros's comments among them.
fn blanks_end(text: &str, at: usize) -> usize {
    let mut rest = &text[at..];
    loop {
        rest = rest.trim_start_matches([' ', '\t', '\r', '\n']);
        let comment = rest.strip_prefix("<!--").and_then(|rest| {
            let end = rest.find("-->")?;
            Some(&rest[end + "-->".len()..])
        });
        match comment {
            Some(after) => rest = after,
            None => return text.len() - rest.len(),
        }
    }
}

/// The string that `laros fix` writes for the one that `lexed` is.
fn in_laros(lexed: &Lexed) -> Option<String> {
    let edits = lexed.errors.iter().filter_map(|error| error.edit.as_ref());
    edits
        .flat_map(|edit| &edit.changes)
        .find_map(|change| match change {
            Change::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
}

/// Tokens that stand side by side in a header.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tokens<'p, 'a>(pub(super) &'p [Piece<'a>]);

impl<'p, 'a> Tokens<'p, 'a> {
    pub(super) const NONE: Self = Self(&[]);

    pub(crate) const fn of(pieces: &'p [Piece<'a>]) -> Self {
        Self(pieces)
    }

    pub(crate) const fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    /// The bytes it takes up.
    pub(super) fn len(self) -> usize {
        self.range().map_or(0, |range| range.len())
    }

    /// Where it stands.
    pub(crate) fn range(self) -> Option<Range<usize>> {
        let (first, last) = self.0.first().zip(self.0.last())?;
        Some(first.start..last.end)
    }

    /// It without a `)` at its end whose `(` is missing.
    pub(crate) fn without_extra_close(self) -> Self {
        let count = |bracket| {
            self.0
                .iter()
                .filter(|piece| piece.text() == bracket)
                .count()
        };
        let before = self.before(&[")"]).filter(|_| count(")") > count("("));
        before.unwrap_or(self)
    }

    /// What it is, on one line.
    pub(crate) fn written(self) -> String {
        let mut written = String::with_capacity(self.len());
        for (nth, piece) in self.0.iter().enumerate() {
            if nth > 0 {
                written.push_str(piece.blanks());
            }
            written.push_str(piece.text());
        }
        written
    }

    pub(super) fn is(self, tokens: &[&str]) -> bool {
        self.0.iter().map(Piece::text).eq(tokens.iter().copied())
    }

    /// What follows `tokens`, when it starts with them.
    pub(crate) fn after(self, tokens: &[&str]) -> Option<Self> {
        let (start, rest) = self.0.split_at_checked(tokens.len())?;
        Self(start).is(tokens).then_some(Self(rest))
    }

    /// What stands before `tokens`, when it ends with them.
    pub(crate) fn before(self, tokens: &[&str]) -> Option<Self> {
        let start = self.0.len().checked_sub(tokens.len())?;
        let (rest, end) = self.0.split_at(start);
        Self(end).is(tokens).then_some(Self(rest))
    }

    /// Whether one of `tokens` is in it, in brackets or not.
    pub(crate) fn holds(self, tokens: &[&str]) -> bool {
        self.0.iter().any(|piece| tokens.contains(&piece.text()))
    }

    /// Each token that stands in no brackets, with its place. The brackets themselves are among them.
    pub(super) fn outside_brackets(self) -> impl Iterator<Item = (usize, &'p Piece<'a>)> {
        let mut open = 0_usize;
        let pieces = self.0.iter().enumerate();
        pieces.filter(move |(_, piece)| match piece.text() {
            "(" | "[" | "{" => {
                open += 1;
                open == 1
            }
            ")" | "]" | "}" => {
                open = open.saturating_sub(1);
                open == 0
            }
            _ => open == 0,
        })
    }

    /// The place of the first of `tokens` outside brackets.
    pub(crate) fn find(self, tokens: &[&str]) -> Option<usize> {
        let mut outside = self.outside_brackets();
        let found = outside.find(|(_, piece)| tokens.contains(&piece.text()));
        found.map(|(at, _)| at)
    }

    /// What stands before the token at `at`, and after it.
    pub(super) fn around(self, at: usize) -> (Self, Self) {
        (Self(&self.0[..at]), Self(&self.0[at + 1..]))
    }

    /// What stands before the first `token` outside brackets, and after it.
    pub(super) fn split_once(self, token: &str) -> Option<(Self, Self)> {
        self.find(&[token]).map(|at| self.around(at))
    }

    /// The parts between each `token` outside brackets.
    pub(super) fn split(self, token: &str) -> Vec<Self> {
        let mut parts = Vec::new();
        let mut rest = self;
        while let Some((part, after)) = rest.split_once(token) {
            parts.push(part);
            rest = after;
        }
        parts.push(rest);
        parts
    }

    /// What stands between the brackets `open` and `close`, when that one pair is all of it.
    pub(super) fn inside(self, open: &str, close: &str) -> Option<Self> {
        let [first, inside @ .., last] = self.0 else {
            return None;
        };
        let is_pair = first.text() == open && last.text() == close;
        (is_pair && self.outside_brackets().count() == 2).then_some(Self(inside))
    }

    /// What the brackets that it starts with hold, and what follows them.
    pub(super) fn split_brackets(self) -> Option<(Self, Self)> {
        let mut outside = self.outside_brackets();
        let (_, open) = outside.next()?;
        let (close, _) = outside.next()?;
        let inside = self.0.get(1..close)?;
        matches!(open.text(), "(" | "[").then(|| (Self(inside), Self(&self.0[close + 1..])))
    }

    /// What `f(…)` is called with, when that's all of it and `f` is `name`.
    pub(super) fn args_of(self, name: &str) -> Option<Self> {
        self.after(&[name])?.inside("(", ")")
    }

    /// Whether it's a value by its name, or a field of one: `todos` or `user.todos`. It runs no
    /// code, however often it's read.
    pub(crate) fn is_path(self) -> bool {
        let path = self.after(&["self", "."]).unwrap_or(self);
        let is_named = |(nth, piece): (usize, &Piece<'_>)| match nth % 2 {
            0 => is_value_name(piece.text()),
            _ => piece.text() == ".",
        };
        path.0.len() % 2 == 1 && path.0.iter().enumerate().all(is_named)
    }

    /// Whether Laros writes it the same way: [a value by its name](Self::is_path), or one that's called
    /// or indexed with such values, with numbers, with strings, or with sums of these:
    /// `text.split(";")`.
    pub(super) fn is_path_with_calls(self) -> bool {
        /// What the tokens so far leave open.
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum After {
            /// A value has to follow.
            Operator,
            /// A value or the `)` has to.
            OpenParen,
            /// A name has to.
            Dot,
            /// More of the value may.
            Path,
            /// Nothing more of the value can.
            Literal,
        }
        let path = self.after(&["self", "."]).unwrap_or(self);
        let mut closers = Vec::new();
        let mut after = After::Operator;
        for piece in path.0 {
            let text = piece.text();
            let in_brackets = !closers.is_empty();
            let is_literal = matches!(piece.kind, Kind::Text | Kind::Element)
                || (piece.kind == Kind::Word && text.bytes().all(|byte| byte.is_ascii_digit()));
            after = match after {
                After::OpenParen if text == ")" => {
                    closers.pop();
                    After::Path
                }
                After::Operator | After::OpenParen if is_literal && in_brackets => After::Literal,
                After::Operator | After::OpenParen | After::Dot if is_value_name(text) => {
                    After::Path
                }
                After::Path if text == "." => After::Dot,
                After::Path if text == "(" => {
                    closers.push(")");
                    After::OpenParen
                }
                After::Path if text == "[" => {
                    closers.push("]");
                    After::Operator
                }
                After::Path | After::Literal if closers.last() == Some(&text) => {
                    closers.pop();
                    After::Path
                }
                After::Path | After::Literal
                    if closers.last() == Some(&")") && text == ","
                        || in_brackets && matches!(text, "+" | "-" | "*" | "/") =>
                {
                    After::Operator
                }
                _ => return false,
            };
        }
        after == After::Path && closers.is_empty()
    }
}
