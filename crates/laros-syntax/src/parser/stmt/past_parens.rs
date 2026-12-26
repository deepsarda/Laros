//! A condition that goes on after the `)` of its header, as in `if (a || b) && c {`: Go and Rust need
//! no parentheses around it, so those are part of the value. In Laros the header's go around the
//! whole condition (Language specification → Statements → Statements of other languages), and the one
//! error says so. Python needs none either, and its body starts with a `:`.

use laros_base::TextRange;
use laros_diagnostics::{Code, messages::S020};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, CodeTokens, code_at, end_on_line};
use crate::parser::expr;
use crate::parser::loop_text::{InLaros, holds_condition};
use crate::parser::stmt::{at_stmt_start, parens};
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Checkpoint, HeaderEnd, Parser, decls, quoted, token};

/// Whether `next`, the token after the `)` of `keyword`'s header, is an operator with which the header
/// goes on.
pub(super) fn goes_on_with(p: &mut Parser<'_>, next: Ahead, keyword: &str) -> bool {
    match next.kind {
        SyntaxKind::AMP_AMP
        | SyntaxKind::PIPE_PIPE
        | SyntaxKind::EQ_EQ
        | SyntaxKind::BANG_EQ
        | SyntaxKind::LT_EQ
        | SyntaxKind::GT
        | SyntaxKind::GT_EQ
        | SyntaxKind::QUESTION_QUESTION
        | SyntaxKind::QUESTION_DOT
        | SyntaxKind::KW_IS
        | SyntaxKind::DOT
        | SyntaxKind::PLUS
        | SyntaxKind::STAR
        | SyntaxKind::PERCENT
        | SyntaxKind::REFUSED_EQ_EQ_EQ
        | SyntaxKind::REFUSED_BANG_EQ_EQ => true,
        // Each of these may start the value of an `if`, too: `if (a) -1 else 1`, or `if (a) <b>`.
        SyntaxKind::MINUS | SyntaxKind::SLASH => is_before_body(p, next, keyword),
        SyntaxKind::LT if p.text()[next.end..].starts_with('>') => {
            // Another language's `!=`, or the tag that opens React's `<> {b} </>`.
            let end = next.end + ">".len();
            let brace = end_on_line(p, end);
            let brace = code_at(p, brace);
            is_before_body(p, Ahead { end, ..next }, keyword) && code_at(p, brace.end).break_before
        }
        SyntaxKind::LT => is_before_body(p, next, keyword),
        SyntaxKind::NAME => match &p.text()[next.start..next.end] {
            "and" | "or" => is_before_body(p, next, keyword),
            "in" | "not" => holds_condition(keyword) && goes_on_with_in(p, next, keyword),
            _ => false,
        },
        _ => false,
    }
}

/// Whether `next`, the token after the `)` of `keyword`'s condition, is Python's `in` or its `not in`,
/// with which it goes on: `if (a) in xs {`.
fn goes_on_with_in(p: &mut Parser<'_>, next: Ahead, keyword: &str) -> bool {
    let is_here = |p: &Parser<'_>, token: Ahead, word: &str| {
        !token.break_before && parens::is_word(p, token, word)
    };
    let word = if is_here(p, next, "not") {
        code_at(p, next.end)
    } else {
        next
    };
    is_here(p, word, "in") && is_before_body(p, word, keyword)
}

/// Whether the operator that `next` may be has a space after it, and then a value [before the
/// body](has_value_and_body) of `keyword`'s statement.
fn is_before_body(p: &mut Parser<'_>, next: Ahead, keyword: &str) -> bool {
    !next.break_before
        && p.text()[next.end..].starts_with(' ')
        && has_value_and_body(p, next.end, keyword)
}

/// Whether a value stands at byte `at`, and after it on its line what starts the body of `keyword`'s
/// statement: a `{`, or the `:` that Python writes for one after a condition.
fn has_value_and_body(p: &mut Parser<'_>, at: usize, keyword: &str) -> bool {
    let end = end_on_line(p, at);
    // The braces after one of these are its own, as in `a ?? match (b) { … }`.
    let choices = [SyntaxKind::KW_IF, SyntaxKind::KW_ELSE, SyntaxKind::KW_MATCH];
    let value = p.text()[at..end].trim();
    if value.is_empty() || holds(p, at, end, &choices) {
        return false;
    }
    let body = code_at(p, end);
    match body.kind {
        SyntaxKind::L_BRACE => !opens_a_record(p, value, body),
        SyntaxKind::COLON => {
            // Python has no `?`: after one, as in `a ? b : c`, the `:` is a value's.
            let questions = [
                SyntaxKind::QUESTION,
                SyntaxKind::QUESTION_DOT,
                SyntaxKind::QUESTION_QUESTION,
            ];
            matches!(keyword, "if" | "while")
                && !body.break_before
                && !holds(p, at, end, &questions)
        }
        _ => false,
    }
}

/// Whether a token of one of `kinds` stands in the code from byte `at` to byte `end`, between no
/// brackets there.
fn holds(p: &mut Parser<'_>, at: usize, end: usize, kinds: &[SyntaxKind]) -> bool {
    let mut code = CodeTokens::within(at, end);
    let mut tags = TagStarts::default();
    let mut open = 0usize;
    loop {
        match code.next_or_element(p, &mut tags).kind {
            SyntaxKind::EOF => return false,
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE => open += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                open = open.saturating_sub(1);
            }
            kind if open == 0 && kinds.contains(&kind) => return true,
            _ => {}
        }
    }
}

/// Whether the `{` at `brace` belongs to the `value` before it, whose last name is a record's type:
/// `elif(a) == Todo { done: true }` compares what a call gives. No body starts with a field, and an
/// empty one follows no type.
fn opens_a_record(p: &Parser<'_>, value: &str, brace: Ahead) -> bool {
    let first = code_at(p, brace.end);
    match first.kind {
        SyntaxKind::NAME => code_at(p, first.end).kind == SyntaxKind::COLON,
        SyntaxKind::R_BRACE | SyntaxKind::PLACEHOLDER => {
            let name = value
                .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next();
            value.ends_with('>')
                || name.is_some_and(|name| name.starts_with(|c: char| c.is_ascii_uppercase()))
        }
        _ => false,
    }
}

/// Whether the parentheses at lookahead token `open`, after another language's word for an `if`,
/// stand around a part of its condition alone, with the rest and the body after them on their line:
/// `elif (a) in xs {`.
pub(super) fn are_around_a_part(p: &mut Parser<'_>, open: usize) -> bool {
    let Some((close, _)) = parens::close_of(p, open) else {
        return false;
    };
    let next = code_at(p, close.end);
    !next.break_before && goes_on_with(p, next, "if") && has_value_and_body(p, next.end, "if")
}

/// Reads what the condition of `keyword`'s header goes on with at the cursor, after its `)`: one
/// error, which says where the parentheses go. `open` is from before its `(`. Returns how the
/// header ends, which it does at its `)` where nothing of the kind follows.
pub(in crate::parser) fn read_past_parens(
    p: &mut Parser<'_>,
    open: Checkpoint,
    keyword: &str,
) -> HeaderEnd {
    let at = p.current_token_start();
    let next = code_at(p, at);
    if !goes_on_with(p, next, keyword) {
        return HeaderEnd::Closed;
    }
    let has_mistake_inside = p.found_mistake_since(open);
    let mut operator = p.current_range();
    if at_two_tokens(p) {
        operator = operator.cover(p.nth_range(1));
    }
    let (at_operator, before) = (p.checkpoint(), p.recorded_errors());
    let found = quoted(p.quote(operator));
    let message = |header: &InLaros| S020 {
        expected: token("{"),
        found: found.clone(),
        fix: header.write_instead(keyword),
    };
    let rest = p.start();
    p.error_at(message(&InLaros::unknown()), operator);
    let recorded = p.error_since(at_operator, Code::S020, operator);
    let mut is_whole = true;
    let ctx = if holds_condition(keyword) {
        p.ctx().condition(p.nest.len())
    } else {
        p.ctx()
    };
    p.with_ctx(ctx, |p| {
        p.bare_header(|p| is_whole = read_operands(p, keyword));
    });
    skip_lines_of_condition(p);
    let is_right = is_whole && p.recorded_errors() == before + 1;
    let own = p.span_since(open).unwrap_or(operator);
    let own = p
        .header_before_word(TextRange::empty(own.start()))
        .unwrap_or(own.into());
    if let Some(recorded) = recorded {
        let shown = p.header_to_show(keyword, own.clone(), is_right && !has_mistake_inside);
        p.replace_error(recorded, message(&shown.laros), operator);
        if shown.is_rewritten {
            p.make_part_of_error([
                range_usize(own.start, operator.start().into()),
                range_usize(operator.end().into(), own.end),
            ]);
        }
    }
    rest.complete(p, SyntaxKind::ERROR);
    HeaderEnd::Broken
}

/// Whether the operator at the cursor is one of two tokens: a `<>`, or Python's `not in`.
fn at_two_tokens(p: &mut Parser<'_>) -> bool {
    let is_not_equal =
        p.at(SyntaxKind::LT) && p.nth(1) == SyntaxKind::GT && p.nth_is_contiguous_with_prev(1);
    is_not_equal || (p.at_contextual_kw("not") && p.nth_is_contextual_kw(1, "in"))
}

/// Reads the operator at the cursor and the value after it, and so on to the end of the line, in the
/// header of `keyword`. Gives back whether a value stood after each.
fn read_operands(p: &mut Parser<'_>, keyword: &str) -> bool {
    loop {
        let is_type_test = p.at(SyntaxKind::KW_IS);
        if at_two_tokens(p) {
            p.bump(); // the first of them
        }
        p.bump();
        if is_type_test {
            decls::parse_type(p);
        } else if expr::parse_expr(p).is_none() {
            return false;
        }
        if p.current_break_before() {
            return true;
        }
        let at = p.current_token_start();
        let next = code_at(p, at);
        if !goes_on_with(p, next, keyword) {
            return true;
        }
    }
}

/// What's left of a header with an error, up to its `)` or its block, as one error node.
pub(super) fn skip_rest_of_header(p: &mut Parser<'_>) {
    let err = p.start();
    while !(matches!(
        p.current(),
        SyntaxKind::R_PAREN | SyntaxKind::L_BRACE | SyntaxKind::EOF
    ) || p.at_enclosing_close_bracket()
        || (p.current_break_before() && at_stmt_start(p)))
    {
        p.skip_construct();
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}

/// Skips the lines at the cursor that go on with the condition above them, as in `if (a || b)` with
/// an `&& c {` below it: a header without its parentheses is read to the end of its line.
fn skip_lines_of_condition(p: &mut Parser<'_>) {
    let goes_on = matches!(
        p.current(),
        SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE | SyntaxKind::QUESTION_QUESTION
    );
    if goes_on && p.current_break_before() {
        skip_rest_of_header(p);
    }
}
