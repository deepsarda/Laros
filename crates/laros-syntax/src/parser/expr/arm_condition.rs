//! A condition behind the pattern of an arm, as Rust, Scala and Python have it:
//! `number n if n > 1 => "a"`.
//!
//! **An arm of Laros is a pattern and what stands behind its `=>`** (Language specification → Patterns →
//! Grammar), so the `if` goes there: `number n => if (n > 1) …`. No later arm is tried when it doesn't
//! hold, so what it gives then is for the reader to write.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::closes::continues_value;
use crate::parser::expr::code_to_write::LEFT_OUT;
use crate::parser::expr::foreign_arms::is_sign;
use crate::parser::expr::foreign_infix::starts_right_side;
use crate::parser::expr::operators::is_infix_op;
use crate::parser::parts::{end_of_brackets, end_of_unit};

/// The condition of an arm.
#[derive(Debug)]
pub(super) struct Condition {
    /// Its `if`.
    pub(super) word: TextRange,
    /// What it tests, in parentheses.
    test: String,
}

impl Condition {
    /// Reads the condition at the cursor, up to the arm's `=>` or what stands for it, as one error node.
    pub(super) fn read(p: &mut Parser<'_>) -> Option<Self> {
        let start = p.current_token_start();
        let word = code_at(p, start);
        let end = end_of_condition(p, word)?;
        let word = p.current_range();
        let m = p.start();
        p.bump(); // `if`
        let from = p.checkpoint();
        let first = p.current_token_start();
        while p.current_token_start() < end {
            p.skip_construct();
        }
        m.complete(p, SyntaxKind::ERROR);
        // It was skipped, so nothing else is told of it.
        let test = p.span_since(from).map_or_else(
            || LEFT_OUT.to_owned(),
            |condition| p.value_in_laros(condition),
        );
        // `(a) || (b)` needs its own.
        let first = code_at(p, first);
        let in_parens = first.kind == SyntaxKind::L_PAREN
            && end_of_brackets(p, first.start).is_some_and(|close| code_at(p, close).start == end);
        let test = if in_parens { test } else { format!("({test})") };
        Some(Self { word, test })
    }

    /// What the arm holds, as Laros writes it.
    pub(super) fn as_body(&self) -> String {
        format!("if {} {LEFT_OUT}", self.test)
    }
}

/// Where the condition ends that starts with `word`, on the line of the pattern before it: at the
/// arm's `=>`, or the `:` or the `->` that stands for one. `None` where there's none. It goes on over
/// a line's end next to an operator, as any value does.
pub(super) fn end_of_condition(p: &mut Parser<'_>, word: Ahead) -> Option<usize> {
    if word.kind != SyntaxKind::KW_IF || word.break_before {
        return None;
    }
    let mut at = word.end;
    let mut after_operator = false;
    // The `?` of JavaScript's `a ? b : c` that have no `:` yet.
    let mut choices = 0usize;
    loop {
        let token = code_at(p, at);
        if token.break_before && !after_operator && !continues_value(token.kind, true) {
            return None;
        }
        match token.kind {
            SyntaxKind::COLON if choices > 0 => {
                choices -= 1;
                at = token.end;
            }
            SyntaxKind::QUESTION if at_choice(p, token) => {
                choices += 1;
                at = token.end;
            }
            kind if kind == SyntaxKind::FAT_ARROW || is_sign(p, token) => {
                return (at != word.end).then_some(token.start);
            }
            SyntaxKind::EOF
            | SyntaxKind::SEMI
            | SyntaxKind::COMMA
            | SyntaxKind::KW_IF
            | SyntaxKind::KW_ELSE
            | SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET => return None,
            _ => at = end_of_unit(p, token),
        }
        after_operator = is_infix_op(token.kind);
    }
}

/// Whether the `?` at `question` is JavaScript's, of `a ? b : c` or of `a ?: b`. Laros's own ends a value.
fn at_choice(p: &mut Parser<'_>, question: Ahead) -> bool {
    let next = code_at(p, question.end);
    starts_right_side(next.kind) || (next.kind == SyntaxKind::COLON && next.start == question.end)
}
