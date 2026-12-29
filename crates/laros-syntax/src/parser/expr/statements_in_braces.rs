//! Statements in braces where a value goes: `on:click=@{{ open = true }}` (`S197`). The braces there are a
//! map's, so nothing in them can run. What was meant is a function, whose body is that block:
//! `() => { open = true }` (Language specification → Expressions → Lambdas). Among statements the braces are
//! what's too much (Language specification → Statements → Grammar). Behind a `=` the steps work out a
//! variable's value, and an arrow would make a function of it. They go into a function that's called there.
//!
//! **An event takes a function, and a line of its own takes a statement**, so braces there hold statements
//! when they start with no key. Anywhere else `x = { a = 1 }` may mean a field, and only two things tell: a
//! word that no value starts with, and a variable that's made there.

use laros_diagnostics::messages::S197;

use crate::SyntaxKind;
use crate::parser::expr::brace_scan::{
    start_with_if_or_markup_as_key, start_with_statement, start_with_word,
};
use crate::parser::{CompletedMarker, Parser, stmt};

/// Reads the braces at the cursor, if they hold statements: as a block, with one error. In the tree
/// it's a lambda's body where a value goes, so what it does is known, and else it stands in an error
/// node.
pub(super) fn parse_statements_in_braces(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let open = p.current_range();
    let before = p.text()[..usize::from(open.start())].trim_end();
    let in_place = p.in_statement()
        && (p.current_break_before() || before.is_empty() || before.ends_with(['{', '}', ';']));
    let at = usize::from(open.start());
    let holds_statements = if in_place || is_of_event(before) {
        !at_name_alone(p) && !p.spread_at(1) && start_with_statement(p, at)
    } else {
        start_with_word(p, at) || start_with_variable(p)
    };
    if !holds_statements || start_with_if_or_markup_as_key(p, at) {
        return None;
    }
    let from = p.checkpoint();
    let whole = p.start();
    let ctx = p.ctx().outside_condition().outside_statement();
    p.with_ctx(ctx, stmt::parse_block);
    let braces = p.span_since(from).unwrap_or(open);
    let kind = if in_place {
        p.error_leftover(open);
        SyntaxKind::ERROR
    } else {
        if before.ends_with('=') {
            p.error_at(S197::StepsOfAValue {}, braces);
        } else {
            p.error_with_wider_fix(S197::StatementsInBraces {}, braces, open, "() => {");
        }
        SyntaxKind::LAMBDA_EXPR
    };
    Some(whole.complete(p, kind))
}

/// Whether the braces at the cursor start with a variable that's made there, like `number half = total / 2`. Its
/// type may be another language's word, like `const`.
fn start_with_variable(p: &mut Parser<'_>) -> bool {
    let word = (p.nth(1) == SyntaxKind::NAME).then_some(2);
    let name = p.scan_type_lookahead(1).or(word);
    name.is_some_and(|name| p.nth(name) == SyntaxKind::NAME && p.nth(name + 1) == SyntaxKind::EQ)
}

/// Whether the braces at the cursor start with a name alone, as in JavaScript's `{ x, y }`.
fn at_name_alone(p: &mut Parser<'_>) -> bool {
    p.nth(1) == SyntaxKind::NAME && matches!(p.nth(2), SyntaxKind::COMMA | SyntaxKind::R_BRACE)
}

/// Whether the text `before` a value ends with the `@{` of an event's attribute, `on:click=@{`, or
/// with that of a component's, `onPick=@{`.
fn is_of_event(before: &str) -> bool {
    let name = before
        .strip_suffix("@{")
        .and_then(|before| before.trim_end().strip_suffix('='))
        .map(str::trim_end)
        .and_then(|before| {
            let is_of_name =
                |c: char| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_' | '.');
            before.rsplit(|c| !is_of_name(c)).next()
        });
    name.and_then(|name| name.strip_prefix("on"))
        .is_some_and(|event| event.starts_with(|c: char| c == ':' || c.is_ascii_uppercase()))
}
