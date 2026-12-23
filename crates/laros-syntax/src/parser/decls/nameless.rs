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
//! Each reads a type or a flat list of words, so asking at every word costs no more than reading
//! them.

use crate::SyntaxKind;
use crate::ast::ClauseKeyword;
use crate::parser::Parser;

/// Whether the parameters of a declaration with no name stand at lookahead token `n`, a `(` or
/// not.
pub(super) fn params_at(p: &mut Parser<'_>, n: usize) -> bool {
    kind(p, n) == SyntaxKind::L_PAREN && (param_at(p, n + 1) || only_words_then_body(p, n + 1))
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
    let mut name = if kind(p, n) == SyntaxKind::KW_VOID {
        n + 1 // `void onSave(…)`, a parameter written as a function's signature
    } else if let Some(after) = after_type(p, n) {
        after
    } else {
        return false;
    };
    // `string[] titles`, whose type is written as TypeScript writes it.
    while kind(p, name) == SyntaxKind::L_BRACKET && kind(p, name + 1) == SyntaxKind::R_BRACKET {
        name += 2;
    }
    kind(p, name) == SyntaxKind::NAME
        && !p
            .nth_text(name)
            .starts_with(|c: char| c.is_ascii_uppercase())
}

/// Whether from lookahead token `n` to a `)` nothing stands but names, in braces or not, with the
/// types and simple values given them, as in `(title)` or `({ title, size = 1 })`, and a
/// declaration goes on after it. A value alone, `page(1)`, is an argument.
fn only_words_then_body(p: &mut Parser<'_>, mut n: usize) -> bool {
    let mut after_eq = false;
    loop {
        let kind = kind(p, n);
        let goes_on = match kind {
            SyntaxKind::NAME
            | SyntaxKind::COMMA
            | SyntaxKind::COLON
            | SyntaxKind::EQ
            | SyntaxKind::QUESTION
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE => true,
            SyntaxKind::NUMBER
            | SyntaxKind::KW_TRUE
            | SyntaxKind::KW_FALSE
            | SyntaxKind::KW_NULL => after_eq,
            _ => false,
        };
        if !goes_on {
            break;
        }
        after_eq = kind == SyntaxKind::EQ;
        n += 1;
    }
    if kind(p, n) != SyntaxKind::R_PAREN {
        return false;
    }
    match kind(p, n + 1) {
        SyntaxKind::L_BRACE => true,
        SyntaxKind::NAME => {
            // On a line of its own, `uses` is a statement of its own.
            let alone = p.raw_token(n + 1).2 && p.raw_token(n + 2).2;
            !alone
                && ClauseKeyword::from_text(p.nth_text(n + 1)).is_some()
                && kind(p, n + 2) == SyntaxKind::NAME
        }
        _ => false,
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
    let suspects = std::mem::take(&mut p.open_suspects);
    let after = p.scan_type_lookahead(n);
    p.open_suspects = suspects;
    after
}
