//! A declaration whose name is missing, `component (string title) { … }`, told from the use of a
//! name that happens to be the declaration's word, `component(title)`.
//!
//! These words are keywords only before a declaration's name (Language specification → Lexical
//! structure → Keywords → Contextual keywords), and a file's setup statement may call or set any
//! name. So a word with no name after it starts a declaration only where no setup statement goes on
//! like that:
//!
//! - **Its `(` starts with a parameter**, a type and a lowercase name, which is how a lambda's
//!   parameters are told from a value in parentheses (Compiler → 10. The front end → The parser →
//!   Where the grammar alone can't choose), or with an attribute. No argument starts like that.
//! - **Its `( )` holds nothing, or only what a call could hold too**, and a body or a clause
//!   follows it: a setup statement ends at its call's `)`.
//! - **Its `=` starts a union's members**: a `|` among them, a `type`, or a case with fields.
//!
//! Each reads a type or what stands in one pair of parentheses, whose end is kept, so asking at
//! every word costs no more than reading them.

use crate::SyntaxKind;
use crate::ast::ClauseKeyword;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::foreign::type_in_code_at;
use crate::parser::parts::end_of_brackets;

/// Whether the parameters of a declaration with no name stand at lookahead token `n`, a `(` or
/// not.
pub(super) fn params_at(p: &mut Parser<'_>, n: usize) -> bool {
    kind(p, n) == SyntaxKind::L_PAREN && (param_at(p, n + 1) || only_names_then_body(p, n))
}

/// Whether the members of a union with no name stand at lookahead token `n`, after its `=`.
pub(super) fn members_at(p: &mut Parser<'_>, n: usize) -> bool {
    let (next, _, next_on_new_line) = p.raw_token(n + 1);
    match kind(p, n) {
        SyntaxKind::PIPE => return true,
        // A name or a `(` on the next line starts another statement.
        SyntaxKind::NAME if !next_on_new_line => match next {
            SyntaxKind::NAME => return p.nth_text(n) == "type",
            // The parentheses of `everyFrame(Duration step) { … }`, a timer, hold a type and a name
            // as a case's do.
            SyntaxKind::L_PAREN => return p.nth_text(n) != "everyFrame" && param_at(p, n + 2),
            _ => {}
        },
        _ => {}
    }
    after_type(p, n).is_some_and(|after| kind(p, after) == SyntaxKind::PIPE)
}

/// Whether lookahead token `n` starts a parameter: a type and a lowercase name, or an attribute
/// before them, as in `tag (@owner UserId id)`.
fn param_at(p: &mut Parser<'_>, n: usize) -> bool {
    if kind(p, n) == SyntaxKind::AT {
        return kind(p, n + 1) == SyntaxKind::NAME;
    }
    name_after_type(p, n).is_some()
}

/// Where the lowercase name stands that follows a type at lookahead token `n`, or `void` as in
/// `void onSave(…)`, a parameter written as a function's signature.
fn name_after_type(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let ty = in_text_itself(p, |p| {
        type_in_code_at(p, n).filter(|ty| !ty.may_start_a_value(p))
    })?;
    let starts_uppercase = p
        .nth_text(ty.end)
        .starts_with(|c: char| c.is_ascii_uppercase());
    (kind(p, ty.end) == SyntaxKind::NAME && !starts_uppercase).then_some(ty.end)
}

/// Whether a type in parentheses stands at lookahead token `n`, with a name after it on its line:
/// `cookie (string | null)[] a`. After `cookie(a)` a line ends.
pub(super) fn parens_of_type_at(p: &mut Parser<'_>, n: usize) -> bool {
    name_after_type(p, n).is_some_and(|name| !p.raw_token(name).2)
}

/// Whether the parentheses that open at lookahead token `n` hold nothing but names, taken apart or
/// not, with the types and the defaults given them, as in `(title)` or `({ title = "x", ...rest })`,
/// and a declaration goes on after them. A value alone, `page(1)`, is an argument.
fn only_names_then_body(p: &mut Parser<'_>, n: usize) -> bool {
    let open = p.raw_token(n).1;
    let Some(end) = end_of_brackets(p, open) else {
        return false;
    };
    let after = code_at(p, end);
    let goes_on = match after.kind {
        SyntaxKind::L_BRACE => true,
        SyntaxKind::NAME => {
            let next = code_at(p, after.end);
            // On a line of its own, `uses` is a statement of its own.
            let alone = after.break_before && next.break_before;
            !alone
                && ClauseKeyword::from_text(&p.text()[after.start..after.end]).is_some()
                && next.kind == SyntaxKind::NAME
        }
        _ => false,
    };
    goes_on && holds_only_names(p, open + "(".len(), end - ")".len())
}

/// Whether nothing stands from byte `at` to the `)` at byte `close` but names, in brackets or not,
/// with the types and the defaults given them.
fn holds_only_names(p: &mut Parser<'_>, mut at: usize, close: usize) -> bool {
    loop {
        let token = code_at(p, at);
        if token.start >= close {
            return true;
        }
        at = match token.kind {
            SyntaxKind::EQ => match end_of_default(p, token.end) {
                Some(end) => end,
                None => return false,
            },
            SyntaxKind::NAME
            | SyntaxKind::COMMA
            | SyntaxKind::COLON
            | SyntaxKind::QUESTION
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::PLACEHOLDER
            | SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE
            | SyntaxKind::L_BRACKET
            | SyntaxKind::R_BRACKET => token.end,
            _ => return false,
        };
    }
}

/// Where the default at byte `at` ends, at the `,` or the bracket after it.
fn end_of_default(p: &mut Parser<'_>, mut at: usize) -> Option<usize> {
    loop {
        let token = code_at(p, at);
        at = match token.kind {
            SyntaxKind::COMMA
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_BRACKET
            | SyntaxKind::R_PAREN
            | SyntaxKind::EOF => return Some(token.start),
            SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET | SyntaxKind::L_PAREN => {
                end_of_brackets(p, token.start)?
            }
            _ => token.end,
        };
    }
}

/// The kind of lookahead token `n` in the text itself, past a line the second parse ends a
/// suspect at.
fn kind(p: &mut Parser<'_>, n: usize) -> SyntaxKind {
    p.raw_token(n).0
}

/// The index after the type at lookahead token `n` in the text itself, or `None` when none starts
/// there.
fn after_type(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    in_text_itself(p, |p| p.scan_type_lookahead(n))
}

/// What `read` reads ahead past a line the second parse ends a suspect at.
fn in_text_itself<T>(p: &mut Parser<'_>, read: impl FnOnce(&mut Parser<'_>) -> T) -> T {
    let suspects = std::mem::take(&mut p.open_suspects);
    let found = read(p);
    p.open_suspects = suspects;
    found
}
