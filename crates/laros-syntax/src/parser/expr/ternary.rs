//! JavaScript's `c ? a : b` (`S059`), told from a `?` that passes an error up (Compiler → 10. The
//! front end → The lexers → Errors the lexer finds; Language specification → Expressions → Grammar).
//!
//! `load()?` is a whole value, so what stands after its `?` tells:
//!
//! - A value that can't go on after one, as in `c ? a : b`, with a `:` after it in the same
//!   statement, is JavaScript's.
//! - `(`, `[`, `-` and `<` do go on: `load()?(id: 1)` is a call. There the `:` alone tells, since
//!   no value is followed by one, or a tag, as in `c ? <b>Hi</b> : null`, which no value goes on with.
//!   A scan reads no markup, so where a tag comes before the `:`, as in React's
//!   `c ? (<b>Hi</b>) : null`, the element alone is [read ahead](super::element_ahead) for the `:`
//!   after it. That tells with the `?` or the `:` at a line's end too, where `load() ?` may stand
//!   above an element. With more than an element there, as in `c ? (a && <b>Hi</b>) : null`, it's
//!   read as a call first, up to [its `:`](at_colon).
//! - **In a map's key even that is right**: `{ c? - a: b }` is a map whose key is `c? - a`. A space
//!   before the `?`, which only JavaScript's is written with, tells there.

use std::collections::BTreeMap;

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::ahead::{CodeTokens, is_tag_after_lt, starts_tag, token_at};
use crate::parser::expr::element_ahead::ElementEnds;
use crate::parser::expr::pratt::{self, ReadExpr};
use crate::parser::expr::{at_cleanup, atoms, parse_expr};
use crate::parser::foreign::at_colon_eq;
use crate::parser::{Checkpoint, CodeFrom, CompletedMarker, Nest, Parser, note};

/// What was read ahead for the `?`s of the text.
#[derive(Debug, Default)]
pub(in crate::parser) struct QuestionScans {
    /// What stands after each `?` that a scan read.
    found: BTreeMap<CodeFrom, Found>,
    /// Where the elements after a `?` end.
    elements: ElementEnds,
}

/// What a scan found after a `?`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    /// A `:` that belongs to nothing else.
    Colon,
    /// No `:` before its statement, its item or the bracket around it ends.
    Nothing,
    /// `</` or `/>`, which end a tag: `c ? <b>Hi</b> : null`.
    TagEnd,
    /// A tag inside what stands there, whose content is no code: nothing after it tells.
    Tag,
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
    if !goes_on && !atoms::is_primary_start(next) && !pratt::is_prefix_op(next) {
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
    match scan_from(p) {
        Found::Colon => !in_key,
        Found::TagEnd => next == SyntaxKind::LT && is_tag_after_lt(p, after_next),
        Found::Tag => !goes_on || (!in_key && at_element_and_colon(p)),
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
    let mut elements = std::mem::take(&mut p.question_scans.elements);
    let end = elements.end_of(p, token.start);
    p.question_scans.elements = elements;
    let Some(end) = end else {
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

/// Whether the `<` that ends at byte `at`, after a value, opens an element all the same: a name is
/// straight after it, then attributes or the end of a tag, on one line. No value goes on like that,
/// since a value can't be compared twice in a row. But `load()?<Todo>(id)` is a call.
fn opens_element(p: &Parser<'_>, at: usize) -> bool {
    if !is_tag_after_lt(p, at) {
        return false;
    }
    let is_in_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':');
    let blanks = [' ', '\t'];
    let mut rest = p.text()[at..].trim_start_matches(is_in_name);
    loop {
        let from = rest.trim_start_matches(blanks);
        let after = from.trim_start_matches(is_in_name);
        let word = &from[..from.len() - after.len()];
        if word.is_empty() {
            return from.starts_with("/>")
                || from.strip_prefix('>').is_some_and(|content| {
                    !content.trim_start_matches(blanks).starts_with(['(', '='])
                });
        }
        if let Some(value) = after.strip_prefix('=') {
            return !value.starts_with(['=', '>']);
        }
        if SyntaxKind::from_keyword(word) != SyntaxKind::NAME {
            return false; // `if (a) load()? <b else c`
        }
        rest = after;
    }
}

/// [`at_ternary`] for a `?` straight after the type that a value is tested for. No call goes on with
/// a type, so a `(` after it tells as well: `x is Admin ? (<b>Hi</b>) : null`.
pub(crate) fn at_ternary_after_type(p: &mut Parser<'_>) -> bool {
    let at_paren =
        p.at(SyntaxKind::QUESTION) && p.nth(1) == SyntaxKind::L_PAREN && !p.nth_break_before(1);
    at_paren || at_ternary(p)
}

/// `test`, which ends with a type, or the conditional whose condition it is, when one [goes
/// on](at_ternary_after_type) at the cursor.
pub(super) fn parse_ternary_after_type(p: &mut Parser<'_>, test: CompletedMarker) -> ReadExpr {
    ReadExpr::operand(if at_ternary_after_type(p) {
        parse_ternary(p, test)
    } else {
        test
    })
}

/// A `?` after a value, read as the one that passes an error up.
#[derive(Debug, Clone, Copy)]
pub(super) struct Question {
    range: TextRange,
    after_blank: bool,
    /// Where the value after it starts.
    after: Checkpoint,
}

/// Takes the `?` at the cursor after `value`, as the one that passes an error up.
pub(super) fn parse_question(
    p: &mut Parser<'_>,
    value: CompletedMarker,
) -> (CompletedMarker, Question) {
    let (range, after_blank) = (p.current_range(), p.blank_before_current());
    let wrap = value.precede(p);
    p.bump();
    let question = Question {
        range,
        after_blank,
        after: p.checkpoint(),
    };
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

/// Reads the rest of JavaScript's conditional at [its `:`](at_colon), after `read`, which holds all
/// before it.
pub(super) fn parse_after_colon(
    p: &mut Parser<'_>,
    read: CompletedMarker,
    question: Question,
) -> CompletedMarker {
    let whole = read.precede(p);
    p.bump(); // `:`
    let _ = parse_expr(p);
    report(p, question.range, question.after);
    whole.complete(p, SyntaxKind::ERROR)
}

/// Reads JavaScript's conditional after its condition, `lhs`, at the `?`: one error there, and one
/// error node over all of it.
pub(super) fn parse_ternary(p: &mut Parser<'_>, lhs: CompletedMarker) -> CompletedMarker {
    let question = p.current_range();
    let whole = lhs.precede(p);
    p.bump(); // `?`
    let after = p.checkpoint();
    let before_colon = p.ctx().map_key(p.nest.len());
    let _ = p.with_ctx(before_colon, parse_expr);
    if p.eat(SyntaxKind::COLON) {
        let _ = parse_expr(p);
    }
    report(p, question, after);
    whole.complete(p, SyntaxKind::ERROR)
}

/// Reports the conditional at its `question`, once what it chooses from is read, from `after` on.
/// The branches of an `if` that is a statement need braces. One that chooses markup is mostly a
/// body's, and as a value it may have them.
fn report(p: &mut Parser<'_>, question: TextRange, after: Checkpoint) {
    let advice = if p.read_element_since(after) {
        NoteId::WriteAnIfWithMarkup
    } else if p.in_statement() {
        NoteId::WriteAnIfStatement
    } else {
        NoteId::WriteAnIf
    };
    p.error_at(Code::S059, question, [note(advice)]);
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
    // in a map or a record the next line's `name:` may be another entry. Nor is a `?` on a line of
    // its own: it goes on with the value above.
    let alone = p.current_break_before() && p.nth_break_before(1);
    let whole =
        alone || matches!(around, Some(Nest::Map | Nest::Fields)) || !p.blank_before_current();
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
    mut before: SyntaxKind,
    lines_end: bool,
) -> Found {
    let mut levels = vec![Level {
        waiting: vec![question],
        lines_end,
    }];
    let found = loop {
        let token = code.next(p);
        let depth = levels.len();
        let Some(level) = levels.last_mut() else {
            break Found::Nothing;
        };
        let ends = matches!(token.kind, SyntaxKind::COMMA | SyntaxKind::SEMI)
            || (level.lines_end && token.starts_another(before));
        if ends {
            keep(p, &mut level.waiting, Found::Nothing);
            if depth == 1 {
                break Found::Nothing;
            }
        }
        match token.kind {
            SyntaxKind::QUESTION => level.waiting.push(token.start),
            SyntaxKind::COLON => {
                if let Some(question) = level.waiting.pop() {
                    let question = p.code_from(question);
                    p.question_scans.found.insert(question, Found::Colon);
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
                keep(p, &mut level.waiting, Found::Nothing);
                levels.pop();
            }
            SyntaxKind::LT if code.touches(p, SyntaxKind::SLASH) => break Found::TagEnd,
            SyntaxKind::SLASH if code.touches(p, SyntaxKind::GT) => break Found::TagEnd,
            SyntaxKind::LT if starts_tag(p, before, code.at) => break Found::Tag,
            SyntaxKind::EOF => break Found::Nothing,
            _ => {}
        }
        before = CodeTokens::last_kind(token.kind);
    };
    for mut level in levels {
        keep(p, &mut level.waiting, found);
    }
    let question = p.code_from(question);
    p.question_scans
        .found
        .get(&question)
        .copied()
        .unwrap_or(found)
}

/// Keeps `found` for each of the `waiting`, which wait no more.
fn keep(p: &mut Parser<'_>, waiting: &mut Vec<usize>, found: Found) {
    for question in waiting.drain(..) {
        let question = p.code_from(question);
        p.question_scans.found.insert(question, found);
    }
}
