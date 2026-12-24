//! A call of a function by its name, read ahead of the cursor: `useState<number>(0)`,
//! `React.useRef(null)` or `require("fs")`.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::parts::end_of_brackets;

/// The parts of a call, by where they stand.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NamedCall {
    /// The function's name, without the `React.` before it.
    pub(crate) name: TextRange,
    /// What stands in its `<…>`.
    pub(crate) type_args: Option<TextRange>,
    pub(crate) open: Ahead,
    /// Where its `)` ends.
    pub(crate) end: usize,
    /// Whether its statement ends there too.
    pub(crate) is_last: bool,
}

/// The call that starts at byte `at`.
pub(crate) fn call_at(p: &mut Parser<'_>, at: usize) -> Option<NamedCall> {
    let mut name = code_at(p, at);
    if &p.text()[name.start..name.end] == "React" {
        let dot = code_at(p, name.end);
        if dot.kind == SyntaxKind::DOT {
            name = code_at(p, dot.end);
        }
    }
    if name.kind != SyntaxKind::NAME {
        return None;
    }
    let mut open = code_at(p, name.end);
    let mut type_args = None;
    if open.kind == SyntaxKind::LT {
        let close = close_of_type_args(p, open)?;
        type_args = Some(range_usize(open.end, close.start));
        open = code_at(p, close.end);
    }
    if open.kind != SyntaxKind::L_PAREN || open.break_before {
        return None;
    }
    let end = end_of_brackets(p, open.start)?;
    let after = code_at(p, end);
    let is_last = after.starts_another(SyntaxKind::R_PAREN)
        || matches!(
            after.kind,
            // Or the next name's declaration, after a `,`.
            SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::R_BRACE | SyntaxKind::EOF
        );
    Some(NamedCall {
        name: range_usize(name.start, name.end),
        type_args,
        open,
        end,
        is_last,
    })
}

/// The most tokens of a call's type arguments that are read, a pair of brackets as one.
const MOST_TYPE_TOKENS: usize = 64;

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

impl NamedCall {
    /// The first token of its first argument, if it has one.
    pub(crate) fn first_argument(self, p: &Parser<'_>) -> Option<Ahead> {
        let first = code_at(p, self.open.end);
        (first.kind != SyntaxKind::R_PAREN).then_some(first)
    }
}
