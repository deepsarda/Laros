//! A condition that goes on after the `)` of its header, as in `if (a || b) && c {`: Go and Rust need
//! no parentheses around it, so those are part of the value. In Laros the header's go around the
//! whole condition (Language specification → Statements → Statements of other languages), and the one
//! error says so.

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::loop_text::{InLaros, holds_condition};
use crate::parser::ahead::{Ahead, code_at, end_on_line};
use crate::parser::expr;
use crate::parser::stmt::for_loop::skip_rest_of_header;
use crate::parser::{Checkpoint, HeaderEnd, Parser, decls, quoted, token};

/// Whether `next`, the token after a header's `)`, is an operator with which the condition goes on.
pub(super) fn goes_on_with(p: &Parser<'_>, next: Ahead) -> bool {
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
        SyntaxKind::MINUS | SyntaxKind::SLASH => is_before_body(p, next),
        SyntaxKind::LT if p.text()[next.end..].starts_with('>') => {
            // Another language's `!=`, or the tag that opens React's `<> {b} </>`.
            let end = next.end + ">".len();
            let brace = code_at(p, end_on_line(p, end));
            is_before_body(p, Ahead { end, ..next }) && code_at(p, brace.end).break_before
        }
        SyntaxKind::LT => is_before_body(p, next),
        SyntaxKind::NAME => {
            matches!(&p.text()[next.start..next.end], "and" | "or") && is_before_body(p, next)
        }
        _ => false,
    }
}

/// Whether `next`, the token after a condition's `)`, is Python's `in` or its `not in`, with which it
/// goes on: `if (a) in xs {`.
fn goes_on_with_in(p: &Parser<'_>, next: Ahead) -> bool {
    let is_word = |token: Ahead, word: &str| {
        token.kind == SyntaxKind::NAME
            && !token.break_before
            && &p.text()[token.start..token.end] == word
    };
    let word = if is_word(next, "not") {
        code_at(p, next.end)
    } else {
        next
    };
    is_word(word, "in") && is_before_body(p, word)
}

/// Whether the operator that `next` may be has a space after it, and then a value with the `{` of a
/// body after that on its line.
fn is_before_body(p: &Parser<'_>, next: Ahead) -> bool {
    if next.break_before || !p.text()[next.end..].starts_with(' ') {
        return false;
    }
    let end = end_on_line(p, next.end);
    let value = p.text()[next.end..end].trim();
    let mut words = value.split(|c: char| !c.is_ascii_alphanumeric());
    !value.is_empty()
        && !words.any(|word| word == "else")
        && code_at(p, end).kind == SyntaxKind::L_BRACE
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
    let is_condition = holds_condition(keyword);
    if !goes_on_with(p, next) && !(is_condition && goes_on_with_in(p, next)) {
        return HeaderEnd::Closed;
    }
    let has_mistake_inside = p.found_mistake_since(open);
    let mut operator = p.current_range();
    if at_two_tokens(p) {
        operator = operator.cover(p.nth_range(1));
    }
    let before = p.recorded_errors();
    let found = quoted(p.quote(operator));
    let args = |header: &InLaros| [token("{"), found.clone(), header.write_instead(keyword)];
    let rest = p.start();
    p.error_at(Code::S020, operator, args(&InLaros::unknown()));
    let is_recorded = p.recorded_errors() == before + 1;
    let mut is_whole = true;
    let ctx = if is_condition {
        p.ctx().condition(p.nest.len())
    } else {
        p.ctx()
    };
    let swallowed = p.with_ctx(ctx, |p| p.bare_header(|p| is_whole = read_operands(p)));
    skip_lines_of_condition(p);
    let is_right = is_whole && swallowed.is_empty() && p.recorded_errors() == before + 1;
    let own = p.span_since(open).unwrap_or(operator);
    let own = p
        .header_before_word(TextRange::empty(own.start()))
        .unwrap_or(own.into());
    if is_recorded {
        let lines: Vec<_> = p.text()[own.clone()].split_whitespace().collect();
        let line = lines.join(" ");
        let has_comment = line.contains("//") || line.contains("/*");
        let shown = p.header_to_show(keyword, &line, is_right && !has_mistake_inside);
        if !has_comment {
            p.widen_error(before, operator, args(&shown.laros));
        }
        if !has_comment && shown.is_rewritten {
            p.make_part_of_error([
                range_usize(own.start, operator.start().into()),
                range_usize(operator.end().into(), own.end),
            ]);
        }
    }
    p.report_unless_said(swallowed, true);
    rest.complete(p, SyntaxKind::ERROR);
    HeaderEnd::Broken
}

/// Whether the operator at the cursor is one of two tokens: a `<>`, or Python's `not in`.
fn at_two_tokens(p: &mut Parser<'_>) -> bool {
    let is_not_equal =
        p.at(SyntaxKind::LT) && p.nth(1) == SyntaxKind::GT && p.nth_is_contiguous_with_prev(1);
    is_not_equal || (p.at_contextual_kw("not") && p.nth_is_contextual_kw(1, "in"))
}

/// Reads the operator at the cursor and the value after it, and so on to the end of the line. Gives
/// back whether a value stood after each.
fn read_operands(p: &mut Parser<'_>) -> bool {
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
        if !goes_on_with(p, next) {
            return true;
        }
    }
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
