//! A `,` behind a statement, on its line: JavaScript's comma operator, or several values, as Python
//! returns them. Laros has neither.

use laros_base::TextRange;
use laros_diagnostics::{Edit, messages::S067};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::parts::{end_of_brackets, end_of_value};

/// Reports the `,` at `comma`, behind the statement that starts at byte `before`. Only between two that
/// do something does a `;` say what was meant: in `a, b = f()` and `return a, b` it would leave `a` or
/// `b` alone.
pub(super) fn report_comma(p: &mut Parser<'_>, comma: TextRange, before: usize) {
    let after = after_action(p, comma.end().into());
    let gives_back = matches!(
        code_at(p, before).kind,
        SyntaxKind::KW_RETURN | SyntaxKind::KW_RAISE
    );
    if gives_back || after.is_none() {
        p.error_at(S067::CommaBetweenValues {}, comma);
        return;
    }
    p.error_at(S067::Comma {}, comma);
    let does_something =
        after_action(p, before).is_some_and(|next| next.start == usize::from(comma.start()));
    if does_something {
        p.fix_last_error(Edit::safe_replace(p.anchor(comma), ";"));
    }
}

/// What follows the call or the assignment that starts at byte `at`, if one does.
fn after_action(p: &mut Parser<'_>, at: usize) -> Option<Ahead> {
    let mut next = code_at(p, at);
    let mut is_call = false;
    while next.kind == SyntaxKind::NAME {
        next = code_at(p, next.end);
        is_call = false;
        while matches!(next.kind, SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET) && !next.break_before
        {
            is_call = next.kind == SyntaxKind::L_PAREN;
            let end = end_of_brackets(p, next.start)?;
            next = code_at(p, end);
        }
        if next.kind == SyntaxKind::DOT {
            next = code_at(p, next.end);
        } else if next.break_before {
            return is_call.then_some(next);
        }
    }
    let is_assignment = matches!(
        next.kind,
        SyntaxKind::EQ
            | SyntaxKind::PLUS_EQ
            | SyntaxKind::MINUS_EQ
            | SyntaxKind::STAR_EQ
            | SyntaxKind::SLASH_EQ
            | SyntaxKind::PERCENT_EQ
    );
    if is_assignment {
        let value = code_at(p, next.end);
        return Some(end_of_value(p, value).next);
    }
    is_call.then_some(next)
}
