//! A call of a function by its name, read ahead of the cursor: `useState<number>(0)`,
//! `React.useRef(null)` or `require("fs")`.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::parts::end_of_brackets;

/// The most tokens of a type, or of a call's type arguments, that are read, a pair of brackets as one.
pub(crate) const MOST_TYPE_TOKENS: usize = 64;

/// The `>` that closes the type arguments which start with `open`. They may be of any type that
/// TypeScript has, `ReturnType<typeof setTimeout>` too. An operator between values stands in none:
/// `a < b && c > d` is two comparisons.
pub(crate) fn close_of_type_args(p: &mut Parser<'_>, open: Ahead) -> Option<Ahead> {
    let mut depth = 0usize;
    let mut token = open;
    for _ in 0..MOST_TYPE_TOKENS {
        let mut end = token.end;
        match token.kind {
            SyntaxKind::LT => depth += 1,
            SyntaxKind::GT if depth == 1 => return Some(token),
            SyntaxKind::GT => depth -= 1,
            SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET | SyntaxKind::L_PAREN => {
                end = end_of_brackets(p, token.start)?;
            }
            SyntaxKind::EOF
            | SyntaxKind::AMP_AMP
            | SyntaxKind::PIPE_PIPE
            | SyntaxKind::PLUS
            | SyntaxKind::STAR
            | SyntaxKind::SLASH
            | SyntaxKind::PERCENT
            | SyntaxKind::EQ_EQ
            | SyntaxKind::BANG_EQ
            | SyntaxKind::LT_EQ
            | SyntaxKind::SEMI
            | SyntaxKind::EQ
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_BRACKET
            | SyntaxKind::R_PAREN => return None,
            _ => {}
        }
        token = code_at(p, end);
    }
    None
}
