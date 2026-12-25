//! What other languages write behind a value that may be `null`, and Laros has nothing alike for
//! (`S149`): the `!` of TypeScript's `user!.name`, which claims that there is one, and the `?.` of
//! JavaScript's `list?.[0]` and `run?.()`.
//!
//! **Laros tests such a value first, or says why it's there**: `if (user != null)`, or
//! `user.orBug("…")` (Language specification → Types → Nullable types, rule 4). Only a name or a field
//! path narrows with a test, so anything else needs a name before it. A `?.` stands before a member's
//! name and nothing else.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, NoteId, enough_to_show, messages::S149};

use crate::SyntaxKind;
use crate::parser::expr::assign_ops::at_assign_op;
use crate::parser::expr::atoms::is_primary_start;
use crate::parser::expr::code_to_write::{LEFT_OUT, code_of, code_since};
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::expr::parse_arg_list;
use crate::parser::expr::postfix::parse_index_suffix;
use crate::parser::{Checkpoint, CompletedMarker, Parser};

/// Whether the `!` at the cursor stands behind `value`, which it touches. Where it touches a value after
/// it too, as in `a!b`, it's that one's. Behind an element it's text: `<b>Hi</b>!`.
pub(super) fn at_claim(p: &mut Parser<'_>, value: CompletedMarker) -> bool {
    if !p.at(SyntaxKind::BANG) || p.blank_before_current() || value.kind(p) == SyntaxKind::ELEMENT {
        return false;
    }
    let mut next = 1;
    while p.nth(next) == SyntaxKind::BANG && p.nth_is_contiguous_with_prev(next) {
        next += 1;
    }
    let goes_on = matches!(
        p.nth(next),
        SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::LT
    );
    goes_on || !is_primary_start(p.nth(next)) || !p.nth_is_contiguous_with_prev(next)
}

/// Whether a `?.` stands at the cursor with a call's or an index's bracket behind it.
pub(super) fn at_chained_bracket(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::QUESTION_DOT)
        && matches!(p.nth(1), SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET)
        && !p.nth_break_before(1)
}

/// The signs of one chain of members, calls and indexes that Laros doesn't have.
///
/// They're [reported](Self::report) at the chain's end, since what stands behind it tells what may be
/// written: the target of an assignment holds no call.
#[derive(Debug)]
pub(super) struct NullSigns {
    found: Vec<NullSign>,
    /// The chain up to `read`, as Laros writes it: without the signs. `None` where it can't be shown.
    code: Option<String>,
    read: Option<TextSize>,
    /// What was read after this isn't in `code` yet.
    since: Checkpoint,
    /// The chain has a `?.` before a name, and ends where that finds `null`.
    may_end: bool,
}

/// A sign behind a value that may be `null`.
#[derive(Debug)]
struct NullSign {
    at: TextRange,
    value: Value,
    kind: Kind,
}

/// What a sign stands behind.
#[derive(Debug)]
struct Value {
    /// The value, as Laros writes it.
    code: String,
    /// It's a name or a field path, which a test narrows.
    narrows: bool,
}

#[derive(Debug)]
enum Kind {
    /// `!`, or several.
    Claim {
        /// The value and the sign, as they're written.
        whole: TextRange,
        /// Behind a literal, which is there, or `null`, which never is.
        of_literal: bool,
        /// Behind a chain that [may end](NullSigns::may_end) before it.
        may_end: bool,
    },
    /// `?.`, before `brackets`, which open with `open`.
    Chained { open: char, brackets: String },
}

impl NullSigns {
    /// None yet, in a chain whose first value was read since `start`.
    pub(super) const fn new(start: Checkpoint) -> Self {
        Self {
            found: Vec::new(),
            code: Some(String::new()),
            read: None,
            since: start,
            may_end: false,
        }
    }

    /// Records that a `?.` before a name goes on with the chain.
    pub(super) const fn note_optional_member(&mut self) {
        self.may_end = true;
    }

    /// Reads the [`!`](at_claim) at the cursor, behind `value`, and any others that touch it.
    pub(super) fn parse_claim(
        &mut self,
        p: &mut Parser<'_>,
        value: CompletedMarker,
    ) -> CompletedMarker {
        let of_literal = matches!(
            value.kind(p),
            SyntaxKind::LITERAL_EXPR | SyntaxKind::NULL_EXPR
        );
        let span = value.span(p);
        let whole = value.precede(p);
        let before = p.checkpoint();
        p.bump();
        while p.at(SyntaxKind::BANG) && !p.blank_before_current() {
            p.bump();
        }
        p.last_token_can_end_stmt = true;
        if let (Some(span), Some(at)) = (span, p.span_since(before)) {
            let value = self.value_before(p, at, span);
            let kind = Kind::Claim {
                whole: span.cover(at),
                of_literal,
                may_end: self.may_end,
            };
            self.found.push(NullSign { at, value, kind });
        }
        whole.complete(p, SyntaxKind::ERROR)
    }

    /// Reads the [`?.`](at_chained_bracket) at the cursor, behind `value`, and the call's or the
    /// index's brackets after it.
    pub(super) fn parse_chained(
        &mut self,
        p: &mut Parser<'_>,
        value: CompletedMarker,
    ) -> CompletedMarker {
        let at = p.current_range();
        let tested = value.span(p).map(|value| self.value_before(p, at, value));
        let whole = value.precede(p);
        p.bump();
        let value = whole.complete(p, SyntaxKind::ERROR);
        let inside = p.checkpoint();
        let is_call = p.at(SyntaxKind::L_PAREN);
        let read = if is_call {
            let call = value.precede(p);
            parse_arg_list(p);
            call.complete(p, SyntaxKind::CALL_EXPR)
        } else {
            parse_index_suffix(p, value)
        };
        if let Some(value) = tested {
            let (open, left_out) = if is_call {
                ('(', "(…)")
            } else {
                ('[', "[…]")
            };
            let brackets = code_since(p, inside).unwrap_or_else(|| left_out.to_owned());
            let kind = Kind::Chained { open, brackets };
            self.found.push(NullSign { at, value, kind });
        }
        read
    }

    /// The chain so far, whose code is `value`, before the sign `at`.
    fn value_before(&mut self, p: &Parser<'_>, at: TextRange, value: TextRange) -> Value {
        let from = self.read.unwrap_or(value.start());
        let text = &p.text()[TextRange::new(from, value.end())];
        let blank = TextSize::of(text) - TextSize::of(text.trim_start());
        let rest = TextRange::new(from + blank, value.end());
        self.code = self.code.take().and_then(|mut code| {
            // No message shows more.
            if !rest.is_empty() && enough_to_show(&code).len() == code.len() {
                code.push_str(&code_of(p, rest, self.since)?);
            }
            Some(code)
        });
        self.read = Some(at.end());
        self.since = p.checkpoint();
        let code = self.code.clone().unwrap_or_else(|| LEFT_OUT.to_owned());
        Value {
            narrows: is_path(&code),
            code,
        }
    }

    /// Reports the signs read so far. The cursor is behind the chain.
    pub(super) fn report(&mut self, p: &mut Parser<'_>) {
        if self.found.is_empty() {
            return;
        }
        let is_target = (at_assign_op(p, 0) && !p.in_condition())
            || matches!(
                p.current(),
                SyntaxKind::REFUSED_PLUS_PLUS | SyntaxKind::REFUSED_MINUS_MINUS
            );
        let end = p.last_token_range().map(TextRange::end);
        for sign in self.found.drain(..) {
            let is_whole_target = is_target && end == Some(sign.at.end());
            sign.report(p, is_target, is_whole_target);
        }
    }
}

impl NullSign {
    /// Reports the sign. `in_target` is where it's in what's assigned to, and `ends_target` where that
    /// ends with it, and is set whether it's `null` or not.
    fn report(self, p: &mut Parser<'_>, in_target: bool, ends_target: bool) {
        let Self { at, value, kind } = self;
        let Value {
            code: value,
            narrows,
        } = value;
        let text = |code: String| Arg::Text(code.into());
        let (sign, advice) = match kind {
            Kind::Claim {
                whole,
                of_literal,
                may_end,
            } => {
                let advice = if of_literal || ends_target {
                    write_instead(&value)
                } else if in_target && narrows {
                    Arg::Note(NoteId::TestForNull, [text(value)].into())
                } else if in_target {
                    Arg::Note(NoteId::NameAndTest, [].into())
                } else if narrows {
                    Arg::Note(NoteId::TestForNullOrBug, [text(value)].into())
                } else {
                    // Nothing to the right of a `?.` runs where that finds `null`, up to a parenthesis.
                    let value = if may_end { format!("({value})") } else { value };
                    Arg::Note(NoteId::NameAndTestOrBug, [text(value)].into())
                };
                (p.quote(whole), advice)
            }
            Kind::Chained { open, brackets } => {
                let advice = if narrows {
                    let written = format!("{value}{brackets}");
                    Arg::Note(
                        NoteId::TestForNullAndWrite,
                        [text(value), text(written)].into(),
                    )
                } else {
                    Arg::Note(NoteId::NameAndTestAndWrite, [text(brackets)].into())
                };
                (text(format!("?.{open}")), advice)
            }
        };
        p.error_at(
            S149 {
                word: sign,
                fix: advice,
            },
            at,
        );
    }
}

/// Whether `code` is a name, or a path of fields: "only a name or a field path narrows" (Language
/// specification → Expressions → is, rule 5).
pub(super) fn is_path(code: &str) -> bool {
    code.starts_with(|c: char| c.is_alphabetic() || c == '_')
        && code
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.'))
}
