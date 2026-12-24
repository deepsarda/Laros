//! Python's `a if b else c`, with the condition between the two values (`S159`). Laros has it first, in
//! parentheses: `if (b) a else c` (Language specification → Expressions → Grammar). It's one error at
//! the `if`, which writes all of it.
//!
//! **An `if` straight after a value goes on with nothing in Laros**, but it may be the next statement
//! with nothing between them, as in `x = 1 if (b) { g() }`. So the [`else` tells](at_if_after_value),
//! with no brace before it.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, enough_to_show};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::atoms::is_primary_start;
use crate::parser::expr::code_to_write::code_of;
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::expr::pratt::{ReadExpr, parse_operators};
use crate::parser::expr::ternary::general_form;
use crate::parser::expr::{missing_value_after, missing_value_at_line_end};
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Checkpoint, CompletedMarker, Parser, note, token};

/// Whether the `if` of Python's conditional stands at the cursor, straight after a value.
pub(super) fn at_if_after_value(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::KW_IF) {
        return false;
    }
    let over_lines = p.goes_on_over_lines();
    if p.current_break_before() && !over_lines {
        return false;
    }
    let start = usize::from(p.current_range().end());
    let first = code_at(p, start);
    let mut tags = TagStarts::after(SyntaxKind::KW_IF);
    let mut at = start;
    // In `[a if (b) 1 else 2]` a `,` is missing, and the `if` is one of Laros's.
    if first.kind == SyntaxKind::L_PAREN && (over_lines || !first.break_before) {
        at = p.pass_unit(first, &mut tags);
        let next = code_at(p, at);
        let starts_value = match next.kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => false,
            SyntaxKind::LT => p.end_of_element_in_code(next, &tags).is_some(),
            kind => is_primary_start(kind),
        };
        if starts_value {
            return false;
        }
    }
    loop {
        let token = code_at(p, at);
        if token.break_before && !over_lines {
            return false;
        }
        match token.kind {
            SyntaxKind::KW_ELSE => return at != start,
            SyntaxKind::KW_IF
            | SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::COLON
            | SyntaxKind::FAT_ARROW
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::EOF => return false,
            _ => at = p.pass_unit(token, &mut tags),
        }
    }
}

/// Part of what was read, for the advice to write in another place.
#[derive(Debug, Clone, Copy)]
struct Part {
    text: TextRange,
    in_parens: bool,
}

/// Reads the rest of Python's conditional at its [`if`](at_if_after_value), after `first`, the value it
/// has when the condition holds. That one began at `from`. In `a if b else c if d else e` the last
/// value is another one, and all of them are one mistake.
pub(super) fn parse_if_after_value(
    p: &mut Parser<'_>,
    first: ReadExpr,
    from: Checkpoint,
) -> ReadExpr {
    let is_statement = p.in_statement();
    let word = p.current_range();
    let mut value = part(p, first.whole);
    let whole = first.whole.precede(p);
    let mut choices = Vec::new();
    let mut has_else = true;
    while at_if_after_value(p) {
        p.bump(); // `if`
        let condition = read_part_after(p, "if");
        choices.push(value.zip(condition));
        value = None;
        has_else = p.eat(SyntaxKind::KW_ELSE);
        if !has_else {
            p.error_expected(token("else"));
            break;
        }
        value = read_part_after(p, "else");
    }
    if has_else {
        let advice = match in_laros(p, from, &choices, value, is_statement) {
            Some(code) => write_instead(&code),
            None => note(general_form(p, from, is_statement)),
        };
        let written = Arg::Text("a if b else c".into());
        p.error_at(Code::S159, word, [written, advice]);
    }
    ReadExpr::operand(whole.complete(p, SyntaxKind::ERROR))
}

/// `read`, straight after it.
fn part(p: &Parser<'_>, read: CompletedMarker) -> Option<Part> {
    Some(Part {
        text: read.span(p)?,
        in_parens: read.kind(p) == SyntaxKind::PAREN_EXPR,
    })
}

/// The value after the word `after`, with its operators, or nothing and an error. An `if` after it
/// is the caller's.
fn read_part_after(p: &mut Parser<'_>, after: &str) -> Option<Part> {
    if missing_value_at_line_end(p, after) {
        return None;
    }
    let Some(read) = laros_base::maybe_grow(|| parse_operators(p, 0)) else {
        missing_value_after(p, after);
        return None;
    };
    part(p, read.whole)
}

/// `if (b) a else c`, for the value and the condition of each of `choices` and the `last` value, all
/// read since `from`. In a statement each value is a branch, which needs braces. `None` where the code
/// has a mistake, or a part of it has no form on one line.
fn in_laros(
    p: &Parser<'_>,
    from: Checkpoint,
    choices: &[Option<(Part, Part)>],
    last: Option<Part>,
    is_statement: bool,
) -> Option<String> {
    let branch = |value: Part| {
        let code = code_of(p, value.text, from)?;
        Some(if is_statement {
            format!("{{ {code} }}")
        } else {
            code
        })
    };
    let mut code = String::new();
    for choice in choices {
        let (value, condition) = (*choice)?;
        let tested = code_of(p, condition.text, from)?;
        let value = branch(value)?;
        // `(b)` has the parentheses already.
        code += &if condition.in_parens {
            format!("if {tested} {value} else ")
        } else {
            format!("if ({tested}) {value} else ")
        };
        if enough_to_show(&code).len() < code.len() {
            return Some(code); // A message shows no more of it.
        }
    }
    Some(code + &branch(last?)?)
}
