//! Expression, string literal, lambda, `match`, and pattern parsers.
//!
//! Uses precedence climbing (Language specification → Expressions → Precedence; Compiler → 10. The
//! front end → The parser → Its method) with iterative prefix/postfix loops and
//! `stacker::maybe_grow` for deep nesting.

mod args;
mod arm_commas;
mod arm_patterns;
mod arms;
mod arrow_member;
mod assign_ops;
mod atoms;
mod brace_scan;
mod code_to_write;
mod condition_decl;
mod element_ahead;
mod foreign_arms;
mod foreign_infix;
mod foreign_ops;
mod if_after_value;
mod if_expr;
mod inner_braces;
mod is_test;
mod lambda;
mod misplaced_assign;
mod null_signs;
mod number;
mod operators;
mod own_names;
mod patterns;
mod postfix;
mod pratt;
mod record_map;
mod rest_of_arm;
mod shorthand;
mod spare_braces;
mod statement_signs;
mod statements_in_braces;
mod steps;
mod strings;
mod ternary;
mod timer;
mod unopened_arms;
mod unread_code;

use laros_diagnostics::{
    Edit, Message, NoteId,
    messages::{S065, S094},
};

use crate::SyntaxKind;
use crate::lexer::starts_hole;
use crate::parser::expr::foreign_infix::{foreign_infix_at, infix_word_at};
use crate::parser::expr::misplaced_assign::{
    at_declared, at_swapped_unequal, parse_declared, parse_swapped_unequal, refuse_assignments,
};
use crate::parser::expr::pratt::ReadExpr;
use crate::parser::expr::steps::mend_step;
use crate::parser::stmt::starts_statement_only;
use crate::parser::type_scan::TypeNames;
use crate::parser::{CompletedMarker, Nest, Parser, decls};

pub(crate) use self::args::{parse_arg_list, parse_arg_list_inner};
pub(crate) use self::arms::{
    directly_in_arms, parse_match_arm_block, parse_match_arm_list, parse_match_expr,
    parse_match_header, parse_match_stmt, parse_match_with_foreign_arms, read_matched_value,
};
pub(crate) use self::assign_ops::{at_assign_op, bump_assign_op};
pub(super) use self::atoms::is_primary_start;
pub(crate) use self::atoms::parse_path_expr;
pub(crate) use self::code_to_write::LEFT_OUT;
pub(super) use self::code_to_write::needs_parens_behind_not;
pub(crate) use self::condition_decl::{at_let, parse_let};
pub(super) use self::element_ahead::ElementEnds;
pub(crate) use self::foreign_infix::{is_infix_word, write_instead};
pub(crate) use self::foreign_ops::at_foreign_word;
pub(crate) use self::inner_braces::without_inner_braces;
pub(crate) use self::lambda::eat_arrow;
pub(super) use self::own_names::{OwnNames, is_name_of_file, is_type_of_file};
pub(crate) use self::postfix::{parse_field_suffix, parse_index_suffix};
pub(super) use self::spare_braces::SpareBraces;
pub(super) use self::statement_signs::start_with_statement;
pub(super) use self::steps::ReadStep;
pub(crate) use self::strings::{parse_string_expr, parse_string_without_values};
pub(crate) use self::ternary::at_ternary;
pub(crate) use self::unread_code::value_in_laros;

/// Whether an expression starts at the cursor: a prefix operator, or a primary
/// expression, a lambda's `(` included.
pub(crate) fn at_expr_start(p: &mut Parser<'_>) -> bool {
    operators::is_prefix_op(p.current()) || atoms::at_primary_start(p)
}

/// Parses any expression. An assignment is none, so a `=` or a `+=` after the expression is one
/// error, with its right side (Language specification → Expressions → Precedence, rule 2).
pub(crate) fn parse_expr(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let read = read_value(p)?;
    Some(refuse_assignments(p, read))
}

/// Parses the expression that a statement starts with: all of it, or the target of an assignment,
/// whose `=` is the caller's.
pub(crate) fn parse_expr_or_target(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    // The one in an `@{ }` is its value.
    let is_value = p
        .nest
        .last()
        .is_some_and(|open| starts_hole(p.text()[open.at].as_bytes()));
    if is_value {
        let ctx = p.ctx().outside_statement();
        return p.with_ctx(ctx, parse_value_or_target);
    }
    let ctx = p.ctx().statement(p.nest.len());
    let from = p.checkpoint();
    let value = p.with_ctx(ctx, parse_value_or_target)?;
    let whole = value.span(p);
    mend_step(p, from, whole);
    Some(value)
}

/// Parses a value where an assignment may stand too, so that a `=` after it is the caller's.
fn parse_value_or_target(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    Some(read_expr(p)?.whole)
}

/// [`read_expr`] where no assignment can stand, so that a `name :=` is a mistake of its own. In a
/// condition it has [another error](condition_decl).
fn read_value(p: &mut Parser<'_>) -> Option<ReadExpr> {
    read_value_with(p, |p| pratt::parse_expr_bp(p, 0))
}

/// [`read_value`] up to a `?` or an `if` that goes on with the value as another language's choice.
fn read_value_before_choice(p: &mut Parser<'_>) -> Option<ReadExpr> {
    read_value_with(p, |p| pratt::parse_operators(p, 0))
}

fn read_value_with(p: &mut Parser<'_>, operators: ReadValue<ReadExpr>) -> Option<ReadExpr> {
    if !p.in_condition() && at_declared(p) {
        return Some(parse_declared(p));
    }
    let read = read_expr_with(p, operators)?;
    Some(read_past_unequal(p, read))
}

/// `left`, and all that goes on with it behind a `=!`, where one stands at the cursor and no assignment can.
fn read_past_unequal(p: &mut Parser<'_>, left: ReadExpr) -> ReadExpr {
    let mut read = left;
    while at_swapped_unequal(p) {
        let compared = parse_swapped_unequal(p, read);
        read = ReadExpr::operand(pratt::parse_rest_of_expr(p, compared.whole));
    }
    read
}

/// Reads what goes on behind a `=!` after `value`, which is all of a statement so far in an `@{ }` of markup.
/// No code there assigns anything, and only the one of an event may have been meant to, as a function.
pub(crate) fn read_past_unequal_in_insertion(p: &mut Parser<'_>, value: CompletedMarker) {
    if !statement_signs::is_in_handler(p, value) {
        read_past_unequal(p, ReadExpr::operand(value));
    }
}

fn read_expr(p: &mut Parser<'_>) -> Option<ReadExpr> {
    read_expr_with(p, |p| pratt::parse_expr_bp(p, 0))
}

/// A lambda, or what `operators` reads.
fn read_expr_with(p: &mut Parser<'_>, operators: ReadValue<ReadExpr>) -> Option<ReadExpr> {
    laros_base::maybe_grow(|| {
        lambda::skip_async(p);
        if let Some(head) = lambda::head_at(p) {
            let ctx = p.ctx().outside_condition().outside_statement();
            let lambda = p.with_ctx(ctx, |p| lambda::parse_lambda(p, head));
            Some(ReadExpr::operand(lambda))
        } else {
            operators(p)
        }
    })
}

/// Parses the value the grammar requires after `after` (an operator, `=`, `:`, `=>`, a
/// keyword): when there's none, reports one error, that it's missing, right behind that,
/// and writes no node for it (Language specification → How to read this specification → Grammar
/// notation; Compiler → 10. The front end → The parser → Where a statement ends).
pub(crate) fn expect_expr_after(p: &mut Parser<'_>, after: &str) -> Option<CompletedMarker> {
    expect_after(p, after, parse_expr)
}

/// [`expect_expr_after`] for a lambda's body, where an assignment may stand.
fn expect_body_after(p: &mut Parser<'_>, after: &str) -> Option<CompletedMarker> {
    let from = p.checkpoint();
    let body = expect_after(p, after, parse_value_or_target)?;
    let whole = body.span(p);
    mend_step(p, from, whole);
    Some(body)
}

/// What reads a value.
type ReadValue<T = CompletedMarker> = fn(&mut Parser<'_>) -> Option<T>;

/// [`expect_expr_after`] for the value that `read` reads.
fn expect_after<T>(p: &mut Parser<'_>, after: &str, read: ReadValue<T>) -> Option<T> {
    if missing_value_at_line_end(p, after) {
        return None;
    }
    let (parsed, reported) = parse_past_closing_tags(p, read);
    if parsed.is_none() && !reported {
        missing_value_after(p, after);
    }
    parsed
}

/// The value at the cursor, past the closing tags that stand in its place and close nothing, as in
/// `(</p> a)`. Returns whether there were any: a value missing after one is the same mistake, and
/// the next line's is none of its.
fn parse_past_closing_tags<T>(p: &mut Parser<'_>, read: ReadValue<T>) -> (Option<T>, bool) {
    let any = p.take_closing_tags();
    if any && p.current_break_before() {
        return (None, any);
    }
    (read(p), any)
}

/// [`expect_expr_after`] for the value of a statement, after its `=` or `+=`: where it's
/// missing, the statement is broken, and the rest of its line is part of that one error
/// rather than the start of another statement (Compiler → The front end → The parser →
/// Recovery, rule 3): `x = function() {}` is one error. A `)` or `]` that closes nothing
/// is its own error, and ends the statement as a `;` would.
pub(crate) fn expect_stmt_value_after(p: &mut Parser<'_>, after: &str) -> Option<CompletedMarker> {
    let value = expect_expr_after(p, after);
    if value.is_none() && p.at_stray_close().is_none() {
        p.recover_rest_of_statement();
    }
    value
}

/// Parses a value the grammar requires where no single token comes before it (like an
/// `if`'s condition): when there's none, reports one error, `message`, right behind the token before.
pub(crate) fn expect_expr_in(
    p: &mut Parser<'_>,
    message: impl Into<Message>,
) -> Option<CompletedMarker> {
    expect_in(p, message, parse_expr)
}

/// [`expect_expr_in`] for the value that `read` reads.
fn expect_in(
    p: &mut Parser<'_>,
    message: impl Into<Message>,
    read: ReadValue,
) -> Option<CompletedMarker> {
    let (parsed, reported) = parse_past_closing_tags(p, read);
    if parsed.is_none() && !reported {
        missing_value_in(p, message);
    }
    parsed
}

/// Reports `message` where a value is missing at the current token.
fn missing_value_in(p: &mut Parser<'_>, message: impl Into<Message>) {
    if !report_loop(p) && !p.report_stray_close() {
        p.error_missing_here(message);
    }
}

/// Reports that a value is missing after `after` at the end of that one's line when the next line [isn't
/// the value](at_line_of_its_own), and returns whether it did.
pub(crate) fn missing_value_at_line_end(p: &mut Parser<'_>, after: &str) -> bool {
    let is_missing = at_line_of_its_own(p);
    if is_missing {
        p.error_missing_above(after, NoteId::MissingValue);
    }
    is_missing
}

/// Whether the cursor starts a line with something that no value or type of the line above starts
/// like: a declaration, a statement or the next arm of a `match` (Compiler → 10. The front end → The
/// parser → Recovery, rule 3). In parentheses, a map or a record literal none of them starts, but the
/// next argument, entry or field does. In a list a line always goes on with the one above.
fn at_line_of_its_own(p: &mut Parser<'_>) -> bool {
    if p.at_named_item_below() {
        return true;
    }
    let around = p.innermost_bracket();
    if !p.current_break_before() || !matches!(around, None | Some(Nest::Block)) {
        return false;
    }
    let is_own = (arms::directly_in_arms(p)
        && (arms::arm_starts_at(p, 0) || foreign_arms::word_at(p, 0)))
        || ((at_statement_only(p) || decls::at_declaration(p)) && !at_value_that_goes_on(p));
    if is_own {
        p.note_own_line();
    }
    is_own
}

/// Whether the cursor starts a line with something that isn't the type which the line above lacks: a
/// line [of its own](at_line_of_its_own), or, where a statement can start, what no type starts like,
/// or a value like `log.info("x")`. A type there, `Todo` or `lib.Todo`, is the one above's.
fn at_line_without_type(p: &mut Parser<'_>) -> bool {
    if at_line_of_its_own(p) {
        return true;
    }
    if !p.current_break_before()
        || !matches!(p.innermost_bracket(), None | Some(Nest::Block))
        || p.in_value_before_else()
    {
        return false;
    }
    let next = p.current();
    let is_own = if decls::at_type_start(p) {
        at_value_by_its_name(p)
    } else {
        !foreign_infix::ends_value(next)
            && !p.continues_value_at(0)
            && !matches!(next, SyntaxKind::COLON | SyntaxKind::QUESTION)
    };
    if is_own {
        p.note_own_line();
    }
    is_own
}

/// Whether a name stands at the cursor, or the path to one, with what only a value has after it, as
/// in `log.info(…)`, `todos[0]` and `user?.name`. A type's name starts uppercase, so `Circle(r)`
/// is none: it's a pattern.
fn at_value_by_its_name(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    let mut last = 0;
    while p.nth(last + 1) == SyntaxKind::DOT && p.nth(last + 2) == SyntaxKind::NAME {
        last += 2;
    }
    if p.nth_text(last).starts_with(char::is_uppercase) {
        return false;
    }
    // Past the type arguments of a call, as in `todos.map<Card>(…)`.
    let after = p
        .scan_type_args_lookahead(last + 1, TypeNames::Laros)
        .unwrap_or(last + 1);
    match p.nth(after) {
        SyntaxKind::QUESTION_DOT
        | SyntaxKind::REFUSED_PLUS_PLUS
        | SyntaxKind::REFUSED_MINUS_MINUS => true,
        SyntaxKind::L_PAREN => !p.nth_break_before(after),
        // `int[]` is another language's type.
        SyntaxKind::L_BRACKET => {
            !p.nth_break_before(after) && p.nth(after + 1) != SyntaxKind::R_BRACKET
        }
        _ => false,
    }
}

/// Whether a declaration or a statement starts at the cursor that no value starts like. A test's own
/// words, such as `mock`, are names there unless a value's first token follows them on their line.
fn at_statement_only(p: &mut Parser<'_>) -> bool {
    if !is_test_word(p, 0) {
        return starts_statement_only(p);
    }
    let after = p.nth(1);
    !p.nth_break_before(1)
        && !matches!(after, SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET)
        && (after == SyntaxKind::BANG || atoms::is_primary_start(after))
}

/// Whether a value that reads like a type, or like a declaration's word, stands at the cursor with a
/// [word that goes on with it](at_word_after_value): `Plan.Pro cleanup {`, `() => Todo cleanup {` and
/// `page cleanup {` are mounted values with what cleans them up, and declare no `cleanup`.
fn at_value_that_goes_on(p: &mut Parser<'_>) -> bool {
    let after = match p.scan_type_lookahead(0) {
        Some(after) => after,
        None if p.at(SyntaxKind::NAME) => 1,
        None => return false,
    };
    at_word_after_value(p, after)
}

/// Whether the `cleanup { … }` after a mounted value stands at lookahead token `n`.
pub(crate) fn at_cleanup(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_is_contextual_kw(n, "cleanup") && p.nth(n + 1) == SyntaxKind::L_BRACE
}

/// Whether the word at lookahead token `n`, after a value, goes on with it rather than being a name:
/// `cleanup {` after a mounted value, or `as` and the like, which other languages have there.
pub(crate) fn at_word_after_value(p: &mut Parser<'_>, n: usize) -> bool {
    at_cleanup(p, n) || infix_word_at(p, n).is_some()
}

/// Whether an operator of another language stands at the cursor, straight after a value, so what
/// starts its line here goes on with the one above.
pub(crate) fn at_foreign_infix(p: &mut Parser<'_>) -> bool {
    foreign_infix_at(p).is_some()
}

/// Whether the word at lookahead token `n` starts a statement in a test's body, where the cursor is
/// (Language specification → Statements → Statements in a test).
fn is_test_word(p: &mut Parser<'_>, n: usize) -> bool {
    p.test_stmts()
        && ["assert", "mock", "provide"]
            .into_iter()
            .any(|word| p.nth_is_contextual_kw(n, word))
}

/// Reports that a value is missing after `after` at the current token. An empty hole in quotes is said
/// to be one, as one in a page's text is, unless its sign, the `${` of other languages, is what's wrong
/// first. A binary operator standing there on the same line takes its right side with it into one error
/// node, so `price +* 2` has one error and no second reading (Compiler → 10. The front end → The
/// parser → Recovery).
pub(crate) fn missing_value_after(p: &mut Parser<'_>, after: &str) {
    if after == "@{"
        && p.at(SyntaxKind::R_BRACE)
        && let Some(sign) = p.last_token_range()
        && p.text()[sign].starts_with('@')
    {
        let hole = sign.cover(p.current_range());
        p.error_at(S065::ValueInPage {}, hole);
        p.fix_last_error(Edit::unsafe_replace(p.anchor(hole), ""));
        return;
    }
    missing_here(p, after, NoteId::MissingValue);
}

/// [`missing_value_after`] for a type.
fn missing_type_after(p: &mut Parser<'_>, after: &str) {
    missing_here(p, after, NoteId::MissingType);
    p.fix_by_taking_out_joint();
}

/// Reports the `for` at the cursor, where a value goes: that has none (Language specification → Patterns →
/// Arms, rule 3). Tells whether one stands there, on the line of what it follows.
fn report_loop(p: &mut Parser<'_>) -> bool {
    let is_loop = p.at(SyntaxKind::KW_FOR) && !p.current_break_before();
    if is_loop {
        let word = p.current_range();
        p.error_at(S094::Loop {}, word);
    }
    is_loop
}

/// Reports that `what` is missing at the current token, after `after`.
fn missing_here(p: &mut Parser<'_>, after: &str, what: NoteId) {
    if (what == NoteId::MissingValue && report_loop(p))
        || p.report_stray_close()
        || p.take_closing_tags()
    {
        return;
    }
    p.error_missing(after, what);
    pratt::wrap_stray_infix_operand(p);
}
