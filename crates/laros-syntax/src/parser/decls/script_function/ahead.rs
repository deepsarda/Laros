//! Where the parts of a function stand that's written as in JavaScript or TypeScript, read ahead of
//! the cursor. Its body isn't read, and where brackets close is kept, so asking again costs little.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::{MOST_TYPE_TOKENS, is_declaring_word};
use crate::parser::parts::{end_of_brackets, end_of_type};

/// A function as JavaScript or TypeScript writes one, by where its parts stand.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScriptFunction {
    pub(in crate::parser::decls) name: TextRange,
    /// Where its `<` or its `(` stands, or its one parameter in `n => …`.
    pub(super) params: usize,
    /// The first token after its header.
    pub(in crate::parser::decls) body: Ahead,
}

/// The function called `name`, whose parameters and block stand after its name.
pub(in crate::parser::decls) fn declared_at(
    p: &mut Parser<'_>,
    name: TextRange,
) -> Option<ScriptFunction> {
    let params = code_at(p, name.end().into());
    let body = after_params(p, params)?;
    (body.kind == SyntaxKind::L_BRACE).then_some(ScriptFunction {
        name,
        params: params.start,
        body,
    })
}

/// The function kept in the constant whose `const`, `let` or `var` is lookahead token `n`, when its
/// value starts as a lambda or a function does: `const add = (a, b) => a + b`.
pub(crate) fn constant_function_at(p: &mut Parser<'_>, n: usize) -> Option<ScriptFunction> {
    if !is_declaring_word(p, n) || p.nth(n + 1) != SyntaxKind::NAME {
        return None;
    }
    let name = p.nth_range(n + 1);
    let mut token = code_at(p, name.end().into());
    if token.kind == SyntaxKind::COLON {
        token = end_of_type(p, token.end).next;
    }
    if token.kind != SyntaxKind::EQ {
        return None;
    }
    let mut params = code_at(p, token.end);
    if params.kind == SyntaxKind::KW_ASYNC {
        params = code_at(p, params.end);
    }
    let is_function = params.kind == SyntaxKind::KW_FUNCTION;
    if is_function {
        params = code_at(p, params.end);
        if params.kind == SyntaxKind::NAME {
            params = code_at(p, params.end); // `function named(a) { … }`
        }
    }
    let after = if matches!(params.kind, SyntaxKind::NAME | SyntaxKind::UNDERSCORE) {
        code_at(p, params.end)
    } else {
        after_params(p, params)?
    };
    let body = match after.kind {
        SyntaxKind::FAT_ARROW => code_at(p, after.end),
        SyntaxKind::L_BRACE if is_function => after,
        _ => return None,
    };
    Some(ScriptFunction {
        name,
        params: params.start,
        body,
    })
}

/// The token after the parameters that open at `first`, with their `< >` before them and the type that
/// TypeScript writes behind them. `None` where they're missing or never closed.
fn after_params(p: &mut Parser<'_>, first: Ahead) -> Option<Ahead> {
    let open = if first.kind == SyntaxKind::LT {
        after_type_params(p, first)?
    } else {
        first
    };
    if open.kind != SyntaxKind::L_PAREN {
        return None;
    }
    let end = end_of_brackets(p, open.start)?;
    let after = code_at(p, end);
    Some(if after.kind == SyntaxKind::COLON {
        end_of_type(p, after.end).next
    } else {
        after
    })
}

/// The token after the type parameters that open with `open`, whatever stands behind the name of each.
/// `None` where they're never closed, or there are too many to read ahead.
pub(in crate::parser::decls) fn after_type_params(
    p: &mut Parser<'_>,
    open: Ahead,
) -> Option<Ahead> {
    let mut token = open;
    for _ in 0..MOST_TYPE_TOKENS {
        token = end_of_type(p, token.end).next;
        match token.kind {
            SyntaxKind::GT => return Some(code_at(p, token.end)),
            SyntaxKind::COMMA | SyntaxKind::COLON | SyntaxKind::PLUS | SyntaxKind::EQ => {}
            SyntaxKind::NAME if &p.text()[token.start..token.end] == "extends" => {}
            _ => return None,
        }
    }
    None
}

/// The `(` of the function called `name`, on its line. Type parameters may stand before it, the first
/// one uppercase, as no tag of HTML is.
pub(crate) fn params_after(p: &mut Parser<'_>, name: TextRange) -> Option<Ahead> {
    let mut open = code_at(p, name.end().into());
    if open.kind == SyntaxKind::LT && !open.break_before {
        let first = code_at(p, open.end).start;
        if !p.text()[first..].starts_with(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
        open = after_type_params(p, open)?;
    }
    (open.kind == SyntaxKind::L_PAREN && !open.break_before).then_some(open)
}
