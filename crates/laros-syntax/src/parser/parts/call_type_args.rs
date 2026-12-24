//! The type arguments of a call in a value read ahead of the cursor: the `<string, number>` of `new
//! Map<string, number>()`. The `,` in them ends nothing, and their `<` and `>` compare nothing.
//! `[a < b, c > d]` looks the same up to its `>`, and holds two comparisons.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::close_of_type_args;
use crate::parser::parts::type_end::{PREFIXES, is_types_name};

/// What the tokens passed so far say of a `<` after them.
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct Callee {
    /// The last one is a name.
    is_name: bool,
    /// It's the word `new`.
    is_new: bool,
    /// It's in the name after a `new`: `new lib.Map`.
    is_class: bool,
}

impl Callee {
    /// Passes `token`, and gives where the type arguments end that it opens, if it opens some: it's
    /// a `<` after a name, with a type after it, and a `(` follows the `>`. After a `new` that may
    /// be left out.
    pub(super) fn end_of_type_args(&mut self, p: &mut Parser<'_>, token: Ahead) -> Option<usize> {
        let before = *self;
        let is_name = token.kind == SyntaxKind::NAME;
        *self = Self {
            is_name,
            is_new: is_name && &p.text()[token.start..token.end] == "new",
            is_class: (is_name && (before.is_new || before.is_class))
                || (token.kind == SyntaxKind::DOT && before.is_class),
        };
        if token.kind != SyntaxKind::LT || !before.is_name || !starts_type(p, token.end) {
            return None;
        }
        let close = close_of_type_args(p, token)?;
        let next = code_at(p, close.end);
        let is_call = next.kind == SyntaxKind::L_PAREN && !next.break_before;
        (is_call || before.is_class).then_some(close.end)
    }
}

/// Whether a type may start at byte `at`, after a `<`. A value's name or a number there is
/// compared.
fn starts_type(p: &Parser<'_>, at: usize) -> bool {
    let first = code_at(p, at);
    match first.kind {
        SyntaxKind::NAME => {
            let mut name = first;
            // The last name of a path tells: `lib.Row`.
            loop {
                let dot = code_at(p, name.end);
                let next = code_at(p, dot.end);
                if dot.kind != SyntaxKind::DOT || next.kind != SyntaxKind::NAME {
                    break;
                }
                name = next;
            }
            let word = &p.text()[name.start..name.end];
            is_types_name(word) || (name.start == first.start && PREFIXES.contains(&word))
        }
        SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN
        | SyntaxKind::KW_VOID
        | SyntaxKind::KW_NEVER
        | SyntaxKind::KW_NULL
        | SyntaxKind::STRING_CLOSE
        | SyntaxKind::L_BRACE
        | SyntaxKind::L_BRACKET
        | SyntaxKind::L_PAREN => true,
        _ => false,
    }
}
