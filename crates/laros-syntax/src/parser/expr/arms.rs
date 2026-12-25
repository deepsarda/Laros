//! `match (value) { arms }` and its arms (Language specification → Patterns → Arms).
//!
//! **An arm without braces is a value, or one statement**: an `if` or a `for`. Anything more on its
//! line is one mistake, whatever it's made of, and so is another statement after the `=>`: those go
//! in braces. The next arm starts on the next line, or after an `=>` further on in this one.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{
    Arg, Code, NoteId,
    messages::{S023, S071, S087, S146, S147, S148},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::lexer::refused::StepUse;
use crate::parser::ahead::code_at;
use crate::parser::expr::code_to_write::quote_code;
use crate::parser::expr::foreign_arms::{self, parse_after_pattern, parse_arm_from_word};
use crate::parser::expr::if_expr::parse_arm_if;
use crate::parser::expr::patterns::parse_pattern;
use crate::parser::expr::pratt::parse_rest_of_expr;
use crate::parser::expr::record_map::parse_value_or_block;
use crate::parser::expr::rest_of_arm::RestOfArm;
use crate::parser::expr::spare_braces::take_spare_braces;
use crate::parser::expr::steps::as_all_of;
use crate::parser::expr::unopened_arms::{at_colon_for_brace, parse_unopened_arms, skip_colon};
use crate::parser::expr::{
    at_assign_op, at_statement_only, expect_expr_after, expect_expr_in, in_value_of, is_test_word,
    missing_value_at_line_end,
};
use crate::parser::lines::{LineItems, first_line_of};
use crate::parser::stmt::{StmtList, eat_stray_at, stray_at_keyword};
use crate::parser::{Checkpoint, CompletedMarker, HeaderEnd, Nest, Parser, note, stmt, token};

/// `match (value) { arms }` as a value, its refused `@match` form in code included. One that's all of an arm
/// has a value where the `match` around it does.
pub(crate) fn parse_match_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let before = &p.text()[..p.current_token_start()];
    let is_arm = directly_in_arms(p) && before.trim_end().ends_with("=>");
    let ctx = p.ctx().in_arms(!is_arm || p.ctx().is_in_arms_of_value());
    p.with_ctx(ctx, |p| {
        stmt::in_value(p, |p| parse_match(p, StmtList::Code))
    })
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
            let ctx = p.ctx().in_arms(false);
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
        if at_colon_for_brace(p) {
            skip_colon(p, true);
        }
        parse_unopened_arms(p, list);
    } else {
        let arms = match list {
            StmtList::UiBody => parse_showing_arms,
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
    p.keyword_paren_header(keyword, |p| read_matched_value(p, keyword))
}

/// The value in the header of a `match` or an `@match`; `keyword` is which.
pub(crate) fn read_matched_value(p: &mut Parser<'_>, keyword: &str) {
    if !stmt::at_unclosed_header_end(p) {
        in_value_of(p, keyword, |p| {
            expect_expr_in(p, keyword, S087 { word: keyword });
        });
    }
}

/// `{ arms }` of an `@match`, whose arms produce markup.
pub(crate) fn parse_match_arm_block(p: &mut Parser<'_>) {
    parse_arm_block(p, StmtList::UiBody, false);
}

/// `{ arms }` of a `match` in a block that produces markup.
fn parse_showing_arms(p: &mut Parser<'_>) {
    parse_arm_block(p, StmtList::UiBody, true);
}

/// `{ arms }` of a `match` that is a value, or a statement of plain code.
fn parse_code_arms(p: &mut Parser<'_>) {
    parse_arm_block(p, StmtList::Code, true);
}

/// `{ arms }`, whose blocks hold statements of `list`. After an `@match`, which isn't `in_code`,
/// goes text. A `{` that's missing is one error, and the [arms are still read](parse_unopened_arms).
fn parse_arm_block(p: &mut Parser<'_>, list: StmtList, in_code: bool) {
    if !p.at(SyntaxKind::L_BRACE) {
        if at_colon_for_brace(p) {
            skip_colon(p, false);
        } else {
            p.error_expected(token("{"));
        }
        parse_unopened_arms(p, list);
        return;
    }
    let _ = p.nested(Nest::Block, |p| {
        p.bump(); // `{`
        parse_arms(p, SyntaxKind::R_BRACE, list, in_code);
        p.expect_close();
    });
}

/// Arms, one per line, up to `end` (`Lines(MatchArm)`, Language specification → How to read this
/// specification → Grammar notation).
pub(crate) fn parse_match_arm_list(p: &mut Parser<'_>, end: SyntaxKind) {
    parse_arms(p, end, StmtList::Code, true);
}

fn parse_arms(p: &mut Parser<'_>, end: SyntaxKind, list: StmtList, in_code: bool) {
    p.arm_lists.push(p.nest.len());
    let mut lines = LineItems::default();
    let mut prev_arm_failed = false;
    while !p.at(SyntaxKind::EOF) {
        if p.at(end) {
            if !(in_code && skip_extra_braces(p)) {
                break;
            }
            lines.separated();
            prev_arm_failed = false;
            continue;
        }
        // An arm takes the `;` after it, so one here follows another, or no arm.
        if p.at(SyntaxKind::SEMI) {
            lines.skip_extra_semis(p, NoteId::AMatchArm);
            prev_arm_failed = false;
            continue;
        }
        if lines.eat_end_or_placeholder(p, NoteId::AnotherArm) {
            prev_arm_failed = false;
            continue;
        }
        if p.at(SyntaxKind::COMMA) {
            stray_arm_comma(p, !prev_arm_failed, lines.after_clean_item());
            p.eat(SyntaxKind::SEMI);
            lines.separated();
            prev_arm_failed = false;
            continue;
        }
        if p.take_closing_tags() {
            lines.separated();
            prev_arm_failed = false;
            continue;
        }
        if p.at_stray_close().is_some() {
            p.skip_extra_closes(|_, _| true);
            lines.separated();
            prev_arm_failed = false;
            continue;
        }
        let before = p.checkpoint();
        let item = lines.start(p);
        parse_match_arm(p, list);
        prev_arm_failed = p.found_mistake_since(before);
        lines.finish(p, item, NoteId::AnotherArm);
        p.ensure_progress(before, note(NoteId::AMatchArm));
    }
    p.arm_lists.pop();
}

/// Whether an arm starts at lookahead token `n`, where a statement may stand too. None starts with a
/// pattern and a `=>`, but a test's, as in `mock name => value` and `assert (n) => n`. And up to the
/// `=>` of its type, `mount () => void leave = f` only looks like an arm.
pub(super) fn is_arm_and_no_statement(p: &mut Parser<'_>, n: usize) -> bool {
    let at_test_stmt = is_test_word(p, n) && p.nth(n + 1) != SyntaxKind::FAT_ARROW;
    !at_test_stmt && arm_starts_at(p, n) && !stmt::at_word_before_type(p, n)
}

/// Skips the `}`s at the cursor that are one too many, as in `1 => { save() }}`, as one error node
/// with one error, and returns whether they are. **The arm that follows tells**, since [no statement
/// starts like one](is_arm_and_no_statement). Inside an arm of another `match` it may be that one's,
/// so there a `}` always closes. So it does where the `{`s of the code around it need [every `}`
/// there is](super::spare_braces).
fn skip_extra_braces(p: &mut Parser<'_>) -> bool {
    if p.arm_lists.len() > 1 {
        return false;
    }
    let mut run = 1;
    while p.nth(run) == SyntaxKind::R_BRACE {
        run += 1;
    }
    if !is_arm_and_no_statement(p, run) || !take_spare_braces(p, run) {
        return false;
    }
    let first = p.current_range();
    let err = p.start();
    for _ in 0..run {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
    p.error_at(
        S148 {
            close: p.quote(first),
        },
        first,
    );
    true
}

/// A comma between two arms, or after the last one, is a syntax error: arms are items on
/// lines (Language specification → How to read this specification → Grammar notation). It's one
/// error node, reported unless the arm before it reported an error of its own. Straight after a
/// clean arm the fix is certain: drop the comma before a line break or the `}`, and write `;` in
/// its place before an arm on the same line. A `;` after it ends the arm already, and two would be
/// a mistake of their own, so there the comma can only go.
pub(super) fn stray_arm_comma(p: &mut Parser<'_>, report: bool, after_clean_arm: bool) {
    let comma = p.current_range();
    let before_semi = p.nth(1) == SyntaxKind::SEMI;
    let ends_line = before_semi
        || p.nth_break_before(1)
        || matches!(p.nth(1), SyntaxKind::R_BRACE | SyntaxKind::EOF);
    let m = p.start();
    p.bump(); // `,`
    m.complete(p, SyntaxKind::ERROR);
    if !report {
        return;
    }
    let fix = if before_semi {
        note(NoteId::EndTheArmAtItsSemicolon)
    } else {
        note(NoteId::EndTheArmWithoutComma)
    };
    if after_clean_arm {
        let replacement = if ends_line { "" } else { ";" };
        p.error_with_fix(S071 { fix }, comma, replacement);
    } else {
        p.error_at(S071 { fix }, comma);
    }
}

/// `Pattern => value`, or an [arm of another language](foreign_arms). What stands between the
/// pattern and the `=>` on the arm's line is one error node: a token no pattern can start
/// (`+ => 1`) is the pattern's one error, and the arm keeps its value with no pattern. A line with no
/// `=>` and no pattern is no arm: its text is one error node of the list (Compiler → 12. Diagnostics
/// → What stops a flood of follow-on errors, rule 1).
pub(super) fn parse_match_arm(p: &mut Parser<'_>, list: StmtList) {
    if let Some(word) = foreign_arms::word_at(p, 0) {
        parse_arm_from_word(p, word, list);
        return;
    }
    let m = p.start();
    let several = p.start();
    let before = p.checkpoint();
    let has_pattern = parse_pattern(p);
    if p.eat_swallowed_block() {
        several.abandon(p);
        m.complete(p, SyntaxKind::MATCH_ARM);
        return;
    }
    if has_pattern && foreign_arms::at_rest_of_foreign_arm(p) {
        parse_after_pattern(p, several, before, list);
        m.complete(p, SyntaxKind::MATCH_ARM);
        return;
    }
    several.abandon(p);
    if !p.eat(SyntaxKind::FAT_ARROW) {
        // A pattern that broke, its bracket left open included, is the arm's one mistake:
        // the `=>` missing after it is part of it.
        if has_pattern && !p.found_mistake_since(before) {
            p.error_expected(token("=>"));
        }
        if !skip_to_arrow(p, has_pattern) {
            if has_pattern {
                m.complete(p, SyntaxKind::MATCH_ARM);
            } else {
                m.abandon(p);
            }
            return;
        }
    }
    let head = m.span(p);
    if let Some(rest) = parse_after_arrow(p, head, before, list)
        && !p.found_mistake_since(before)
    {
        rest.report(p, head);
    }
    m.complete(p, SyntaxKind::MATCH_ARM);
}

/// Skips what stands on the arm's line before its `=>` as one error node, and takes that. Returns
/// whether there was one. Where the arm `has_pattern`, its line may end already; else the token where
/// the pattern should be starts it.
pub(super) fn skip_to_arrow(p: &mut Parser<'_>, has_pattern: bool) -> bool {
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

/// What an arm holds after its `=>`, and what [belongs to it](RestOfArm) behind that. `head` is the arm
/// up to there, and `arm` is where it starts. Whoever asks reports the rest.
pub(super) fn parse_after_arrow(
    p: &mut Parser<'_>,
    head: Option<TextRange>,
    arm: Checkpoint,
    list: StmtList,
) -> Option<RestOfArm> {
    if !at_statement_word_below(p) && missing_value_at_line_end(p, "=>") {
        return None;
    }
    if list != StmtList::UiBody {
        stmt::skip_return_before_value(p);
    }
    let held = p.checkpoint();
    parse_held(p, head, arm, list);
    RestOfArm::read(p, held, list)
}

/// A block, an `if` or a `for`, or a value, for an arm that began at `arm` and stands in `head` so far.
fn parse_held(p: &mut Parser<'_>, head: Option<TextRange>, arm: Checkpoint, list: StmtList) {
    let from = p.checkpoint();
    let at = usize::from(stray_at_keyword(p).is_some());
    let value = match p.nth(at) {
        SyntaxKind::L_BRACE => Some(parse_value_or_block(p, list)),
        SyntaxKind::KW_FOR if list == StmtList::UiBody => p.node_of(|p| stmt::parse_stmt(p, list)),
        SyntaxKind::KW_FOR => p.node_of(stmt::parse_for_stmt),
        SyntaxKind::KW_IF => Some(parse_arm_if(p, list)),
        SyntaxKind::KW_MATCH if list == StmtList::UiBody => {
            let inner = parse_match(p, list);
            Some(parse_rest_of_expr(p, inner))
        }
        _ if at_statement(p) => {
            parse_statement_without_braces(p, list);
            return;
        }
        _ if list == StmtList::UiBody && at_text(p) => {
            stmt::parse_text_line(p);
            return;
        }
        _ => {
            let value = parse_arm_value(p, head);
            as_all_of(p, value.and_then(|value| value.span(p)), StepUse::Arm);
            value
        }
    };
    let Some(value) = value.filter(|_| !at_arm_end(p)) else {
        return;
    };
    if p.found_mistake_since(arm) {
        p.recover_rest_of_statement();
        return;
    }
    if at_assign_op(p, 0) {
        let whole = value.precede(p);
        p.skip_rest_of_line();
        whole.complete(p, SyntaxKind::ERROR);
        report_statement(p, from);
    } else {
        let from = p.checkpoint();
        p.recover_rest_of_statement();
        if let Some(rest) = p.span_since(from) {
            let first_line = first_line_of(p.text(), rest);
            let quoted = p.quote(first_line);
            let advice = note(NoteId::RemoveItOrPutAllInBraces);
            p.error_over(
                S147 {
                    found: quoted,
                    fix: advice,
                },
                rest,
            );
        }
    }
}

/// Whether the arm before the cursor ends there: at its line's end, at a bracket that closes around
/// it, or where another arm follows on its line, with a `,` or a `;` before it or nothing.
fn at_arm_end(p: &mut Parser<'_>) -> bool {
    if p.at_line_item_end()
        || p.at(SyntaxKind::PLACEHOLDER)
        || p.at_stray_close().is_some()
        || p.at_any_closing_tag()
        || foreign_arms::word_at(p, 0).is_some()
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

/// Whether the line below the arm's `=>` starts with a word that starts a statement and nothing
/// else. It's the arm's, since a `match` holds nothing but arms: a `for` is all right there, and the
/// others need braces.
fn at_statement_word_below(p: &mut Parser<'_>) -> bool {
    p.current_break_before()
        && matches!(
            p.current(),
            SyntaxKind::KW_FOR
                | SyntaxKind::KW_WHILE
                | SyntaxKind::KW_RETURN
                | SyntaxKind::KW_BREAK
                | SyntaxKind::KW_CONTINUE
                | SyntaxKind::KW_MUT
        )
}

/// Whether a statement that no arm holds without braces starts at the cursor, on the line of the
/// arm's `=>` or the one below. A type and a name with no `=` after them are two words, not a
/// declaration.
fn at_statement(p: &mut Parser<'_>) -> bool {
    if p.current_break_before() {
        return at_statement_word_below(p);
    }
    if p.is_type_then_value_ident() {
        let name = p.scan_type_lookahead(0).unwrap_or_default();
        return p.nth(name + 1) == SyntaxKind::EQ;
    }
    at_statement_only(p)
}

/// The statement at the cursor as an error node with one error. It's read as a statement, so what's
/// wrong in it is reported as it would be in braces, and then that's the one error.
fn parse_statement_without_braces(p: &mut Parser<'_>, list: StmtList) {
    let from = p.checkpoint();
    let err = p.start();
    stmt::parse_stmt(p, list);
    err.complete(p, SyntaxKind::ERROR);
    if !p.found_mistake_since(from) {
        report_statement(p, from);
    }
}

/// Reports the statement read since `from` as one that needs braces.
fn report_statement(p: &mut Parser<'_>, from: Checkpoint) {
    if let Some(statement) = p.span_since(from) {
        let first_line = first_line_of(p.text(), statement);
        let quoted = quote_code(p, first_line);
        p.error_over(S146 { statement: quoted }, first_line);
    }
}

/// Whether the arm holds text where its value would be, as in `Loading => Loading more`. A `,` that
/// ends the arm isn't text, nor is what stands before another arm on the line.
fn at_text(p: &mut Parser<'_>) -> bool {
    let start = p.current_token_start();
    stmt::at_text_line(p)
        && !(p.nth(1) == SyntaxKind::COMMA && ends_after_comma(p, 1))
        && !arrow_ahead(p, start, |_| true)
}

/// An arm's value after its `=>`; `head` is the arm up to it. A value that is one `@{ }`
/// gets the arm's own `S023`, whose fix is the arm written without it (Language
/// specification → Markup → Modes → Back to code with @).
fn parse_arm_value(p: &mut Parser<'_>, head: Option<TextRange>) -> Option<CompletedMarker> {
    let at_brace = p.at(SyntaxKind::AT_BRACE);
    let before = p.checkpoint();
    let value = expect_expr_after(p, "=>");
    let (Some(head), Some(whole), true) = (head, value, at_brace) else {
        return value;
    };
    let Some(span) = p.span_since(before) else {
        return value;
    };
    if whole.kind(p) != SyntaxKind::INSERTION_EXPR || !p.text()[span].ends_with('}') {
        return value;
    }
    // The code between the value's `@{` and `}`.
    let (start, end) = (usize::from(span.start()), usize::from(span.end()));
    let inner = range_usize(start + "@{".len(), end - "}".len());
    let inner = if p.text()[inner].trim().is_empty() {
        Arg::Text("…".into())
    } else {
        quote_code(p, inner)
    };
    let head = quote_code(p, head);
    let sign = TextRange::at(span.start(), TextSize::of("@{"));
    if let Some(own) = p.error_since(before, Code::S062, sign) {
        p.replace_error(
            own,
            S023 {
                arrow: head,
                value: inner,
            },
            sign,
        );
    }
    value
}

/// Whether the cursor stands directly among the arms of a `match`, in no bracket of an arm's: there
/// a line may start the next arm.
pub(crate) fn directly_in_arms(p: &Parser<'_>) -> bool {
    p.arm_lists.last() == Some(&p.nest.len())
}

/// Whether an arm starts at lookahead token `n`: a pattern, with its `=>` on the same line, or several
/// with a [`,` in place of the `|`](super::arm_patterns). A lambda starts with a `(`, which no pattern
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

/// Whether a `=>` stands on the line of the token at byte `start`, in no bracket and before the next
/// `;`, with only tokens before it that are `allowed`, or stand in brackets.
fn arrow_ahead(p: &Parser<'_>, start: usize, allowed: fn(SyntaxKind) -> bool) -> bool {
    let mut at = start;
    let mut depth = 0_usize;
    loop {
        let token = code_at(p, at);
        if token.break_before && at != start {
            return false;
        }
        match token.kind {
            SyntaxKind::EOF | SyntaxKind::STRING_OPEN => return false,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                let Some(outer) = depth.checked_sub(1) else {
                    return false;
                };
                depth = outer;
            }
            SyntaxKind::FAT_ARROW if depth == 0 => return true,
            SyntaxKind::SEMI if depth == 0 => return false,
            kind if depth == 0 && !allowed(kind) => return false,
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE => depth += 1,
            _ => {}
        }
        at = token.end;
    }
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
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::L_PAREN
    )
}
