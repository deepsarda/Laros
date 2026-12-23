//! A condition that goes on after the `)` of its header, as in `if (a || b) && c {`: Go and Rust need
//! no parentheses around it, so those are part of the value. In Laros the header's go around the
//! whole condition (Language specification → Statements → Statements of other languages), and the one
//! error says so.

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::lexer::own_or;
use crate::parser::ahead::{Ahead, code_at, end_on_line};
use crate::parser::expr::{self, write_instead};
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
        SyntaxKind::MINUS | SyntaxKind::SLASH | SyntaxKind::LT => is_before_body(p, next),
        SyntaxKind::NAME => {
            matches!(&p.text()[next.start..next.end], "and" | "or") && is_before_body(p, next)
        }
        _ => false,
    }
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
    if !goes_on_with(p, next) {
        return HeaderEnd::Closed;
    }
    let has_mistake_inside = p.found_mistake_since(open);
    let operator = p.current_range();
    let before = p.recorded_errors();
    let found = quoted(p.quote(operator));
    let args = |header: &str| {
        let line = format!("{keyword} ({}) {{ … }}", own_or(header, "…"));
        [token("{"), found.clone(), write_instead(&line)]
    };
    let rest = p.start();
    p.error_at(Code::S020, operator, args(""));
    let is_recorded = p.recorded_errors() == before + 1;
    let mut is_whole = true;
    let swallowed = p.bare_header(|p| is_whole = read_operands(p));
    skip_lines_of_condition(p);
    let is_right = is_whole && swallowed.is_empty() && p.recorded_errors() == before + 1;
    let own = p.span_since(open).unwrap_or(operator);
    let own = p
        .header_before_word(TextRange::empty(own.start()))
        .unwrap_or(own.into());
    if is_recorded && is_right && !has_mistake_inside {
        let lines: Vec<_> = p.text()[own].split_whitespace().collect();
        let own = lines.join(" ");
        let has_comment = own.contains("//") || own.contains("/*");
        p.widen_error(before, operator, args(if has_comment { "" } else { &own }));
    }
    p.report_unless_said(swallowed, true);
    rest.complete(p, SyntaxKind::ERROR);
    HeaderEnd::Broken
}

/// Reads the operator at the cursor and the value after it, and so on to the end of the line. Gives
/// back whether a value stood after each.
fn read_operands(p: &mut Parser<'_>) -> bool {
    loop {
        let is_type_test = p.at(SyntaxKind::KW_IS);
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
