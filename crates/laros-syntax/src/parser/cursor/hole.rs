//! One-line holes: a string's `${ }`, in both kinds of string, and the `@{ }` of a quoted
//! attribute value. The code in one sits on one line (Language specification → Lexical structure →
//! Literals → Strings; Compiler → 10. The front end → The parser → Recovery, rule 3).
//!
//! **While the cursor is in a hole, the lexer reads the hole's line and no more.** So every
//! production meets the line's end as it meets the end of the file, however deep in the hole it
//! stands and however far it looks ahead: a header, a bracket, an operator, an element. None of
//! them checks for the line itself.
//!
//! **What the code lacks where its line ends is the hole's mistake, said once at its opening**
//! (`S046`): the value after a `+`, a header's `(`, a bracket's close or an element's closing tag
//! may well stand on the next line, so "missing" and "never closed" would be wrong of them. A
//! hole whose code had another error before its line ended has had its one error.
//!
//! **One with a `"""` string in it that's closed on a line below is read as a whole**
//! ([`string_below`](super::string_below)), up to the end of its `}`'s line. That it isn't on one line is its
//! mistake then.
//!
//! **One left open may end before that**, after its value, where the text around it goes on to its quote
//! ([`hole_quote`](super::hole_quote)). Its `}` is missing there, and so that's what its error says
//! (`S021`).

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, Diagnostic, NoteId};

use crate::SyntaxKind;
use crate::lexer::{Lexed, Mode, leave_comments_end_open, range_usize, ts};
use crate::parser::event::Event;
use crate::parser::{Checkpoint, Parser, note};

/// How a hole ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HoleEnd {
    /// At its `}`.
    Closed,
    /// With its line, before its `}`.
    CutAtLine,
    /// Before another attribute, or the `/>`, of the start tag whose attribute it is: no code holds
    /// one, so its `}` never comes, and the tag goes on.
    TagGoesOn,
    /// Before its `}` for another reason: the file ended, or what stands there is of the text around
    /// the hole: a closing tag, or [what follows its value](Parser::end_of_hole_left_open).
    Open,
}

/// Where the text the cursor could read ended before it entered a hole.
#[derive(Debug, Clone, Copy)]
#[must_use = "leaving the hole gives it back"]
pub(crate) struct OuterEnd {
    end: Option<usize>,
    /// The hole ends before its line does.
    within_line: bool,
}

/// A one-line hole open around the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) struct OpenHole {
    /// Where its code starts.
    pub(super) code: usize,
    /// It's a one-line string's, read by the grammar: not an attribute's `@{ }`, a hole of a
    /// `"""` string, or one in text that's skipped.
    pub(super) in_string: bool,
}

/// Makes the comments before a token what they are in a hole, whose code ends with its line. `lexed` is
/// that token, and `text` ends where the hole's line does.
pub(super) fn end_comments_with_line(lexed: &mut Lexed, text: &str) {
    leave_out_open_comment(lexed);
    for error in &mut lexed.errors {
        if error.code == Code::S003 && takes_closing_quote(error, text) {
            leave_comments_end_open(error);
        }
    }
}

/// Leaves a comment that's open at the end of a hole's line out of `lexed`, the hole's end. The
/// comment spans the line break, or the end of the file, and a comment that spans lines counts as a
/// line break (Language specification → Lexical structure → Comments, rule 1): the code ends before
/// it, and it's no unclosed comment of the file.
///
/// A `/*` left open further up, which its tag or another `/*` ended, stays, with its error.
fn leave_out_open_comment(lexed: &mut Lexed) {
    let left_open = |error: &Diagnostic| matches!(error.code, Code::S004 | Code::S041);
    if lexed.token.kind == SyntaxKind::EOF && lexed.errors.last().is_some_and(left_open) {
        lexed.trivia.pop();
        lexed.errors.pop();
    }
}

/// Whether `comment`, the error of a comment as JavaScript writes one in a hole, is a `//` that most
/// likely took the quote that closes the text around the hole, as in `title="@{<b // c">`: a `"` is in
/// it, and none follows the hole's `}` after it. Where it was meant to end is a guess then, and a
/// `<!-- -->` around all of it would leave the text without its quote. `text` ends where the hole's
/// line does.
fn takes_closing_quote(comment: &Diagnostic, text: &str) -> bool {
    let Some(range) = comment.anchor.direct_range() else {
        return false;
    };
    let (written, after) = (&text[range], &text[usize::from(range.end())..]);
    let quote_follows = || {
        let next = after.split_once('"');
        next.is_some_and(|(code, _)| code.contains('}'))
    };
    written.starts_with("//") && written.contains('"') && !quote_follows()
}

/// Where `quote` first stands in `text` with no `\` before it.
pub(super) fn find_unescaped(text: &str, quote: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(at) = text[from..].find(['\\', '"']).map(|at| from + at) {
        if text[at..].starts_with(quote) {
            return Some(at);
        }
        // Past the quote mark, or the `\` and the character it escapes.
        let escaped = text[at..].starts_with('\\');
        let rest = &text[at + 1..];
        let next = rest.chars().next().filter(|_| escaped);
        from = at + 1 + next.map_or(0, char::len_utf8);
    }
    None
}

impl Parser<'_> {
    /// Reads the code of a one-line hole with `code`, from after its opening token.
    pub(crate) fn one_line_hole<R>(&mut self, code: impl FnOnce(&mut Self) -> R) -> R {
        let outer = self.enter_hole(None);
        let result = code(self);
        self.leave_hole(outer);
        result
    }

    /// [`Self::one_line_hole`] of a hole left open before byte `end`, where text starts that's
    /// certainly none of its code. The text around the hole goes on there.
    pub(crate) fn hole_before<R>(&mut self, end: usize, code: impl FnOnce(&mut Self) -> R) -> R {
        let outer = self.enter_hole(Some(end));
        let result = code(self);
        self.leave_hole(outer);
        result
    }

    /// [`Self::hole_before`] of a hole [left open](Self::end_of_hole_left_open) whose value ends before byte
    /// `end`. The missing `}` is its one error, which the caller reports, so whatever else is wrong in
    /// the value isn't.
    pub(crate) fn hole_left_open(&mut self, end: usize, code: impl FnOnce(&mut Self)) {
        let (start, before) = (self.offset, self.checkpoint());
        let ((), swallowed) = self.quietly(|p| p.hole_before(end, code));
        self.report_unless_said(swallowed, true);
        self.cover_beside_comments(range_usize(start, self.offset), before);
    }

    /// [`Self::one_line_hole`] of a one-line string, whose `}` may stand on a later line
    /// ([`Self::late_hole_close`]).
    pub(crate) fn string_hole<R>(&mut self, code: impl FnOnce(&mut Self) -> R) -> R {
        self.one_line_hole(|p| {
            if let Some(hole) = p.holes.last_mut() {
                hole.in_string = true;
            }
            code(p)
        })
    }

    /// Enters a one-line hole, whose opening token was just read: the text ends before byte `end`, or
    /// with the hole's line. For one that's closed [on a line below](super::string_below), that's the line
    /// of its `}`.
    pub(crate) fn enter_hole(&mut self, end: Option<usize>) -> OuterEnd {
        let own_end =
            end.unwrap_or_else(|| match self.close_of_hole_below(self.offset, self.mode) {
                Some(close) => self.end_of_line_at(close),
                None => self.end_of_line().min(self.text_end()),
            });
        self.holes.push(OpenHole {
            code: self.offset,
            in_string: false,
        });
        let outer = OuterEnd {
            end: self.hole_end,
            within_line: end.is_some(),
        };
        self.end_text_at(Some(own_end));
        outer
    }

    /// Leaves a hole, giving back the text around it. When that's another hole, it ends with the line that
    /// the cursor came to, if that's further down than its own: a string inside it may have gone on below
    /// ([`Self::skip_to_late_close`]).
    pub(crate) fn leave_hole(&mut self, outer: OuterEnd) {
        self.holes.pop();
        let own_end = self.hole_end.filter(|_| !outer.within_line);
        self.end_text_at(outer.end.map(|end| own_end.map_or(end, |own| own.max(end))));
    }

    /// Has the text end at byte `end`, or where the file does.
    fn end_text_at(&mut self, end: Option<usize>) {
        if self.hole_end != end {
            self.hole_end = end;
            self.drop_lookahead();
        }
    }

    /// Whether the cursor is in a one-line hole.
    pub(crate) const fn in_one_line_hole(&self) -> bool {
        self.hole_end.is_some()
    }

    /// Whether the line of the hole around the cursor ends at the cursor.
    pub(crate) fn at_hole_end(&mut self) -> bool {
        self.hole_end.is_some() && self.raw_token(0).0 == SyntaxKind::EOF
    }

    /// Whether what the cursor stands in, left open, ends only because its hole's line does.
    /// It's a mistake found, and the hole reports it ([`Self::report_cut_hole`]).
    pub(crate) fn ends_with_its_hole(&mut self) -> bool {
        let ends = self.at_hole_end();
        if ends {
            self.count_mistake();
        }
        ends
    }

    /// Reports the hole opened at `open`, which ended before its `}`, unless something in it, since
    /// `before`, had an error already: one mistake, one message. An error that's dropped with the
    /// text it's in, which was skipped, is none, and neither is that of a comment whose end is known.
    pub(crate) fn report_cut_hole(&mut self, open: TextRange, around: Mode, before: Checkpoint) {
        // What follows the hole's line is no code of the hole's, so a comment left open in the hole
        // doesn't take it.
        if self.hole_end.is_none() && self.text()[self.end_of_line()..].trim_start().is_empty() {
            self.note_text_end_inside_opening();
        }
        if !self.reports_error_since(before, open.start()) {
            let (code, args) = self.error_of_cut_hole(open, around);
            self.error_at(code, open, args);
        }
    }

    /// Reports the hole opened at `open`, whose `}` was read, when that stands [on a line
    /// below](super::string_below): unless something in it, since `before`, had an error already.
    pub(crate) fn report_hole_over_lines(
        &mut self,
        open: TextRange,
        around: Mode,
        before: Checkpoint,
    ) {
        let code = open.end().into();
        let is_over_lines = self.close_of_hole_below(code, around).is_some();
        if is_over_lines && !self.reports_error_since(before, open.start()) {
            self.error_at(Code::S046, open, [self.quote(open)]);
        }
    }

    /// The error of the hole opened at `open`, which ended before its `}`, with the error's arguments:
    /// that this `}` is missing, or that it isn't on the hole's line.
    pub(super) fn error_of_cut_hole(&self, open: TextRange, around: Mode) -> (Code, Vec<Arg>) {
        let code = open.end().into();
        if self.end_of_hole_left_open(code, around).is_some() {
            (Code::S021, vec![self.quote(open), note(NoteId::CloseHole)])
        } else {
            (Code::S046, vec![self.quote(open)])
        }
    }

    /// Goes on, after a hole cut at its line, with the string or the quoted value around it:
    /// takes the text up to its `quote` or to the line's end, whichever comes first, as one token
    /// of `kind`. Returns whether the quote is there.
    ///
    /// The hole's code read all of the line it could, so only spaces and a comment that runs to
    /// the line's end are left, and a `${` in that comment opens nothing. The quote is no part of
    /// the comment: in `"${a // b}"` it closes the string, which is what its writer meant. In a
    /// string, one after a `\` is text, as everywhere else in it.
    pub(crate) fn bump_text_after_cut_hole(&mut self, kind: SyntaxKind, quote: &str) -> bool {
        let (start, line_end) = (self.offset, self.end_of_line());
        let rest = &self.text()[start..line_end];
        let quote_at = if kind == SyntaxKind::STRING_TEXT {
            find_unescaped(rest, quote)
        } else {
            rest.find(quote)
        };
        self.bump_text_to(kind, start + quote_at.unwrap_or(rest.len()));
        quote_at.is_some()
    }

    /// Takes the text from the cursor to byte `end`, if there is any, as one token of `kind`,
    /// whatever the lexer would make of it. It isn't asked: a mode of text reads on to its line's
    /// end, which would be read again for each value on it that has no quotes.
    pub(crate) fn bump_text_to(&mut self, kind: SyntaxKind, end: usize) {
        let start = self.offset;
        if start < end {
            self.events.push(Event::Token {
                kind,
                len: ts(end - start),
            });
            self.last_token_can_end_stmt = kind.can_end_statement();
            self.consumed.push(kind, start, end);
            self.set_offset(end);
        }
    }
}
