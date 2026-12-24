//! Statements that a contextual keyword starts, `ref`, `mount` and their like: which one stands at
//! the cursor, where the same word can be a name.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::{After, Form, Pair, Place, pair_at, type_in_code_at};
use crate::parser::stmt::{
    body_blocks, decl, ends_line, parse_block_after_response, parse_keyword_value_stmt,
    ref_and_mount,
};

/// A statement that starts with a contextual keyword: which one stands at the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum ContextualStmt {
    Head,
    Style,
    /// `derived`, `source`, `url mut` or `local mut`: a value declaration's modifier.
    Value,
    Ref,
    Mount,
    Effect,
    AfterResponse,
    Assert,
    Provide,
    Mock,
}

/// The statement a contextual keyword at the cursor starts, if it starts one there.
pub(in crate::parser) fn contextual_stmt_at(p: &mut Parser<'_>) -> Option<ContextualStmt> {
    contextual_stmt_from(p, 0)
}

/// [`contextual_stmt_at`] lookahead token `n`.
pub(in crate::parser) fn contextual_stmt_from(
    p: &mut Parser<'_>,
    n: usize,
) -> Option<ContextualStmt> {
    if p.nth(n) != SyntaxKind::NAME {
        return None;
    }
    let after = n + 1;
    let same_line = !p.nth_break_before(after);
    let stmt = match p.nth_text(n) {
        "head" if p.nth(after) == SyntaxKind::L_BRACE => ContextualStmt::Head,
        "style" if p.nth(after) == SyntaxKind::L_BRACE => ContextualStmt::Style,
        "derived" | "source" if same_line && at_declared_type(p, after) => ContextualStmt::Value,
        "url" | "local" if same_line && p.nth(after) == SyntaxKind::KW_MUT => ContextualStmt::Value,
        "ref"
            if same_line && (at_declared_type(p, after) || foreign_ref_at(p, after).is_some()) =>
        {
            ContextualStmt::Ref
        }
        "mount"
            if same_line
                && (at_declared_type(p, after) || foreign_mount_at(p, after).is_some()) =>
        {
            ContextualStmt::Mount
        }
        "effect" if p.nth(after) == SyntaxKind::L_BRACE => ContextualStmt::Effect,
        "after"
            if p.nth_is_contextual_kw(after, "response")
                && p.nth(after + 1) == SyntaxKind::L_BRACE =>
        {
            ContextualStmt::AfterResponse
        }
        // Keywords only at the start of a test's statements (Language specification →
        // Statements → Statements in a test).
        "assert" if p.test_stmts() => ContextualStmt::Assert,
        "provide" if p.test_stmts() => ContextualStmt::Provide,
        "mock" if p.test_stmts() => ContextualStmt::Mock,
        _ => return None,
    };
    Some(stmt)
}

/// Whether the type of a declaration stands at lookahead token `n`, after `derived`, `mount` or
/// the like. Each of those words is a name elsewhere, so `mount(Pro)` calls a function: only a name
/// right after the `)`, on its line, makes a type of what's in parentheses.
pub(super) fn at_declared_type(p: &mut Parser<'_>, n: usize) -> bool {
    let Some(ty) = type_in_code_at(p, n) else {
        return false;
    };
    if p.nth(n) == SyntaxKind::L_PAREN {
        return p.nth(ty.end) == SyntaxKind::NAME
            && !p.nth_break_before(ty.end)
            && (p.nth(ty.end + 1) == SyntaxKind::EQ || ends_line(p, ty.end + 1));
    }
    match ty.form {
        Form::Laros => true,
        Form::Inside => !ty.starts_lowercase(p),
        Form::TypeScript | Form::Untold | Form::Marked | Form::Void => false,
    }
}

/// Whether a declaration starts at lookahead token `n` with a word before its type, as in
/// `mount () => void leave = f`.
pub(in crate::parser) fn at_word_before_type(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && p.nth_text(n).starts_with(|c: char| c.is_ascii_lowercase())
        && !p.nth_break_before(n + 1)
        && at_declared_type(p, n + 1)
}

/// What the `ref` before lookahead token `n` declares, when it's written as in another language.
fn foreign_ref_at(p: &mut Parser<'_>, n: usize) -> Option<Pair> {
    let pair = pair_at(p, n, Place::AfterWord)?;
    let end = pair.end()?;
    ends_line(p, end).then_some(pair)
}

/// [`foreign_ref_at`] for a `mount`, which has a value.
fn foreign_mount_at(p: &mut Parser<'_>, n: usize) -> Option<Pair> {
    let pair = pair_at(p, n, Place::AfterWord)?;
    let end = pair.end()?;
    (pair.after == After::Value || p.nth(end) == SyntaxKind::EQ).then_some(pair)
}

/// Statements that start with a contextual keyword.
pub(super) fn parse_contextual_stmt(p: &mut Parser<'_>) -> bool {
    let Some(stmt) = contextual_stmt_at(p) else {
        return false;
    };
    match stmt {
        ContextualStmt::Head => body_blocks::parse_head_block(p),
        ContextualStmt::Style => body_blocks::parse_style_block(p),
        ContextualStmt::Value => decl::parse_value_decl(p),
        ContextualStmt::Ref => ref_and_mount::parse_ref_decl(p),
        ContextualStmt::Mount => ref_and_mount::parse_mount_decl(p),
        ContextualStmt::Effect => decl::parse_effect_decl(p),
        ContextualStmt::AfterResponse => {
            let m = p.start();
            p.bump(); // `after`
            p.bump(); // `response`
            parse_block_after_response(p);
            m.complete(p, SyntaxKind::AFTER_RESPONSE_STMT);
        }
        ContextualStmt::Assert => parse_keyword_value_stmt(p, SyntaxKind::ASSERT_STMT),
        ContextualStmt::Provide => parse_keyword_value_stmt(p, SyntaxKind::PROVIDE_STMT),
        ContextualStmt::Mock => decl::parse_mock_stmt(p),
    }
    true
}
