//! Expression, string literal, lambda, `match`, and pattern parsers.
//!
//! Uses precedence climbing (Language specification → Expressions → Precedence; Compiler → 10. The
//! front end → The parser → Its method) with iterative prefix/postfix loops and
//! `stacker::maybe_grow` for deep nesting.

mod after_tested_type;
mod args;
mod arm_condition;
mod arm_patterns;
mod arms;
mod arrow_member;
mod assign_ops;
mod atoms;
mod brace_scan;
mod called_class;
mod choice;
mod code_to_write;
mod condition_decl;
mod element_ahead;
mod foreign_arms;
mod foreign_infix;
mod foreign_ops;
mod if_after_value;
mod if_expr;
mod is_test;
mod lambda;
mod made_with;
mod misplaced_assign;
mod mixed_nullish;
mod new_by_target;
mod new_class;
mod new_list;
mod new_map;
mod null_signs;
mod number;
mod operators;
mod own_names;
mod patterns;
mod postfix;
mod pratt;
mod record_map;
mod refused;
mod rest_of_arm;
mod shorthand;
mod spare_braces;
mod statement_signs;
mod statements_in_braces;
mod step_lines;
mod steps;
mod strings;
mod ternary;
mod test_before;
mod timer;
mod typeof_test;
mod unopened_arms;
mod unread_code;
mod without_repeats;

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::refused::{StepLine, StepUse};
use crate::lexer::starts_hole;
use crate::parser::expr::foreign_infix::{foreign_infix_at, infix_word_at};
use crate::parser::expr::misplaced_assign::{at_declared, parse_declared, refuse_assignments};
use crate::parser::expr::pratt::ReadExpr;
use crate::parser::expr::steps::{as_all_of, as_all_of_insertion};
use crate::parser::stmt::starts_statement_only;
use crate::parser::type_scan::TypeNames;
use crate::parser::{CompletedMarker, Nest, Parser, decls};

pub(crate) use self::args::{parse_arg_list, parse_arg_list_inner};
pub(crate) use self::arms::{
    directly_in_arms, parse_match_arm_block, parse_match_arm_list, parse_match_expr,
    parse_match_header, parse_match_stmt, parse_match_with_foreign_arms, read_matched_value,
};
pub(crate) use self::assign_ops::{at_assign_op, bump_assign_op, write_assignment_out};
pub(super) use self::atoms::is_primary_start;
pub(crate) use self::atoms::parse_path_expr;
pub(super) use self::brace_scan::BraceScans;
pub(super) use self::code_to_write::{
    is_operand, literal_in_laros, needs_parens_behind_not, quote_code, quote_operand,
    shown_on_its_line,
};
pub(super) use self::element_ahead::ElementEnds;
pub(crate) use self::foreign_infix::{is_infix_word, write_instead};
pub(crate) use self::foreign_ops::at_foreign_word;
pub(super) use self::own_names::{OwnNames, is_name_of_file, is_type_of_file};
pub(crate) use self::postfix::{parse_field_suffix, parse_index_suffix};
pub(super) use self::refused::ReadOperation;
pub(super) use self::spare_braces::SpareBraces;
pub(super) use self::statement_signs::start_with_statement;
pub(super) use self::step_lines::name_lines;
pub(super) use self::steps::ReadStep;
pub(crate) use self::strings::{parse_string, parse_string_expr};
pub(super) use self::ternary::QuestionScans;
pub(crate) use self::ternary::at_ternary_after_type;
pub(super) use self::typeof_test::Compared;
pub(crate) use self::unread_code::value_in_laros;
pub(super) use self::unread_code::{UnreadValue, code_ahead};
pub(super) use self::without_repeats::SetForList;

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
        let value = p.with_ctx(ctx, read_expr)?.whole;
        as_all_of_insertion(p, value.span(p));
        return Some(value);
    }
    let ctx = p.ctx().statement(p.nest.len());
    p.with_ctx(ctx, parse_value_or_target)
}

/// Parses a value where an assignment may stand too, so that a `=` after it is the caller's. So may one
/// for a `++`.
fn parse_value_or_target(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    read_all_of(p, StepUse::Statement)
}

/// [`parse_value_or_target`] for a branch without braces of an arm's `if`, which needs them for an
/// assignment.
fn parse_branch_of_arm(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    read_all_of(p, StepUse::Arm)
}

/// An expression, where a `++` that's all of it `stands` for more than a value.
fn read_all_of(p: &mut Parser<'_>, stands: StepUse) -> Option<CompletedMarker> {
    let read = read_expr(p)?.whole;
    as_all_of(p, read.span(p), stands);
    Some(read)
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
        Some(parse_declared(p))
    } else {
        read_expr_with(p, operators)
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
/// keyword): when there's none, reports one error, "a value is missing after …", at the
/// first token that can't start one, and writes no node for it
/// (Language specification → How to read this specification → Grammar notation; Compiler → 10. The
/// front end → The parser → Where a statement ends).
pub(crate) fn expect_expr_after(p: &mut Parser<'_>, after: &str) -> Option<CompletedMarker> {
    expect_after(p, after, parse_expr)
}

/// [`expect_expr_after`] for a lambda's body, where an assignment may stand. So may one for a `++`.
fn expect_body_after(p: &mut Parser<'_>, after: &str) -> Option<CompletedMarker> {
    expect_after(p, after, |p| read_all_of(p, StepUse::Body))
}

/// What reads a value.
type ReadValue<T = CompletedMarker> = fn(&mut Parser<'_>) -> Option<T>;

/// [`expect_expr_after`] for the value that `read` reads.
fn expect_after<T>(p: &mut Parser<'_>, after: &str, read: ReadValue<T>) -> Option<T> {
    if missing_value_at_line_end(p, after) {
        return None;
    }
    let word = if after == "of" && is_markups_header(p) {
        "@for"
    } else {
        after
    };
    let (parsed, reported) = in_value_of(p, word, |p| parse_past_closing_tags(p, read));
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
/// `if`'s condition): when there's none, reports one error, `code` with `args` ("a value is
/// missing: …"), at the first token that can't start one.
pub(crate) fn expect_expr_in(
    p: &mut Parser<'_>,
    code: Code,
    args: impl Into<Box<[Arg]>>,
) -> Option<CompletedMarker> {
    let args = args.into();
    let word = match args.first() {
        Some(Arg::Text(word)) => word.to_string(),
        _ => String::new(),
    };
    let value = in_value_of(p, &word, |p| expect_in(p, code, args, parse_expr));
    if word == "while" {
        as_all_of(p, value.and_then(|value| value.span(p)), StepUse::Test);
    }
    value
}

/// Runs `read`, which reads the value that `word` takes: the one after a `return`, or in the header of an
/// `if`. After any other word, or an operator, it's a part of the value around it.
pub(super) fn in_value_of<R>(
    p: &mut Parser<'_>,
    word: &str,
    read: impl FnOnce(&mut Parser<'_>) -> R,
) -> R {
    let line = match word {
        "return" | "raise" | "if" | "match" | "of" => StepLine::Above,
        "while" => StepLine::InLoop,
        "@if" | "@for" | "@match" => StepLine::Elsewhere,
        _ => return read(p),
    };
    let ctx = p.ctx().with_step_line(line);
    p.with_ctx(ctx, read)
}

/// Whether the header around the cursor is one of markup's, whose word starts with an `@`.
fn is_markups_header(p: &Parser<'_>) -> bool {
    let header = p.nest.last().filter(|open| open.nest == Nest::Header);
    header.is_some_and(|open| {
        let before = p.text()[..usize::from(open.at.start())].trim_end();
        before.ends_with("@for")
    })
}

/// [`expect_expr_in`] for the value that `read` reads.
fn expect_in(
    p: &mut Parser<'_>,
    code: Code,
    args: impl Into<Box<[Arg]>>,
    read: ReadValue,
) -> Option<CompletedMarker> {
    let (parsed, reported) = parse_past_closing_tags(p, read);
    if parsed.is_none() && !reported {
        missing_value_in(p, code, args);
    }
    parsed
}

/// Reports `code` with `args` ("a value is missing: …") at the current token.
pub(crate) fn missing_value_in(p: &mut Parser<'_>, code: Code, args: impl Into<Box<[Arg]>>) {
    if !p.report_stray_close() {
        p.error_here(code, args);
    }
}

/// Reports "a value is missing after `after`" at the end of `after`'s line when the next line [isn't
/// the value](at_line_of_its_own), and returns whether it did.
pub(crate) fn missing_value_at_line_end(p: &mut Parser<'_>, after: &str) -> bool {
    let end = line_end_before_another(p);
    if let Some(end) = end {
        p.error_missing_value(end, after);
    }
    end.is_some()
}

/// The end of the line above the cursor, when a [line of its own](at_line_of_its_own) follows it.
fn line_end_before_another(p: &mut Parser<'_>) -> Option<TextRange> {
    let another = at_line_of_its_own(p);
    last_token_end(p).filter(|_| another)
}

/// The end of the line above the cursor, when it needs a type and the line here [has
/// none](at_line_without_type).
fn line_end_before_no_type(p: &mut Parser<'_>) -> Option<TextRange> {
    let no_type = at_line_without_type(p);
    last_token_end(p).filter(|_| no_type)
}

/// The place straight after the token consumed last.
fn last_token_end(p: &Parser<'_>) -> Option<TextRange> {
    Some(TextRange::empty(p.last_token_range()?.end()))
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
        && (arms::arm_starts_at(p, 0) || foreign_arms::starts_at(p, 0)))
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
fn at_cleanup(p: &mut Parser<'_>, n: usize) -> bool {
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

/// Reports "a value is missing after `after`" at the current token. A binary operator
/// standing there on the same line takes its right side with it into one error node, so
/// `price +* 2` has one error and no second reading (Compiler → 10. The front end → The parser →
/// Recovery).
pub(crate) fn missing_value_after(p: &mut Parser<'_>, after: &str) {
    missing_here(p, |p, here| p.error_missing_value(here, after));
}

/// [`missing_value_after`] for a type.
fn missing_type_after(p: &mut Parser<'_>, after: &str) {
    missing_here(p, |p, here| p.error_missing_type(here, after));
}

/// Reports with `report` what's missing at the current token.
fn missing_here(p: &mut Parser<'_>, report: impl FnOnce(&mut Parser<'_>, TextRange)) {
    if p.report_stray_close() || p.take_closing_tags() {
        return;
    }
    let here = p.current_range();
    report(p, here);
    pratt::wrap_stray_infix_operand(p);
}
