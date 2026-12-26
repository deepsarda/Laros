//! Attributes: `@name` or `@name(arguments)`, before a declaration or a member of one.

use laros_base::TextRange;
use laros_diagnostics::NoteId;

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::parse_name_ref;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::stmt::close_of_parens;
use crate::parser::{Parser, expected_found, expr, note, quoted};

/// Parses the attributes at the cursor, and returns the text they span; `None` when there are
/// none.
pub(super) fn parse_attributes(p: &mut Parser<'_>) -> Option<TextRange> {
    let from = p.checkpoint();
    while p.at(SyntaxKind::AT) {
        if at_markup_keyword(p) {
            refuse_markup_keyword(p);
        } else {
            parse_attribute(p);
        }
    }
    p.span_since(from)
}

/// Parses one attribute, at its `@`.
pub(crate) fn parse_attribute(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `@`
    if p.at(SyntaxKind::NAME) {
        parse_name_ref(p);
    } else if !skip_string_left_open(p) {
        p.error_expected_here(note(NoteId::AnAttributeName));
    }
    if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
        let args = p.start();
        expr::parse_arg_list_inner(p);
        args.complete(p, SyntaxKind::ATTR_ARG_LIST);
    }
    m.complete(p, SyntaxKind::ATTRIBUTE);
}

/// The first token of code after the attributes at the cursor. `None` when one of them breaks off,
/// or is longer than any that's written.
pub(super) fn token_after_attributes(p: &mut Parser<'_>) -> Option<Ahead> {
    /// The most tokens an attribute's arguments are read for.
    const LONGEST: usize = 256;
    let start = p.current_token_start();
    let mut token = code_at(p, start);
    while token.kind == SyntaxKind::AT {
        let name = code_at(p, token.end);
        if name.kind != SyntaxKind::NAME {
            return None;
        }
        token = code_at(p, name.end);
        if token.kind != SyntaxKind::L_PAREN || token.break_before {
            continue;
        }
        let mut depth = 1usize;
        for _ in 0..LONGEST {
            token = code_at(p, token.end);
            match token.kind {
                SyntaxKind::L_PAREN => depth += 1,
                SyntaxKind::R_PAREN => depth -= 1,
                SyntaxKind::EOF => return None,
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
        if depth > 0 {
            return None;
        }
        token = code_at(p, token.end);
    }
    Some(token)
}

/// The lookahead token behind the attributes at lookahead token `n`, or `n` itself where none stands.
/// `None` when the arguments of one break off.
pub(super) fn after_attributes(p: &mut Parser<'_>, mut n: usize) -> Option<usize> {
    while p.nth(n) == SyntaxKind::AT && p.nth(n + 1) == SyntaxKind::NAME {
        n += 2;
        if p.nth(n) == SyntaxKind::L_PAREN && !p.nth_break_before(n) {
            n = close_of_parens(p, n)? + 1;
        }
    }
    Some(n)
}

/// Whether the `@` at the cursor starts one of the keywords that switch markup to code.
fn at_markup_keyword(p: &mut Parser<'_>) -> bool {
    p.nth_is_contiguous_with_prev(1)
        && matches!(p.nth_text(1), "if" | "else" | "for" | "match" | "catch")
}

/// `@catch (e)` where an attribute goes, up to its block: one error, and one error node.
fn refuse_markup_keyword(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    let err = p.start();
    p.bump(); // `@`
    p.bump(); // the keyword
    if let Some(range) = p.span_since(from) {
        let found = quoted(p.quote(range));
        p.error_at(
            expected_found(note(NoteId::AnAttributeName), found, false),
            range,
        );
    }
    if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
        p.skip_construct();
    }
    err.complete(p, SyntaxKind::ERROR);
}
