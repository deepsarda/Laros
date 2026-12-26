//! A header without its parentheses, as in `if a > b {`, or with some around a part of it alone, as in
//! `if (a || b) && c {` (`S194`). Go and Rust need none around it, so what stands there is part of the
//! value. In Laros they go around the whole test (Language specification → Statements → Statements of other
//! languages), and the one error says so. Python needs none either, and its body starts with a `:`.

use laros_base::TextRange;
use laros_diagnostics::{Code, Message, messages::S194};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::closes::is_close;
use crate::parser::expr;
use crate::parser::stmt::{at_stmt_start, parens};
use crate::parser::{Checkpoint, HeaderEnd, Parser, decls};

/// Whether the header goes on at lookahead token `n`, the one after its `)`: with an operator that
/// starts no value, since that would be the body, as in `if (a) -1 else 1` and `if (a) <b>…</b>`.
fn goes_on_at(p: &mut Parser<'_>, n: usize) -> bool {
    match p.nth(n) {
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
        | SyntaxKind::SLASH
        | SyntaxKind::PERCENT
        | SyntaxKind::REFUSED_EQ_EQ_EQ
        | SyntaxKind::REFUSED_BANG_EQ_EQ => true,
        // A tag has no blank behind its `<`.
        SyntaxKind::LT => {
            let sign = usize::from(p.nth_range(n).end());
            !p.nth_break_before(n) && p.text()[sign..].starts_with(' ')
        }
        // `if (a) and(b) else c` calls a function of that name.
        SyntaxKind::NAME => {
            matches!(p.nth_text(n), "and" | "or")
                && !p.nth_break_before(n)
                && !p.nth_break_before(n + 1)
                && (matches!(p.nth(n + 1), SyntaxKind::NAME | SyntaxKind::BANG)
                    || parens::parens_then_brace(p, n + 1))
        }
        _ => false,
    }
}

/// Whether the parentheses at lookahead token `open`, after another language's word for an `if`,
/// stand around a part of its condition alone: `elif (a) == b {`.
pub(super) fn are_around_a_part(p: &mut Parser<'_>, open: usize) -> bool {
    parens::close_of_parens(p, open)
        .is_some_and(|close| !p.nth_break_before(close + 1) && goes_on_at(p, close + 1))
}

/// Reads the header of `keyword` at the cursor, which has no parentheses, with `inner`: one error over all
/// of it, which stands for what the header lacks too.
pub(in crate::parser) fn read_without_parens<'a>(
    p: &mut Parser<'a>,
    keyword: &str,
    inner: impl FnOnce(&mut Parser<'a>),
) -> HeaderEnd {
    let header = p.checkpoint();
    let at = p.current_range();
    let on_line = p.header_on_line();
    if !p.report_stray_close() {
        p.error_missing_here(needs_parens(keyword));
    }
    if p.at(SyntaxKind::L_BRACE) || p.at(SyntaxKind::EOF) || p.current_break_before() {
        return HeaderEnd::Broken;
    }
    let mut lacks_only_open = is_close(p.current());
    let error = p.error_since(header, Code::S194, at);
    let before = p.checkpoint();
    p.bare_header(|p| {
        inner(p);
        lacks_only_open |= p.at(SyntaxKind::R_PAREN);
    });
    let read = p.span_since(header);
    // With no braces either, it ends where its statement starts: `if open return`.
    let is_before_stmt = p.clean_since(before) && !p.current_break_before() && at_stmt_start(p);
    let alone = read.filter(|_| is_before_stmt);
    let alone = alone.map(|read| read.start().into()..read.end().into());
    let whole = p.header_before_word(at).or(on_line).or(alone);
    let whole = whole.map(|whole| range_usize(whole.start, whole.end));
    // The `{ a, b }` of `names as { a, b }` is the header's too, though it ends what's seen ahead.
    let marked = whole.into_iter().chain(read).reduce(TextRange::cover);
    // Where nothing stands there, as in `if ;`, or a `)` does, as in `if ok) {`, the error stays at the
    // empty place behind the word.
    if let Some((error, marked)) = error.zip(marked).filter(|_| !lacks_only_open) {
        p.replace_error(error, needs_parens(keyword), marked);
        if let Some(whole) = whole {
            p.give_edit(error, in_parens(whole));
        }
    }
    HeaderEnd::Broken
}

/// Whether the header of `keyword`, with its `@` or without, holds a condition.
fn holds_condition(keyword: &str) -> bool {
    matches!(keyword.trim_start_matches('@'), "if" | "while")
}

/// What the error of a header of `keyword` without its parentheses says.
fn needs_parens(keyword: &str) -> Message {
    if holds_condition(keyword) {
        S194::ParenthesesAroundATest { word: keyword }.into()
    } else {
        S194::ParenthesesAroundAValue { word: keyword }.into()
    }
}

/// What the error of a header of `keyword` says that has parentheses around a part of it alone.
fn needs_parens_around_all(keyword: &str) -> Message {
    if holds_condition(keyword) {
        S194::PartlyInParentheses { word: keyword }.into()
    } else {
        needs_parens(keyword)
    }
}

/// The changes that write parentheses around the text at `range`.
fn in_parens(range: TextRange) -> [(TextRange, String); 2] {
    let [open, close] = [(range.start(), "("), (range.end(), ")")];
    [open, close].map(|(at, sign)| (TextRange::empty(at), sign.to_owned()))
}

/// Reads what the condition of `keyword`'s header goes on with at the cursor, after its `)`: one
/// error over the whole header. `open` is from before its `(`. Returns how the header ends, which it does at
/// its `)` where nothing of the kind follows.
pub(in crate::parser) fn read_past_parens(
    p: &mut Parser<'_>,
    open: Checkpoint,
    keyword: &str,
) -> HeaderEnd {
    if !goes_on_at(p, 0) {
        return HeaderEnd::Closed;
    }
    let operator = p.current_range();
    let rest = p.start();
    let ctx = if holds_condition(keyword) {
        p.ctx().condition(p.nest.len())
    } else {
        p.ctx()
    };
    let mut is_whole = true;
    p.with_ctx(ctx, |p| {
        p.bare_header(|p| {
            while is_whole && goes_on_at(p, 0) {
                is_whole = read_operand(p);
            }
        });
    });
    let header = p.span_since(open).unwrap_or(operator);
    let word = p.header_before_word(TextRange::empty(header.start()));
    rest.complete(p, SyntaxKind::ERROR);
    let message = needs_parens_around_all(keyword);
    if is_whole && word.is_none() && p.at(SyntaxKind::L_BRACE) {
        p.error_with_changes(message, header, in_parens(header));
    } else {
        p.error_at(message, header);
    }
    HeaderEnd::Broken
}

/// Reads the operator at the cursor and the value after it. Gives back whether one stood there.
fn read_operand(p: &mut Parser<'_>) -> bool {
    let is_type_test = p.at(SyntaxKind::KW_IS);
    p.bump();
    if is_type_test {
        decls::parse_type(p);
        return true;
    }
    expr::parse_expr(p).is_some()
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
