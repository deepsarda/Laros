//! JavaScript's `c ? a : b` (`S059`), told from a `?` that passes an error up (Compiler → 10. The
//! front end → The lexers → Errors the lexer finds; Language specification → Expressions → Grammar).
//!
//! `load()?` is a whole value, so what stands after its `?` tells:
//!
//! - A value that can't go on after one, as in `c ? a : b`, with a `:` after it in the same
//!   statement, is JavaScript's.
//! - `(`, `[`, `-` and `<` do go on: `load()?(id: 1)` is a call. There the `:` alone tells, since
//!   no value is followed by one, or a tag, as in `c ? <b>Hi</b> : null`, which no value goes on with.
//!   Where a tag comes before the `:`, as in React's `c ? (<b>Hi</b>) : null`, the element alone is
//!   [read ahead](super::element_ahead) for the `:` after it. With more than an element there, as in
//!   `c ? (a && <b>Hi</b>) : null`, it's read as a call first, up to [its `:`](at_colon).
//! - **With a line break after the `?`, the `:` alone tells**, whatever stands below: `load() ?` may
//!   be a whole statement above one that holds markup.
//! - **In a map's key even that is right**: `{ c? - a: b }` is a map whose key is `c? - a`. A space
//!   before the `?`, which only JavaScript's is written with, tells there.

use std::collections::BTreeMap;

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::lexer::refused::StepUse;
use crate::parser::ahead::{CodeTokens, is_tag_after_lt, token_at};
use crate::parser::expr::choice::{Case, Form, Part, if_in_laros};
use crate::parser::expr::code_to_write::write_whole_in_advice;
use crate::parser::expr::misplaced_assign::refuse_assignments;
use crate::parser::expr::operators::is_prefix_op;
use crate::parser::expr::pratt::{ReadExpr, parse_rest_of_choice};
use crate::parser::expr::steps::as_all_of;
use crate::parser::expr::{
    at_cleanup, at_line_of_its_own, atoms, parse_expr, read_value_before_choice,
};
use crate::parser::foreign::at_colon_eq;
use crate::parser::tag_starts::{TagStarts, opens_element};
use crate::parser::{CodeFrom, CompletedMarker, Marker, Nest, Parser};

/// What was read ahead for the `?`s of the text.
#[derive(Debug, Default)]
pub(in crate::parser) struct QuestionScans {
    /// What stands after each `?` that a scan read.
    found: BTreeMap<CodeFrom, Found>,
    /// The last `?` that was read as an error's, with a call after it, and turned out to be
    /// JavaScript's: where it is, and where its `:` starts.
    read_as_call: Option<(TextRange, usize)>,
}

/// What a scan found after a `?`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    /// A `:` that belongs to nothing else.
    Colon,
    /// The same, after an element.
    ColonAfterElement,
    /// No `:` before its statement, its item or the bracket around it ends.
    Nothing,
    /// `</` or `/>`, which end a tag: `c ? <b>Hi</b> : null`.
    TagEnd,
    /// An element, and no `:` after it. One that's left open is read no further.
    Element,
}

impl Found {
    /// What was found after the `?` at byte `question`, when it's this, and the last element that the
    /// scan passed is at byte `element`.
    fn after(self, question: usize, element: Option<usize>) -> Self {
        match self {
            found if element.is_none_or(|element| element < question) => found,
            Self::Colon | Self::ColonAfterElement => Self::ColonAfterElement,
            Self::Nothing | Self::TagEnd | Self::Element => Self::Element,
        }
    }
}

/// A bracket a scan is inside, or the code around the first `?`.
#[derive(Debug)]
struct Level {
    /// The `?`s in it, by byte offset, with no `:` after them so far.
    waiting: Vec<usize>,
    /// A line break can end what stands in it.
    lines_end: bool,
}

/// Whether a `?` stands at the cursor, straight after a value, that is JavaScript's.
pub(super) fn at_ternary(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::QUESTION) {
        return false;
    }
    let next = p.nth(1);
    let goes_on = matches!(
        next,
        SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::MINUS | SyntaxKind::LT
    );
    if !goes_on && !atoms::is_primary_start(next) && !is_prefix_op(next) {
        return false;
    }
    if at_cleanup(p, 1) {
        return false; // `mount Chart chart = make()? cleanup { … }`
    }
    let after_next = usize::from(p.nth_range(1).end());
    // On the next line it's an element of its own, below a statement.
    if next == SyntaxKind::LT && !p.nth_break_before(1) && opens_element(p, after_next) {
        return true;
    }
    let in_key = goes_on && p.in_map_key() && !p.blank_before_current();
    let found = scan_from(p);
    if p.nth_break_before(1) {
        return matches!(found, Found::Colon | Found::ColonAfterElement) && !in_key;
    }
    match found {
        Found::Colon => !in_key,
        Found::TagEnd => next == SyntaxKind::LT && is_tag_after_lt(p, after_next),
        Found::ColonAfterElement | Found::Element => {
            !goes_on || (!in_key && at_element_and_colon(p))
        }
        Found::Nothing => false,
    }
}

/// Whether an element stands after the `?` at the cursor, in parentheses or not, on whatever line,
/// and a `:` straight after it. No statement and no argument goes on with that `:`.
fn at_element_and_colon(p: &mut Parser<'_>) -> bool {
    let from = usize::from(p.current_range().end());
    let mut token = token_at(p, Mode::Code, from);
    let mut parens = 0_usize;
    while token.kind == SyntaxKind::L_PAREN {
        parens += 1;
        token = token_at(p, Mode::Code, token.end);
    }
    if token.kind != SyntaxKind::LT || !is_tag_after_lt(p, token.end) {
        return false;
    }
    let Some(end) = p.end_of_element(token.start) else {
        return false;
    };
    let mut after = token_at(p, Mode::Code, end);
    while parens > 0 && after.kind == SyntaxKind::R_PAREN {
        parens -= 1;
        after = token_at(p, Mode::Code, after.end);
    }
    let is_colon_eq = p.text()[after.end..].starts_with('=');
    parens == 0 && after.kind == SyntaxKind::COLON && !is_colon_eq
}

/// [`at_ternary`] for a `?` straight after the type that a value is tested for. No call goes on with
/// a type, so a `(` after it tells as well: `x is Admin ? (<b>Hi</b>) : null`.
pub(crate) fn at_ternary_after_type(p: &mut Parser<'_>) -> bool {
    let at_paren =
        p.at(SyntaxKind::QUESTION) && p.nth(1) == SyntaxKind::L_PAREN && !p.nth_break_before(1);
    at_paren || at_ternary(p)
}

/// A `?` after a value, read as the one that passes an error up.
#[derive(Debug, Clone, Copy)]
pub(super) struct Question {
    range: TextRange,
    after_blank: bool,
}

/// Takes the `?` at the cursor after `value`, as the one that passes an error up.
pub(super) fn parse_question(
    p: &mut Parser<'_>,
    value: CompletedMarker,
) -> (CompletedMarker, Question) {
    let question = Question {
        range: p.current_range(),
        after_blank: p.blank_before_current(),
    };
    let wrap = value.precede(p);
    p.bump();
    (wrap.complete(p, SyntaxKind::TRY_EXPR), question)
}

/// Whether the `:` of JavaScript's conditional stands at the cursor, after `value`, what `question`
/// and the call after it were read as.
pub(super) fn at_colon(p: &mut Parser<'_>, value: CompletedMarker, question: Question) -> bool {
    p.at(SyntaxKind::COLON)
        && !at_colon_eq(p, 0)
        && value.kind(p) != SyntaxKind::TRY_EXPR
        && (question.after_blank || !p.in_map_key())
}

/// Keeps that the `:` at the cursor is [that of `question`](at_colon), for whoever read all before it.
pub(super) fn note_choice(p: &mut Parser<'_>, question: Question) {
    p.question_scans.read_as_call = Some((question.range, p.current_token_start()));
}

/// The `?` that was read as an error's, when the `:` at the cursor is [its own](note_choice).
fn question_of_colon(p: &mut Parser<'_>) -> Option<TextRange> {
    let (question, colon) = p.question_scans.read_as_call?;
    (colon == p.current_token_start()).then_some(question)
}

/// Whether `read`, a whole expression, is what JavaScript's conditional at the cursor tests.
pub(super) fn goes_on_as_ternary(p: &mut Parser<'_>, read: ReadExpr) -> bool {
    question_of_colon(p).is_some()
        || if read.ends_with_type {
            at_ternary_after_type(p)
        } else {
            at_ternary(p)
        }
}

/// Reads JavaScript's conditional after the test `first`, [at the cursor](goes_on_as_ternary): an error
/// node over all of it, with the next one in it where one follows the `:`, as in `a ? b : c ? d : e`.
/// However many there are, they're one choice, with one error at the first `?`.
pub(super) fn parse_ternary(p: &mut Parser<'_>, first: ReadExpr) -> ReadExpr {
    let is_statement = p.in_statement();
    let start = p.checkpoint();
    let mut opened = Vec::new();
    let mut cases = Vec::new();
    let mut mark = None;
    let mut tested = first;
    let last = loop {
        let (question, case) = parse_case(p, tested, &mut opened, is_statement);
        cases.push(case);
        mark.get_or_insert(question);
        // Behind a `:` at a line's end, the next statement is no value of it.
        if !p.eat(SyntaxKind::COLON) || at_line_of_its_own(p) {
            break None;
        }
        let from = p.checkpoint();
        let Some(read) = read_value_before_choice(p) else {
            break None;
        };
        if goes_on_as_ternary(p, read) {
            tested = read;
            continue;
        }
        let read = parse_rest_of_choice(p, read, from);
        let value = refuse_assignments(p, read);
        break branch(p, value, is_statement);
    };
    let form = Form::of(p, start, is_statement);
    let laros = if_in_laros(p, &cases, last, form);
    if let Some(mark) = mark {
        p.error_at(Code::S059, mark, [Arg::Text(laros.as_str().into())]);
    }
    let mut whole = first.whole;
    while let Some(outer) = opened.pop() {
        whole = outer.complete(p, SyntaxKind::ERROR);
    }
    if let (Some(mark), Some(whole)) = (mark, whole.span(p)) {
        write_whole_in_advice(p, whole, mark, &laros);
    }
    ReadExpr::operand(whole)
}

/// Reads the `?` at the cursor and the value after it, up to the `:`, in a node that starts with
/// `tested`, which is added to those `opened`. Gives back where the `?` stands too.
fn parse_case(
    p: &mut Parser<'_>,
    tested: ReadExpr,
    opened: &mut Vec<Marker>,
    is_statement: bool,
) -> (TextRange, Case) {
    if let (Some(question), Some(read)) = (question_of_colon(p), tested.whole.span(p)) {
        // The value was read as the arguments of a call.
        opened.push(tested.whole.precede(p));
        let test = TextRange::new(read.start(), question.start());
        let value = TextRange::new(question.end(), read.end());
        let [test, value] = [test, value].map(|part| Some(Part::in_range(p, part)));
        return (question, Case { test, value });
    }
    let test = Part::of(p, tested.whole);
    let question = p.current_range();
    opened.push(tested.whole.precede(p));
    p.bump(); // `?`
    let before_colon = p.ctx().map_key(p.nest.len());
    let value = p.with_ctx(before_colon, parse_expr);
    let value = value.and_then(|value| branch(p, value, is_statement));
    (question, Case { test, value })
}

/// `value`, straight after it was read as one of what a choice gives. In a statement a `++` that's all of it is
/// one too.
fn branch(p: &mut Parser<'_>, value: CompletedMarker, is_statement: bool) -> Option<Part> {
    if is_statement {
        as_all_of(p, value.span(p), StepUse::Statement);
    }
    Part::of(p, value)
}

/// What stands after the `?` at the cursor.
fn scan_from(p: &mut Parser<'_>) -> Found {
    let question = p.current_token_start();
    if let Some(&found) = p.question_scans.found.get(&p.code_from(question)) {
        return found;
    }
    let after = usize::from(p.current_range().end());
    let around = p.nest.last().map(|open| open.nest);
    let lines_end = !matches!(around, Some(Nest::Paren | Nest::Header | Nest::Bracket));
    // `load()?` at a line's end is a whole value. One written `c ?` there is most likely not, but
    // in a record the next line's `name:` is another field. In a map a `,` would stand before it. Nor
    // is a `?` on a line of its own: it goes on with the value above.
    let alone = p.current_break_before() && p.nth_break_before(1);
    let above_field = around == Some(Nest::Fields)
        && p.nth(1) == SyntaxKind::NAME
        && p.nth(2) == SyntaxKind::COLON;
    let whole = alone || above_field || !p.blank_before_current();
    let before = if whole {
        SyntaxKind::QUESTION
    } else {
        SyntaxKind::COLON
    };
    scan(p, question, CodeTokens::from(after), before, lines_end)
}

/// Reads `code`, from after the `?` at `question`, and keeps what it finds for each `?` it meets,
/// so no text is read again for one of them, however they nest. `before` is what the first token
/// goes on from, and `lines_end` tells whether a line break can end what stands there.
fn scan(
    p: &mut Parser<'_>,
    question: usize,
    mut code: CodeTokens,
    before: SyntaxKind,
    lines_end: bool,
) -> Found {
    let mut levels = vec![Level {
        waiting: vec![question],
        lines_end,
    }];
    let mut tags = TagStarts::after(before);
    // Where the last element starts that was passed.
    let mut element = None;
    let found = loop {
        let token = code.next(p);
        let depth = levels.len();
        let Some(level) = levels.last_mut() else {
            break Found::Nothing;
        };
        let ends = matches!(token.kind, SyntaxKind::COMMA | SyntaxKind::SEMI)
            || (level.lines_end && token.starts_another(tags.last()));
        if ends {
            keep(p, &mut level.waiting, Found::Nothing, element);
            if depth == 1 {
                break Found::Nothing;
            }
        }
        // What stands in an element is no code, and it goes on after it.
        if let Some(end) = p.end_of_element_in_code(token, &tags) {
            element = Some(token.start);
            code.at = end;
            tags.pass(SyntaxKind::SLASH_GT);
            continue;
        }
        match token.kind {
            SyntaxKind::QUESTION => level.waiting.push(token.start),
            SyntaxKind::COLON => {
                if let Some(question) = level.waiting.pop() {
                    let found = Found::Colon.after(question, element);
                    let question = p.code_from(question);
                    p.question_scans.found.insert(question, found);
                }
                if depth == 1 && level.waiting.is_empty() {
                    break Found::Colon;
                }
            }
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE
            | SyntaxKind::DOLLAR_L_BRACE => levels.push(Level {
                waiting: Vec::new(),
                lines_end: !matches!(token.kind, SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET),
            }),
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                keep(p, &mut level.waiting, Found::Nothing, element);
                levels.pop();
            }
            SyntaxKind::LT if code.touches(p, SyntaxKind::SLASH) => break Found::TagEnd,
            SyntaxKind::SLASH if code.touches(p, SyntaxKind::GT) => break Found::TagEnd,
            SyntaxKind::LT if tags.starts_tag(p, code.at) => break Found::Element,
            SyntaxKind::EOF => break Found::Nothing,
            _ => {}
        }
        tags.pass(CodeTokens::last_kind(token.kind));
    };
    for mut level in levels {
        keep(p, &mut level.waiting, found, element);
    }
    let found = found.after(question, element);
    let question = p.code_from(question);
    p.question_scans
        .found
        .get(&question)
        .copied()
        .unwrap_or(found)
}

/// Keeps `found` for each of the `waiting`, which wait no more. The last element passed is at byte
/// `element`.
fn keep(p: &mut Parser<'_>, waiting: &mut Vec<usize>, found: Found, element: Option<usize>) {
    for question in waiting.drain(..) {
        let found = found.after(question, element);
        let question = p.code_from(question);
        p.question_scans.found.insert(question, found);
    }
}
