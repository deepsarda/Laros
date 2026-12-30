//! `match (value) { arms }` and its arms (Language specification → Patterns → Arms).
//!
//! **An arm without braces is a value, or one statement** where the `match` is one. Anything more on its
//! line is one mistake, whatever it's made of, and so is a declaration after the `=>`: those go
//! in braces. The next arm starts on the next line, or after an `=>` further on in this one.

use laros_base::TextRange;
use laros_diagnostics::{
    Edit,
    messages::{S065, S147, S203},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::expr::arm_commas::ArmCommas;
use crate::parser::expr::arm_patterns::parse_patterns;
use crate::parser::expr::foreign_arms::{parse_arm_from_word, word_at};
use crate::parser::expr::if_expr::parse_arm_if;
use crate::parser::expr::lambda::parse_value_or_assignment;
use crate::parser::expr::pratt::parse_rest_of_expr;
use crate::parser::expr::record_map::parse_value_or_block;
use crate::parser::expr::rest_of_arm::RestOfArm;
use crate::parser::expr::unopened_arms::parse_unopened_arms;
use crate::parser::expr::{
    at_statement_only, expect_expr_after, expect_expr_in, is_test_word, missing_value_at_line_end,
};
use crate::parser::lines::{LineItems, first_line_of};
use crate::parser::parts::{end_nearby, read_near};
use crate::parser::stmt::{StmtList, eat_stray_at, stray_at_keyword};
use crate::parser::{Checkpoint, CompletedMarker, HeaderEnd, Missing, Nest, Parser, stmt};

/// `match (value) { arms }` as a value, its refused `@match` form in code included.
pub(crate) fn parse_match_expr(p: &mut Parser<'_>) -> CompletedMarker {
    stmt::in_value(p, |p| parse_match(p, StmtList::Code))
}

/// [`parse_match_expr`] of another language's `switch`, whose arms aren't Laros's either. The error at
/// that word stands for them, and not for what's wrong with the value in its parentheses.
pub(crate) fn parse_match_with_foreign_arms(p: &mut Parser<'_>) -> CompletedMarker {
    stmt::in_value(p, |p| parse_match_as(p, StmtList::Code, true))
}

/// `match (value) { arms }` that starts a statement of a `list`. In code it's a value like any
/// other, so more of one may follow, as in `match (a) { … }.run()` (Language specification →
/// Statements → Grammar).
pub(crate) fn parse_match_stmt(p: &mut Parser<'_>, list: StmtList) -> CompletedMarker {
    let whole = match list {
        // The value of its `@{ }`.
        StmtList::Insertion => parse_match_expr(p),
        StmtList::UiBody | StmtList::Code => {
            let ctx = p.ctx().in_match_stmt();
            p.with_ctx(ctx, |p| parse_match(p, list))
        }
    };
    match list {
        StmtList::UiBody => whole,
        StmtList::Code | StmtList::Insertion => parse_rest_of_expr(p, whole),
    }
}

/// `match (value) { arms }`, whose arms hold what a block of a `list` does.
fn parse_match(p: &mut Parser<'_>, list: StmtList) -> CompletedMarker {
    parse_match_as(p, list, false)
}

/// [`parse_match`], whose arms are the mistake that an error before them says, where they're `said`.
fn parse_match_as(p: &mut Parser<'_>, list: StmtList, said: bool) -> CompletedMarker {
    let m = p.start();
    eat_stray_at(p);
    p.bump(); // `match`
    let header = parse_match_header(p, "match");
    let from = p.checkpoint();
    if header == HeaderEnd::Broken && !p.at(SyntaxKind::L_BRACE) {
        // The `{` missing here is part of the header's one mistake, and its arms aren't.
        if p.at_colon_for_brace() {
            p.bump_as_error();
        }
        parse_unopened_arms(p, list);
    } else {
        let arms = match list {
            StmtList::UiBody => parse_match_arm_block,
            StmtList::Code | StmtList::Insertion => parse_code_arms,
        };
        stmt::parse_body_after(p, header, arms);
    }
    if said {
        p.repeat_errors_since(from);
    }
    m.complete(p, SyntaxKind::MATCH_EXPR)
}

/// `(value)` of a `match` or an `@match`; `keyword` is which.
pub(crate) fn parse_match_header(p: &mut Parser<'_>, keyword: &str) -> HeaderEnd {
    p.keyword_paren_header(keyword, read_matched_value)
}

/// The value in the header of a `match` or an `@match`.
pub(crate) fn read_matched_value(p: &mut Parser<'_>) {
    if !stmt::at_unclosed_header_end(p) {
        expect_expr_in(p, S065::ValueOfAMatch {});
    }
}

/// `{ arms }` of an `@match`, or of a `match` in a block that produces markup.
pub(crate) fn parse_match_arm_block(p: &mut Parser<'_>) {
    parse_arm_block(p, StmtList::UiBody);
}

/// `{ arms }` of a `match` that is a value, or a statement of plain code.
fn parse_code_arms(p: &mut Parser<'_>) {
    parse_arm_block(p, StmtList::Code);
}

/// `{ arms }`, whose blocks hold statements of `list`. A `{` that's missing is one error, and the [arms are still read](parse_unopened_arms).
fn parse_arm_block(p: &mut Parser<'_>, list: StmtList) {
    if !p.at(SyntaxKind::L_BRACE) {
        if p.at_colon_for_brace() {
            let colon = p.current_range();
            p.error_instead("{", colon);
            p.bump_as_error();
        } else {
            p.error_expected(Missing::Sign("{"));
        }
        parse_unopened_arms(p, list);
        return;
    }
    let _ = p.nested(Nest::Block, |p| {
        p.bump(); // `{`
        parse_arms(p, SyntaxKind::R_BRACE, list);
        p.expect_close();
    });
}

/// Arms, one per line, up to `end` (`Lines(MatchArm)`, Language specification → How to read this
/// specification → Grammar notation).
pub(crate) fn parse_match_arm_list(p: &mut Parser<'_>, end: SyntaxKind) {
    parse_arms(p, end, StmtList::Code);
}

fn parse_arms(p: &mut Parser<'_>, end: SyntaxKind, list: StmtList) {
    p.arm_lists.push(p.nest.len());
    let mut lines = LineItems::of_cases();
    let mut commas = ArmCommas::default();
    while !p.at(end) && !p.at(SyntaxKind::EOF) {
        // An arm takes the `;` after it, so one here follows another, or no arm.
        if p.at(SyntaxKind::SEMI) {
            lines.skip_extra_semis(p);
            continue;
        }
        if lines.eat_end_or_placeholder(p) {
            continue;
        }
        if p.at(SyntaxKind::COMMA) {
            commas.take(p);
            lines.separated();
            continue;
        }
        if p.take_closing_tags() {
            lines.separated();
            continue;
        }
        if p.at_stray_close().is_some() {
            p.skip_extra_closes(|_, _| true);
            lines.separated();
            continue;
        }
        let before = p.checkpoint();
        let item = lines.start(p);
        parse_match_arm(p, list);
        lines.finish(p, item);
        p.ensure_progress(before);
    }
    p.arm_lists.pop();
    commas.report(p);
}

/// Whether an arm starts at lookahead token `n`, where a statement may stand too. None starts with a
/// pattern and a `=>`, but a test's, as in `mock name => value` and `assert (n) => n`. And up to the
/// `=>` of its type, `mount () => void leave = f` only looks like an arm.
pub(super) fn is_arm_and_no_statement(p: &mut Parser<'_>, n: usize) -> bool {
    let at_test_stmt = is_test_word(p, n) && p.nth(n + 1) != SyntaxKind::FAT_ARROW;
    !at_test_stmt && arm_starts_at(p, n) && !stmt::at_word_before_type(p, n)
}

/// `Pattern => value`, or an [arm of another language](super::foreign_arms). What stands between the
/// pattern and the `=>` on the arm's line is one error node: a token no pattern can start
/// (`+ => 1`) is the pattern's one error, and the arm keeps its value with no pattern. A line with no
/// `=>` and no pattern is no arm: its text is one error node of the list (Compiler → 12. Diagnostics
/// → What stops a flood of follow-on errors, rule 1).
pub(super) fn parse_match_arm(p: &mut Parser<'_>, list: StmtList) {
    if word_at(p, 0) {
        parse_arm_from_word(p, list);
        return;
    }
    let m = p.start();
    let before = p.checkpoint();
    let has_pattern = if p.at(SyntaxKind::GT) || (p.at(SyntaxKind::LT) && !p.at_tag_start()) {
        p.error_here(S203 {}); // `>= 90 =>`
        false
    } else {
        parse_patterns(p)
    };
    if p.eat_swallowed_block() || parse_rest_of_arm(p, before, has_pattern, list) || has_pattern {
        m.complete(p, SyntaxKind::MATCH_ARM);
    } else {
        m.abandon(p);
    }
}

/// The `=>` of the arm that began at `arm`, and what it holds. Returns whether it has one. The arm may lack
/// its pattern, which is its one mistake then.
pub(super) fn parse_rest_of_arm(
    p: &mut Parser<'_>,
    arm: Checkpoint,
    has_pattern: bool,
    list: StmtList,
) -> bool {
    if !p.eat(SyntaxKind::FAT_ARROW) {
        // A pattern that broke, its bracket left open included, is the arm's one mistake:
        // the `=>` missing after it is part of it.
        if has_pattern && !p.found_mistake_since(arm) {
            if at_test(p) {
                p.error_here(S203 {});
            } else {
                p.error_expected(Missing::Arrow);
            }
        }
        if !skip_to_arrow(p, has_pattern) {
            return false;
        }
    }
    if let Some(rest) = parse_after_arrow(p, arm, list)
        && !p.found_mistake_since(arm)
    {
        rest.report(p);
    }
    true
}

/// Whether a test of another language stands behind an arm's pattern: `n if n > 1`, `n when n > 1`, or the
/// rest of the range `60..=89`.
fn at_test(p: &mut Parser<'_>) -> bool {
    let is_one = p.at(SyntaxKind::KW_IF)
        || p.at_contextual_kw("when")
        || p.text()[p.current_token_start()..].starts_with("..");
    is_one && !p.current_break_before()
}

/// Skips what stands on the arm's line before its `=>` as one error node, and takes that. Returns
/// whether there was one. Where the arm `has_pattern`, its line may end already; else the token where
/// the pattern should be starts it.
fn skip_to_arrow(p: &mut Parser<'_>, has_pattern: bool) -> bool {
    let junk = p.start();
    let junk_start = p.checkpoint();
    while !p.at(SyntaxKind::EOF)
        && !p.at(SyntaxKind::R_BRACE)
        && !p.at(SyntaxKind::FAT_ARROW)
        && !(p.current_break_before() && (has_pattern || p.consumed_since(junk_start)))
        && !p.at_enclosing_close_bracket()
    {
        p.skip_construct();
    }
    junk.complete_unless_empty(p, SyntaxKind::ERROR);
    p.eat(SyntaxKind::FAT_ARROW)
}

/// What an arm that starts at `arm` holds after its `=>`, and what [belongs to it](RestOfArm) behind that.
/// Whoever asks reports the rest.
fn parse_after_arrow(p: &mut Parser<'_>, arm: Checkpoint, list: StmtList) -> Option<RestOfArm> {
    if !at_statement_below(p) && missing_value_at_line_end(p, "=>") {
        return None;
    }
    if list != StmtList::UiBody {
        stmt::skip_return_before_value(p);
    }
    let held = p.checkpoint();
    parse_held(p, arm, list);
    RestOfArm::read(p, held, list)
}

/// A block, a value or a statement, for an arm that began at `arm`.
fn parse_held(p: &mut Parser<'_>, arm: Checkpoint, list: StmtList) {
    let takes_values = list == StmtList::UiBody || p.ctx().arms_give_values();
    let at = usize::from(stray_at_keyword(p).is_some());
    let held = match p.nth(at) {
        SyntaxKind::L_BRACE => Some(parse_value_or_block(p, list)),
        SyntaxKind::KW_FOR => p.node_of(|p| stmt::parse_stmt(p, list)),
        SyntaxKind::KW_IF => Some(parse_arm_if(p, list, takes_values)),
        SyntaxKind::KW_MATCH => {
            let inner = laros_base::maybe_grow(|| parse_match(p, list));
            Some(parse_rest_of_expr(p, inner))
        }
        // As a value, an assignment is the same mistake as in any other.
        _ if at_statement(p) && !(takes_values && stmt::at_assignment(p)) => {
            parse_statement(p, list, takes_values)
        }
        _ if list == StmtList::UiBody && at_text(p) => {
            stmt::parse_text_line(p);
            return;
        }
        _ if takes_values => expect_expr_after(p, "=>"),
        _ => parse_value_or_assignment(p),
    };
    if held.is_none() || at_arm_end(p) {
        return;
    }
    let from = p.checkpoint();
    let is_said = p.found_mistake_since(arm);
    p.recover_rest_of_statement();
    if let Some(rest) = p.span_since(from).filter(|_| !is_said) {
        p.error_over(S147::SeveralThings {}, rest);
    }
}

/// Whether the arm before the cursor ends there: at its line's end, at a bracket that closes around
/// it, or where another arm follows on its line, with a `,` or a `;` before it or nothing.
fn at_arm_end(p: &mut Parser<'_>) -> bool {
    if p.at_line_item_end()
        || p.at(SyntaxKind::PLACEHOLDER)
        || p.at_stray_close().is_some()
        || p.at_any_closing_tag()
        || word_at(p, 0)
    {
        return true;
    }
    let start = p.current_token_start();
    (p.at(SyntaxKind::COMMA) && ends_after_comma(p, 0)) || arrow_ahead(p, start, |_| true)
}

/// Whether nothing of the arm stands after the `,` at lookahead token `n`.
fn ends_after_comma(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_break_before(n + 1)
        || matches!(
            p.nth(n + 1),
            SyntaxKind::R_BRACE | SyntaxKind::SEMI | SyntaxKind::EOF
        )
}

/// Whether the line below the arm's `=>` starts with a statement that starts like no value and no
/// declaration. It's the arm's, since a `match` holds nothing but arms.
fn at_statement_below(p: &mut Parser<'_>) -> bool {
    let starts_with_name = is_test_word(p, 0) || p.at_contextual_kw("after");
    p.current_break_before()
        && (p.current().is_statement_word()
            || stmt::at_assignment(p)
            || (starts_with_name && at_statement_only(p)))
}

/// Whether a statement that starts like no value stands at the cursor, on the line of the arm's `=>` or
/// the one below. A type and a name with no `=` after them are two words, not a declaration.
pub(super) fn at_statement(p: &mut Parser<'_>) -> bool {
    if p.current_break_before() {
        return at_statement_below(p);
    }
    if p.is_type_then_value_ident() {
        let name = p.scan_type_lookahead(0).unwrap_or_default();
        return p.nth(name + 1) == SyntaxKind::EQ;
    }
    at_statement_only(p)
}

/// The statement at the cursor. A declaration is an error node with one error, since nothing could read what it
/// declares, and so is any statement in an arm that `takes_values`. What's wrong in one is reported as it
/// would be in braces, and then that's the one error.
fn parse_statement(
    p: &mut Parser<'_>,
    list: StmtList,
    takes_values: bool,
) -> Option<CompletedMarker> {
    let from = p.checkpoint();
    let read = p.node_of(|p| stmt::parse_stmt(p, list))?;
    if !takes_values && is_statement_alone(read.kind(p)) {
        return Some(read);
    }
    let refused = read.precede(p).complete(p, SyntaxKind::ERROR);
    if !p.found_mistake_since(from) {
        report_statement(p, from);
    }
    Some(refused)
}

/// Whether a node of `kind` is a statement that does something by itself, and no declaration.
const fn is_statement_alone(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::ASSIGN_STMT
            | SyntaxKind::WHILE_STMT
            | SyntaxKind::RETURN_STMT
            | SyntaxKind::BREAK_STMT
            | SyntaxKind::CONTINUE_STMT
            | SyntaxKind::AFTER_RESPONSE_STMT
            | SyntaxKind::ASSERT_STMT
            | SyntaxKind::MOCK_STMT
            | SyntaxKind::PROVIDE_STMT
    )
}

/// Reports the statement read since `from` as one that needs braces. Writing them is a guess for a `return`, which
/// may also be meant for the whole `match`.
fn report_statement(p: &mut Parser<'_>, from: Checkpoint) {
    let Some(statement) = p.span_since(from) else {
        return;
    };
    let word = code_at(p, statement.start().into());
    if word.kind != SyntaxKind::KW_RETURN {
        let first_line = first_line_of(p.text(), statement);
        p.error_over(S147::SeveralThings {}, first_line);
        return;
    }
    let braces = [
        (TextRange::empty(statement.start()), "{ ".to_owned()),
        (TextRange::empty(statement.end()), " }".to_owned()),
    ];
    let edit = Edit {
        safe: false,
        ..p.edit_of(braces)
    };
    p.error_with_edit(S147::Return {}, range_usize(word.start, word.end), edit);
}

/// Whether the arm holds text where its value would be, as in `Loading => Loading more`. A `,` that
/// ends the arm isn't text, nor is what stands before another arm on the line.
fn at_text(p: &mut Parser<'_>) -> bool {
    let start = p.current_token_start();
    stmt::at_text_line(p)
        && !(p.nth(1) == SyntaxKind::COMMA && ends_after_comma(p, 1))
        && !arrow_ahead(p, start, |_| true)
}

/// Whether the cursor stands directly among the arms of a `match`, in no bracket of an arm's: there
/// a line may start the next arm.
pub(crate) fn directly_in_arms(p: &Parser<'_>) -> bool {
    p.arm_lists.last() == Some(&p.nest.len())
}

/// Whether an arm starts at lookahead token `n`: a pattern, with its `=>` on the same line, or several
/// with a `,` in place of the `|`. A lambda starts with a `(`, which no pattern
/// does. A `=>` alone tells nothing.
pub(super) fn arm_starts_at(p: &mut Parser<'_>, n: usize) -> bool {
    let starts_none = matches!(
        p.nth(n),
        SyntaxKind::L_PAREN | SyntaxKind::FAT_ARROW | SyntaxKind::COMMA
    );
    !starts_none && {
        let start = usize::from(p.nth_range(n).start());
        arrow_ahead(p, start, |kind| {
            is_in_pattern(kind) || kind == SyntaxKind::COMMA
        })
    }
}

/// Whether a `=>` stands [near](read_near) the token at byte `start`, in no bracket, with no line break and no
/// `;` before it, and with only tokens before it that are `allowed`, or stand in brackets.
fn arrow_ahead(p: &mut Parser<'_>, start: usize, allowed: fn(SyntaxKind) -> bool) -> bool {
    let arrow = read_near(p, start, |p| {
        let mut token = code_at(p, start);
        while token.kind != SyntaxKind::FAT_ARROW {
            let end = match token.kind {
                SyntaxKind::EOF
                | SyntaxKind::STRING_OPEN
                | SyntaxKind::SEMI
                | SyntaxKind::R_PAREN
                | SyntaxKind::R_BRACKET
                | SyntaxKind::R_BRACE => return None,
                kind if !allowed(kind) => return None,
                kind if kind.closing_bracket().is_some() => end_nearby(p, token.start)?,
                _ => token.end,
            };
            token = Some(code_at(p, end)).filter(|next| !next.break_before)?;
        }
        Some(token)
    });
    arrow.is_some()
}

/// Whether a token of `kind` may stand in a pattern, outside its parentheses. The `<` of a type is
/// left out: a function type in it has a `=>` of its own.
pub(super) const fn is_in_pattern(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NAME
            | SyntaxKind::UNDERSCORE
            | SyntaxKind::DOT
            | SyntaxKind::PIPE
            | SyntaxKind::MINUS
            | SyntaxKind::NUMBER
            | SyntaxKind::DURATION_LIT
            | SyntaxKind::SIZE_LIT
            | SyntaxKind::PERCENT_LIT
            | SyntaxKind::STRING_CLOSE
            | SyntaxKind::KW_NULL
            | SyntaxKind::KW_TRUE
            | SyntaxKind::KW_FALSE
            | SyntaxKind::L_PAREN
    ) || kind.is_builtin_type()
}
