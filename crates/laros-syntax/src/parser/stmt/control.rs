//! Control-flow statements: `if`, `while`, `return`, and `@` written before a keyword in code
//! (Language specification → Markup → Modes → Back to code with @; Compiler → 10. The front end →
//! The parser → Where the grammar alone can't choose).

use laros_base::TextRange;
use laros_diagnostics::messages::{S034, S066, S075};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::cursor::SwallowedElse;
use crate::parser::stmt::bodies::Bodies;
use crate::parser::stmt::missing_if::WithoutIf;
use crate::parser::stmt::past_parens::are_around_a_part;
use crate::parser::stmt::{
    StmtList, arent_last, borrowed, in_while, misspelled, parens, parse_block_inner,
};
use crate::parser::{HeaderEnd, Parser, WithoutParens, expr};

/// The keyword after an `@` at the cursor, when that `@` is the one rule 6 of **Back to
/// code with @** refuses in code: `@if`, `@else`, `@for` or `@match`.
pub(crate) fn stray_at_keyword(p: &mut Parser<'_>) -> Option<SyntaxKind> {
    if !p.at(SyntaxKind::AT) || !p.nth_is_contiguous_with_prev(1) {
        return None;
    }
    let keyword = p.nth(1);
    matches!(
        keyword,
        SyntaxKind::KW_IF | SyntaxKind::KW_ELSE | SyntaxKind::KW_FOR | SyntaxKind::KW_MATCH
    )
    .then_some(keyword)
}

/// Reports and consumes an `@` before `if`, `else`, `for` or `match` in code: one error
/// at the `@`, whose safe fix deletes it, so the keyword reads as if written without it. The error of
/// a misspelled keyword writes it with no `@` already.
pub(crate) fn eat_stray_at(p: &mut Parser<'_>) -> bool {
    if stray_at_keyword(p).is_none() {
        return false;
    }
    let (at, keyword) = (p.current_range(), p.nth_range(1));
    if !p.is_misspelled(keyword) {
        report_stray_at(p, at, keyword);
    }
    p.bump(); // `@`
    true
}

/// `S034` at the `@` at `at`, written before `keyword` in code.
pub(super) fn report_stray_at(p: &mut Parser<'_>, at: TextRange, keyword: TextRange) {
    let word = &p.text()[keyword];
    p.error_with_fix(S034 { word }, at, "");
}

/// Parses `if (cond) { ... } else if (cond2) { ... } else { ... }` iteratively, so long
/// `else if` chains never grow the Rust call stack (Compiler → 10. The front end → The parser →
/// Recovery). Each `else` is an `ELSE_BRANCH` holding the next `IF_STMT` or the last block. Its
/// branches hold statements of `list`.
///
/// The word at the cursor, or after the `@` code refuses, is `if`, or another language's for it
/// (`elif`, `unless`), which is one error.
pub(super) fn parse_if_stmt(p: &mut Parser<'_>, list: StmtList) {
    let mut bodies = Bodies::of_statement_here(p, list);
    let last_outside = p.last_returns.len();
    let mut open_markers = Vec::new();
    // The word and the header of an `else if` are in the text of the string left open before it.
    let mut header_swallowed = false;
    loop {
        let if_m = p.start();
        if std::mem::take(&mut header_swallowed) {
            bodies.parse(p);
        } else {
            let is_said = eat_stray_at_before_header(p);
            let from = p.checkpoint();
            let header = parse_if_header(p);
            if is_said {
                p.repeat_errors_since(from);
            }
            let header = bodies.eat_then(p, header);
            bodies.parse_after(p, header);
        }
        open_markers.push((if_m, SyntaxKind::IF_STMT));

        if let Some(next) = p.at_swallowed_else() {
            open_markers.push((p.start(), SyntaxKind::ELSE_BRANCH));
            if next == SwallowedElse::Block {
                bodies.parse(p);
                break;
            }
            header_swallowed = true;
            continue;
        }
        if borrowed::at_else_if(p) {
            open_markers.push((p.start(), SyntaxKind::ELSE_BRANCH));
            continue;
        }
        let is_said = misspelled::read_misspelled_else(p, false);
        if !at_else(p) {
            arent_last(p, last_outside);
            break;
        }
        let else_m = p.start();
        eat_stray_at(p);
        p.bump(); // `else`
        if parens::next_after(p, 1).is_some_and(|after| after.kind == SyntaxKind::L_BRACE) {
            misspelled::read_misspelled_word(p, "if");
        }
        open_markers.push((else_m, SyntaxKind::ELSE_BRANCH));
        if let Some(without_if) = WithoutIf::at(p) {
            if !is_said {
                without_if.report(p);
            }
            continue;
        }
        if !p.at(SyntaxKind::KW_IF) && stray_at_keyword(p) != Some(SyntaxKind::KW_IF) {
            bodies.parse(p);
            p.last_else = p.last_token_range();
            break;
        }
    }

    for (m, kind) in open_markers.into_iter().rev() {
        m.complete(p, kind);
    }
}

/// The `if` at the cursor, or another language's word for it, which is one error, and its condition. An
/// `if` that's [missing](WithoutIf) after an `else` has its error already.
pub(crate) fn parse_if_header(p: &mut Parser<'_>) -> HeaderEnd {
    let is_own = p.eat(SyntaxKind::KW_IF);
    if !is_own {
        borrowed::refuse_word(p);
    }
    parse_condition_of(p, is_own, "if")
}

/// [`parse_condition`] after `keyword`, or, unless the word `is_own`, after another language's for it.
pub(super) fn parse_condition_of(p: &mut Parser<'_>, is_own: bool, keyword: &str) -> HeaderEnd {
    if is_own {
        return parse_condition(p, keyword);
    }
    let m = p.start();
    let header = parse_header_of_word(p, keyword, |p| read_condition(p, keyword));
    m.complete_unless_empty(p, SyntaxKind::CONDITION);
    header
}

/// The header after another language's word, which `read` reads as that of Laros's own `keyword`. The
/// word's error writes the statement anew, so it stands for the parentheses too where none are around
/// the whole header. It stands for what's wrong inside only [where it shows
/// that](Parser::leave_header_to_word).
pub(super) fn parse_header_of_word(
    p: &mut Parser<'_>,
    keyword: &str,
    read: impl FnOnce(&mut Parser<'_>),
) -> HeaderEnd {
    if p.at(SyntaxKind::L_PAREN) && !are_around_a_part(p, 0) {
        p.keyword_paren_header(keyword, read)
    } else {
        p.header_without_parens(WithoutParens::IsSaid(keyword), read)
    }
}

/// Eats the `@` that code refuses before a keyword, and returns whether its error stands for what the
/// keyword's header lacks. It does with `@if (` or `@if (done` and nothing after it, a header just
/// begun: whoever writes it takes the place for markup, and hasn't got to the `)`.
pub(super) fn eat_stray_at_before_header(p: &mut Parser<'_>) -> bool {
    eat_stray_at(p) && p.nth(1) == SyntaxKind::L_PAREN && is_header_just_begun(p, 1)
}

/// Whether the text ends inside the header whose `(` is lookahead token `open`, or a bracket around
/// the header does, with no `)`. A `{` or a string left open says that the header was written whole,
/// so what it lacks is a mistake of its own. So does a header too long to tell.
fn is_header_just_begun(p: &mut Parser<'_>, open: usize) -> bool {
    const LONGEST: usize = 64;
    let mut at = usize::from(p.nth_range(open).start());
    let mut waiting = Vec::new();
    for _ in 0..LONGEST {
        let token = code_at(p, at);
        at = token.end;
        match token.kind {
            SyntaxKind::L_PAREN => waiting.push(SyntaxKind::R_PAREN),
            SyntaxKind::L_BRACKET => waiting.push(SyntaxKind::R_BRACKET),
            SyntaxKind::L_BRACE | SyntaxKind::STRING_OPEN => return false,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                if waiting.pop() != Some(token.kind) {
                    return true;
                }
                if waiting.is_empty() {
                    return false;
                }
            }
            SyntaxKind::EOF => return true,
            _ => {}
        }
    }
    false
}

/// An `else` that follows no `if` block, an `@else` in code included (its `@` gets `S034`
/// first): one error at the `else`, in the words an `@else` in markup gets (Language
/// specification → Markup → Modes → Back to code with @), and the `if` or block it holds still
/// parses, inside its error node, so the names in it resolve.
pub(super) fn parse_orphan_else(p: &mut Parser<'_>, list: StmtList) {
    let m = p.start();
    let is_second = p.last_else.is_some() && p.last_else == p.last_token_range();
    eat_stray_at(p);
    if is_second {
        p.error_here(S075::Second {});
    } else {
        p.error_here(S075::Alone {});
    }
    p.bump(); // `else`
    if p.at(SyntaxKind::KW_IF) || stray_at_keyword(p) == Some(SyntaxKind::KW_IF) {
        parse_if_stmt(p, list);
    } else if WithoutIf::at(p).is_some() {
        parse_if_stmt(p, list); // the `if` is missing too, and that `else` is the one error
    } else if p.at(SyntaxKind::L_BRACE) {
        parse_block_inner(p, list);
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// `else`, or `@else` (refused in code, read as `else`), continuing an `if`.
pub(super) fn at_else(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::KW_ELSE) || stray_at_keyword(p) == Some(SyntaxKind::KW_ELSE)
}

/// `( value )` of an `if`, a `while`, an `if` value or an `@if`, as a `CONDITION` node;
/// `keyword` names its owner in the error for a missing value.
pub(crate) fn parse_condition(p: &mut Parser<'_>, keyword: &str) -> HeaderEnd {
    let m = p.start();
    let header = p.keyword_paren_header(keyword, |p| read_condition(p, keyword));
    // A header that took no token is no condition: its error stands at the token.
    m.complete_unless_empty(p, SyntaxKind::CONDITION);
    header
}

/// The value in the header of `keyword`.
fn read_condition(p: &mut Parser<'_>, keyword: &str) {
    if at_unclosed_header_end(p) {
        return;
    }
    let condition = p.ctx().condition(p.nest.len());
    p.with_ctx(condition, |p| {
        expr::expect_expr_in(p, S066 { word: keyword });
    });
}

/// The `body` after a header, which starts at its `{`. After a header that broke, a `{`
/// missing is part of the header's one mistake ([`HeaderEnd::Broken`]), so nothing more of
/// the statement is read.
pub(crate) fn parse_body_after(p: &mut Parser<'_>, header: HeaderEnd, body: fn(&mut Parser<'_>)) {
    if header == HeaderEnd::Closed || p.at(SyntaxKind::L_BRACE) {
        body(p);
    }
}

/// Whether a header's `(` ends at the cursor with no `)`: where the text ends, or at a bracket
/// that closes around it. That `(` is the one mistake, so nothing the header lacks is another.
pub(crate) fn at_unclosed_header_end(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::EOF) || (!p.at(SyntaxKind::R_PAREN) && p.at_enclosing_close_bracket())
}

/// `while (cond) { … }`, whose word may be another language's for it (`until`).
pub(super) fn parse_while_stmt(p: &mut Parser<'_>) {
    let m = p.start();
    let mut bodies = Bodies::of_statement_here(p, StmtList::Code);
    let is_own = p.eat(SyntaxKind::KW_WHILE);
    if !is_own {
        borrowed::refuse_word(p);
    }
    let header = parse_condition_of(p, is_own, "while");
    in_while(p, |p| bodies.parse_after(p, header));
    m.complete(p, SyntaxKind::WHILE_STMT);
}

pub(super) fn parse_return_stmt(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `return`
    if !p.at(SyntaxKind::EOF)
        && !p.at(SyntaxKind::R_BRACE)
        && !p.at(SyntaxKind::SEMI)
        && !p.at(SyntaxKind::KW_ELSE)
        && !p.current_break_before()
    {
        expr::expect_stmt_value_after(p, "return");
    }
    m.complete(p, SyntaxKind::RETURN_STMT);
}
