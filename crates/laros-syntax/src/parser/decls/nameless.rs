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
//! - **Its `( )` holds nothing, and a `{` follows it**: a setup statement ends at its call's `)`.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::type_in_code_at;

/// Whether the parameters of a declaration with no name stand at lookahead token `n`, a `(` or
/// not.
pub(super) fn params_at(p: &mut Parser<'_>, n: usize) -> bool {
    let is_empty = kind(p, n + 1) == SyntaxKind::R_PAREN;
    kind(p, n) == SyntaxKind::L_PAREN
        && (param_at(p, n + 1) || (is_empty && kind(p, n + 2) == SyntaxKind::L_BRACE))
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

/// The kind of lookahead token `n` in the text itself, past a line the second parse ends a
/// suspect at.
fn kind(p: &mut Parser<'_>, n: usize) -> SyntaxKind {
    p.raw_token(n).0
}

/// What `read` reads ahead past a line the second parse ends a suspect at.
fn in_text_itself<T>(p: &mut Parser<'_>, read: impl FnOnce(&mut Parser<'_>) -> T) -> T {
    let suspects = std::mem::take(&mut p.open_suspects);
    let found = read(p);
    p.open_suspects = suspects;
    found
}
