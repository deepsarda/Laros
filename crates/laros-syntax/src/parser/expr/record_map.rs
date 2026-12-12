//! List literals, brace/map literals, and record literals.

use crate::SyntaxKind;
use crate::parser::expr::parse_expr;
use crate::parser::{BracketKind, CompletedMarker, Parser, decls};

pub(super) fn parse_list_expr(p: &mut Parser<'_>) -> CompletedMarker {
    if p.check_and_skip_excess_nesting(SyntaxKind::L_BRACKET, SyntaxKind::R_BRACKET) {
        return p.start().complete(p, SyntaxKind::ERROR);
    }
    let m = p.start();
    p.bump(); // `[`
    p.nesting_depth += 1;
    p.bracket_stack.push(BracketKind::Bracket);
    while !p.at(SyntaxKind::R_BRACKET) && !p.at(SyntaxKind::EOF) {
        if parse_expr(p).is_none() {
            if p.at_enclosing_close_bracket() {
                break;
            }
            p.error_bump(
                "expected list element",
                "Write an expression or close the list with `]`.",
            );
        }
        if !p.eat(SyntaxKind::COMMA) {
            break;
        }
    }
    p.bracket_stack.pop();
    p.nesting_depth -= 1;
    p.expect(SyntaxKind::R_BRACKET, "`]`");
    m.complete(p, SyntaxKind::LIST_EXPR)
}

/// Parses `{}` (`EMPTY_BRACES_EXPR`), `{ k: v }` (`MAP_EXPR` or `BRACES_EXPR`),
/// or a block expression (`BLOCK_EXPR`).
pub(super) fn parse_brace_expr(p: &mut Parser<'_>) -> CompletedMarker {
    if p.check_and_skip_excess_nesting(SyntaxKind::L_BRACE, SyntaxKind::R_BRACE) {
        return p.start().complete(p, SyntaxKind::ERROR);
    }
    if p.nth(1) == SyntaxKind::R_BRACE {
        let m = p.start();
        p.bump(); // `{`
        p.bump(); // `}`
        return m.complete(p, SyntaxKind::EMPTY_BRACES_EXPR);
    }

    // Named-field braces `{ id: 1, name: "a" }` (for npm package objects / form starts)
    // vs Map literal `{ "a": 1, key: val }`.
    let is_named_braces = p.nth(1) == SyntaxKind::NAME && p.nth(2) == SyntaxKind::COLON;
    let m = p.start();
    p.bump(); // `{`
    p.nesting_depth += 1;
    p.bracket_stack.push(BracketKind::MapBrace);

    if is_named_braces {
        while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
            let fm = p.start();
            decls::parse_name_ref(p);
            if p.expect(SyntaxKind::COLON, "`:`") {
                let _ = parse_expr(p);
            }
            fm.complete(p, SyntaxKind::RECORD_FIELD);
            if !p.eat(SyntaxKind::COMMA) {
                break;
            }
        }
        p.bracket_stack.pop();
        p.nesting_depth -= 1;
        p.expect(SyntaxKind::R_BRACE, "`}`");
        m.complete(p, SyntaxKind::BRACES_EXPR)
    } else {
        while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
            let em = p.start();
            let _ = parse_expr(p);
            if p.expect(SyntaxKind::COLON, "`:`") {
                let _ = parse_expr(p);
            }
            em.complete(p, SyntaxKind::MAP_ENTRY);
            if !p.eat(SyntaxKind::COMMA) {
                break;
            }
        }
        p.bracket_stack.pop();
        p.nesting_depth -= 1;
        p.expect(SyntaxKind::R_BRACE, "`}`");
        m.complete(p, SyntaxKind::MAP_EXPR)
    }
}

pub(super) fn is_map_or_braces_after_lbrace(p: &mut Parser<'_>) -> bool {
    // Check `{ key : ... }` where `key` is a string, number, or identifier followed by `:`.
    if p.nth(1) == SyntaxKind::NAME && p.nth(2) == SyntaxKind::COLON {
        return true;
    }
    if matches!(
        p.nth(1),
        SyntaxKind::NUMBER | SyntaxKind::BAD_STRING | SyntaxKind::KW_TRUE | SyntaxKind::KW_FALSE
    ) && p.nth(2) == SyntaxKind::COLON
    {
        return true;
    }
    if p.nth(1) == SyntaxKind::STRING_OPEN {
        // Scan past the string literal on this line, skipping `\"` / `\\` escapes.
        let tok_end = usize::from(p.nth_range(1).end());
        let bytes = p.text().as_bytes();
        let mut idx = tok_end;
        let mut escaped = false;
        while idx < bytes.len() {
            let b = bytes[idx];
            if escaped {
                escaped = false;
                idx += 1;
                continue;
            }
            if b == b'\\' {
                escaped = true;
                idx += 1;
                continue;
            }
            if b == b'\n' || b == b'\r' {
                return false;
            }
            if b == b'"' {
                let after = p.text()[idx + 1..].trim_start_matches([' ', '\t']);
                return after.starts_with(':');
            }
            idx += 1;
        }
    }
    false
}

pub(super) fn parse_record_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    decls::parse_type(p);
    if p.expect(SyntaxKind::L_BRACE, "`{`") {
        p.bracket_stack.push(BracketKind::MapBrace);
        while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
            if p.eat(SyntaxKind::SEMI) || p.eat(SyntaxKind::COMMA) {
                continue;
            }
            let before = p.offset();
            let fm = p.start();
            decls::parse_name_ref(p);
            if p.expect(SyntaxKind::COLON, "`:`") {
                let _ = parse_expr(p);
            }
            fm.complete(p, SyntaxKind::RECORD_FIELD);
            p.eat(SyntaxKind::COMMA);
            p.eat(SyntaxKind::SEMI);
            p.ensure_progress(
                before,
                "unexpected token in record literal",
                "Write a field like `name: value`.",
            );
        }
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_BRACE, "`}`");
    }
    m.complete(p, SyntaxKind::RECORD_EXPR)
}
