//! JavaScript's `c ? a : b` (`S059`), told from a `?` that passes an error up (Compiler → 10. The
//! front end → The lexers → Errors the lexer finds; Language specification → Expressions → Grammar).
//!
//! `load()?` is a whole value, so what stands after its `?` tells:
//!
//! - A value that can't go on after one, as in `c ? a : b`, with a `:` after it in the same
//!   statement, is JavaScript's.
//! - `(`, `[`, `-` and `<` do go on: `load()?(id: 1)` is a call. There the `:` alone tells, since
//!   no value is followed by one, or a tag, as in `c ? <b>Hi</b> : null`, which no value goes on with.
//! - **In a map's key even that is right**: `{ c? - a: b }` is a map whose key is `c? - a`. A space
//!   before the `?`, which only JavaScript's is written with, tells there.

use std::collections::BTreeMap;

use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::ahead::{CodeTokens, is_tag_after_lt, starts_tag};
use crate::parser::expr::{at_cleanup, atoms, parse_expr, pratt};
use crate::parser::{CompletedMarker, Nest, Parser};

/// What stands after each `?` that a scan read, by the byte offset of the `?`.
#[derive(Debug, Default)]
pub(in crate::parser) struct QuestionScans(BTreeMap<usize, Found>);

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

/// Whether the `?` at the cursor, straight after a value, is JavaScript's.
pub(super) fn at_ternary(p: &mut Parser<'_>) -> bool {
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
    match scan_from(p) {
        Found::Colon => !(goes_on && p.in_map_key() && !p.blank_before_current()),
        Found::TagEnd => next == SyntaxKind::LT && is_tag_after_lt(p, after_next),
        Found::Tag => !goes_on,
        Found::Nothing => false,
    }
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

/// Reads JavaScript's conditional after its condition, `lhs`, at the `?`: one error there, and one
/// error node over all of it.
pub(super) fn parse_ternary(p: &mut Parser<'_>, lhs: CompletedMarker) -> CompletedMarker {
    let question = p.current_range();
    let whole = lhs.precede(p);
    p.bump(); // `?`
    p.error_at(Code::S059, question, []);
    let before_colon = p.ctx().map_key(p.nest.len());
    let _ = p.with_ctx(before_colon, parse_expr);
    if p.eat(SyntaxKind::COLON) {
        let _ = parse_expr(p);
    }
    whole.complete(p, SyntaxKind::ERROR)
}

/// What stands after the `?` at the cursor.
fn scan_from(p: &mut Parser<'_>) -> Found {
    let question = p.current_token_start();
    if let Some(&found) = p.question_scans.0.get(&question) {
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
                    p.question_scans.0.insert(question, Found::Colon);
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
    p.question_scans.0.get(&question).copied().unwrap_or(found)
}

/// Keeps `found` for each of the `waiting`, which wait no more.
fn keep(p: &mut Parser<'_>, waiting: &mut Vec<usize>, found: Found) {
    for question in waiting.drain(..) {
        p.question_scans.0.insert(question, found);
    }
}
