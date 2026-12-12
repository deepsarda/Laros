//! `match` expression, `match` arm, and pattern parsers.

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::parser::expr::{parse_expr, parse_string_expr};
use crate::parser::{BracketKind, CompletedMarker, Parser, decls, stmt};

pub(crate) fn parse_match_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    p.bump(); // `match`
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        let _ = parse_expr(p);
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    if p.expect(SyntaxKind::L_BRACE, "`{`") {
        p.bracket_stack.push(BracketKind::BlockBrace);
        while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
            if p.eat(SyntaxKind::SEMI) {
                continue;
            }
            let before = p.offset();
            parse_match_arm(p);
            p.eat(SyntaxKind::COMMA);
            p.eat(SyntaxKind::SEMI);
            if p.offset() == before && !p.at(SyntaxKind::EOF) {
                p.error_bump(
                    "unexpected token in `match` arm",
                    "Write `Pattern => value`.",
                );
            }
        }
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_BRACE, "`}`");
    }
    m.complete(p, SyntaxKind::MATCH_EXPR)
}

pub(crate) fn parse_match_arm(p: &mut Parser<'_>) {
    let m = p.start();
    parse_pattern(p);
    if !p.expect(SyntaxKind::FAT_ARROW, "`=>`") {
        // Recover to next line or `}` so remaining arms parse intact.
        while !p.at(SyntaxKind::EOF)
            && !p.at(SyntaxKind::R_BRACE)
            && !p.at(SyntaxKind::FAT_ARROW)
            && !p.current_break_before()
        {
            p.bump();
        }
        if !p.eat(SyntaxKind::FAT_ARROW) {
            m.complete(p, SyntaxKind::MATCH_ARM);
            return;
        }
    }

    // Arm value: Block, ArmStatement (`if` with `{`, `for`, `@if`, `@for`, `@match`), or Expression.
    if p.at(SyntaxKind::L_BRACE) {
        stmt::parse_block(p);
    } else if p.at(SyntaxKind::KW_FOR) {
        stmt::parse_for_stmt(p, false);
    } else if p.at(SyntaxKind::AT)
        && matches!(
            p.nth(1),
            SyntaxKind::KW_IF | SyntaxKind::KW_FOR | SyntaxKind::KW_MATCH
        )
        && p.nth_is_contiguous_with_prev(1)
    {
        stmt::parse_stmt(p, true);
    } else if p.at(SyntaxKind::KW_IF) && is_if_arm_block(p) {
        stmt::parse_if_stmt(p, false);
    } else {
        let _ = parse_expr(p);
    }
    m.complete(p, SyntaxKind::MATCH_ARM);
}

fn is_if_arm_block(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::KW_IF) || p.nth(1) != SyntaxKind::L_PAREN {
        return false;
    }
    let mut depth = 0usize;
    for i in 1..64 {
        match p.nth(i) {
            SyntaxKind::L_PAREN => depth += 1,
            SyntaxKind::R_PAREN => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return p.nth(i + 1) == SyntaxKind::L_BRACE;
                }
            }
            SyntaxKind::EOF => return false,
            _ => {}
        }
    }
    false
}

fn parse_pattern(p: &mut Parser<'_>) {
    laros_base::maybe_grow(|| {
        let first = parse_single_pattern(p);
        if p.at(SyntaxKind::PIPE) {
            let wrap = first.precede(p);
            while p.eat(SyntaxKind::PIPE) {
                let _ = parse_single_pattern(p);
            }
            wrap.complete(p, SyntaxKind::OR_PAT);
        }
    });
}

fn parse_single_pattern(p: &mut Parser<'_>) -> CompletedMarker {
    match p.current() {
        SyntaxKind::UNDERSCORE => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::WILDCARD_PAT)
        }
        SyntaxKind::KW_NULL => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::NULL_PAT)
        }
        SyntaxKind::KW_TRUE
        | SyntaxKind::KW_FALSE
        | SyntaxKind::NUMBER
        | SyntaxKind::DURATION_LIT
        | SyntaxKind::SIZE_LIT
        | SyntaxKind::PERCENT_LIT => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::LITERAL_PAT)
        }
        SyntaxKind::MINUS if p.nth(1) == SyntaxKind::NUMBER => {
            let m = p.start();
            p.bump();
            p.bump();
            m.complete(p, SyntaxKind::LITERAL_PAT)
        }
        SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING => {
            let m = p.start();
            parse_string_expr(p);
            m.complete(p, SyntaxKind::LITERAL_PAT)
        }
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
            let m = p.start();
            decls::parse_type(p);
            decls::parse_name_def(p);
            m.complete(p, SyntaxKind::TYPED_PAT)
        }
        SyntaxKind::NAME => {
            // Typed binding (`User u`, `Stripe.Checkout.Session s`) vs Case (`Circle(r)`, `Pending`) vs Bind (`x`).
            if p.is_type_then_value_ident() {
                let m = p.start();
                decls::parse_type(p);
                decls::parse_name_def(p);
                return m.complete(p, SyntaxKind::TYPED_PAT);
            }

            let starts_upper = p
                .current_text()
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_uppercase);
            if starts_upper || p.nth(1) == SyntaxKind::DOT {
                let m = p.start();
                p.bump();
                while p.eat(SyntaxKind::DOT) {
                    decls::parse_name_ref(p);
                }
                if p.at(SyntaxKind::L_PAREN)
                    && !p.current_break_before()
                    && !p.check_and_skip_excess_nesting(SyntaxKind::L_PAREN, SyntaxKind::R_PAREN)
                {
                    p.bump();
                    p.nesting_depth += 1;
                    p.bracket_stack.push(BracketKind::Paren);
                    while !p.at(SyntaxKind::R_PAREN)
                        && !p.at(SyntaxKind::FAT_ARROW)
                        && !p.at(SyntaxKind::R_BRACE)
                        && !p.at(SyntaxKind::EOF)
                    {
                        parse_pattern(p);
                        if !p.eat(SyntaxKind::COMMA) {
                            break;
                        }
                    }
                    p.bracket_stack.pop();
                    p.nesting_depth -= 1;
                    p.expect(SyntaxKind::R_PAREN, "`)`");
                }
                m.complete(p, SyntaxKind::CASE_PAT)
            } else {
                let m = p.start();
                p.bump();
                m.complete(p, SyntaxKind::BIND_PAT)
            }
        }
        _ => {
            let m = p.start();
            let found = p.current_text();
            p.error_here(
                Code::S020,
                [
                    Arg::Text(format!("expected pattern, found `{found}`").into()),
                    Arg::Text("Write a pattern such as `Done(x)`, `null`, or `_`.".into()),
                ],
            );
            m.complete(p, SyntaxKind::ERROR)
        }
    }
}
