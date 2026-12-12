//! Precedence climbing for binary, prefix, and postfix expressions
//! (`docs/design.md:9485-9510, 28421-28439`).

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::parser::expr::{atoms, parse_arg_list, parse_expr};
use crate::parser::{BracketKind, CompletedMarker, Parser, decls};

/// Precedence climbing over binary operators, `is`, and refused JS infix operators
/// (`docs/design.md:9485-9496`).
///
/// Binding powers (tightest -> loosest, all left-associative):
/// - 13: `*`, `/`, `%`, refused `**`
/// - 11: `+`, `-`, refused `<<`, `>>`, `>>>`
/// -  9: `<`, `<=`, `>`, `>=`, `is`
/// -  7: `==`, `!=`, refused `===`, `!==`
/// -  5: `&&`, refused `&`, `^`, `|`
/// -  3: `||`
/// -  1: `??`
pub(super) fn parse_expr_bp(
    p: &mut Parser<'_>,
    min_bp: u8,
) -> Option<(CompletedMarker, Option<SyntaxKind>)> {
    let mut lhs = parse_prefix_and_postfix(p)?;
    let mut lhs_op: Option<SyntaxKind> = None;

    loop {
        if p.statement_ends_at_line_break(false) {
            break;
        }

        // Check for refused JS shift (`<<`, `>>`, `>>>`) or bitwise `|` at their natural
        // binding power so `min_bp` is respected and chains remain iterative!
        if let Some(refused_bp) = peek_refused_infix_js_bp(p) {
            if refused_bp <= min_bp {
                break;
            }
            let wrap = lhs.precede(p);
            consume_refused_infix_js_op(p);
            let _ = parse_expr_bp(p, refused_bp);
            lhs = wrap.complete(p, SyntaxKind::BIN_EXPR);
            lhs_op = None;
            continue;
        }

        let Some((op_kind, bp, is_two_token_ge)) = peek_infix_op(p) else {
            break;
        };
        if bp <= min_bp {
            break;
        }

        // `is Type` sits at level 5 (bp 9) and takes a Type on its right.
        if op_kind == SyntaxKind::KW_IS {
            let wrap = lhs.precede(p);
            p.bump(); // `is`
            decls::parse_type(p);
            lhs = wrap.complete(p, SyntaxKind::IS_EXPR);
            lhs_op = Some(SyntaxKind::KW_IS);
            continue;
        }

        let op_range = p.current_range();
        let wrap = lhs.precede(p);
        p.bump();
        if is_two_token_ge {
            p.bump(); // `=` immediately following `>`
        }

        // Check `??` mixed with `&&` or `||` on LHS (`docs/design.md:28437`).
        if op_kind == SyntaxKind::QUESTION_QUESTION
            && matches!(lhs_op, Some(SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE))
        {
            let other = if lhs_op == Some(SyntaxKind::AMP_AMP) {
                "&&"
            } else {
                "||"
            };
            p.error_at(Code::S018, op_range, [Arg::Text(other.into())]);
        }

        let rhs_pair = parse_expr_bp(p, bp);
        let rhs_op = rhs_pair.as_ref().and_then(|&(_, op)| op);
        if rhs_pair.is_none() {
            p.error_at(
                Code::S020,
                op_range,
                [
                    Arg::Text(
                        format!(
                            "a value is missing after `{}`",
                            op_display(op_kind, is_two_token_ge)
                        )
                        .into(),
                    ),
                    Arg::Text("Add the right-hand operand.".into()),
                ],
            );
        }

        // Check `??` mixed with `&&` or `||` on RHS (`a ?? b || c` or `a || b ?? c`).
        if op_kind == SyntaxKind::QUESTION_QUESTION
            && matches!(rhs_op, Some(SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE))
        {
            let other = if rhs_op == Some(SyntaxKind::AMP_AMP) {
                "&&"
            } else {
                "||"
            };
            p.error_at(Code::S018, op_range, [Arg::Text(other.into())]);
        }
        if matches!(op_kind, SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE)
            && rhs_op == Some(SyntaxKind::QUESTION_QUESTION)
        {
            let other = if op_kind == SyntaxKind::AMP_AMP {
                "&&"
            } else {
                "||"
            };
            p.error_at(Code::S018, op_range, [Arg::Text(other.into())]);
        }

        lhs = wrap.complete(p, SyntaxKind::BIN_EXPR);
        lhs_op = Some(op_kind);
    }

    Some((lhs, lhs_op))
}

fn peek_infix_op(p: &mut Parser<'_>) -> Option<(SyntaxKind, u8, bool)> {
    match p.current() {
        SyntaxKind::STAR
        | SyntaxKind::SLASH
        | SyntaxKind::PERCENT
        | SyntaxKind::REFUSED_STAR_STAR => Some((p.current(), 13, false)),
        SyntaxKind::PLUS | SyntaxKind::MINUS => Some((p.current(), 11, false)),
        SyntaxKind::LT | SyntaxKind::LT_EQ | SyntaxKind::KW_IS => Some((p.current(), 9, false)),
        SyntaxKind::GT => {
            // `>=` is two contiguous tokens (`>` + `=`).
            let is_ge = p.nth(1) == SyntaxKind::EQ && p.nth_is_contiguous_with_prev(1);
            Some((SyntaxKind::GT, 9, is_ge))
        }
        SyntaxKind::EQ_EQ
        | SyntaxKind::BANG_EQ
        | SyntaxKind::REFUSED_EQ_EQ_EQ
        | SyntaxKind::REFUSED_BANG_EQ_EQ => Some((p.current(), 7, false)),
        SyntaxKind::AMP_AMP | SyntaxKind::REFUSED_BIT_AND => Some((p.current(), 5, false)),
        SyntaxKind::PIPE_PIPE | SyntaxKind::REFUSED_BIT_XOR => Some((p.current(), 3, false)),
        SyntaxKind::QUESTION_QUESTION => Some((SyntaxKind::QUESTION_QUESTION, 1, false)),
        _ => None,
    }
}

fn op_display(kind: SyntaxKind, is_two_token_ge: bool) -> &'static str {
    if is_two_token_ge {
        return ">=";
    }
    match kind {
        SyntaxKind::PLUS => "+",
        SyntaxKind::MINUS => "-",
        SyntaxKind::STAR | SyntaxKind::REFUSED_STAR_STAR => "*",
        SyntaxKind::SLASH => "/",
        SyntaxKind::PERCENT => "%",
        SyntaxKind::LT => "<",
        SyntaxKind::LT_EQ => "<=",
        SyntaxKind::GT => ">",
        SyntaxKind::EQ_EQ | SyntaxKind::REFUSED_EQ_EQ_EQ => "==",
        SyntaxKind::BANG_EQ | SyntaxKind::REFUSED_BANG_EQ_EQ => "!=",
        SyntaxKind::AMP_AMP | SyntaxKind::REFUSED_BIT_AND => "&&",
        SyntaxKind::PIPE_PIPE | SyntaxKind::REFUSED_BIT_XOR => "||",
        SyntaxKind::QUESTION_QUESTION => "??",
        _ => "operator",
    }
}

fn peek_refused_infix_js_bp(p: &mut Parser<'_>) -> Option<u8> {
    match p.current() {
        SyntaxKind::LT if p.nth(1) == SyntaxKind::LT && p.nth_is_contiguous_with_prev(1) => {
            Some(11)
        }
        SyntaxKind::GT if p.nth(1) == SyntaxKind::GT && p.nth_is_contiguous_with_prev(1) => {
            Some(11)
        }
        SyntaxKind::PIPE => Some(5),
        _ => None,
    }
}

fn consume_refused_infix_js_op(p: &mut Parser<'_>) {
    let start = p.current_token_start();
    match p.current() {
        SyntaxKind::LT => {
            p.bump();
            p.bump();
            let end = p.offset();
            p.error_at(
                Code::S014,
                crate::lexer::range_usize(start, end),
                [
                    Arg::Text(
                        "`<<` is JavaScript's shift operator, which Laros doesn't have".into(),
                    ),
                    Arg::Text("Use functions in `math`.".into()),
                ],
            );
        }
        SyntaxKind::GT => {
            p.bump();
            p.bump();
            let is_unsigned = p.at(SyntaxKind::GT) && p.current_is_contiguous();
            if is_unsigned {
                p.bump();
            }
            let end = p.offset();
            let sym = if is_unsigned { ">>>" } else { ">>" };
            p.error_at(
                Code::S014,
                crate::lexer::range_usize(start, end),
                [
                    Arg::Text(
                        format!("`{sym}` is JavaScript's shift operator, which Laros doesn't have")
                            .into(),
                    ),
                    Arg::Text("Use functions in `math`.".into()),
                ],
            );
        }
        SyntaxKind::PIPE => {
            p.bump();
            let end = p.offset();
            p.error_at(
                Code::S014,
                crate::lexer::range_usize(start, end),
                [
                    Arg::Text(
                        "`|` is JavaScript's bitwise OR operator, which Laros doesn't have".into(),
                    ),
                    Arg::Text("Use functions in `math`, or `||` for boolean or.".into()),
                ],
            );
        }
        _ => {}
    }
}

/// Parses unary prefix operators (`!`, `-`, `await`, refused `~`) iteratively
/// (`docs/design.md:28563`), then primary + postfix chain iteratively.
fn parse_prefix_and_postfix(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let mut prefix_markers = Vec::new();
    while matches!(
        p.current(),
        SyntaxKind::BANG
            | SyntaxKind::MINUS
            | SyntaxKind::KW_AWAIT
            | SyntaxKind::REFUSED_BIT_NOT
            | SyntaxKind::REFUSED_PLUS_PLUS
            | SyntaxKind::REFUSED_MINUS_MINUS
    ) {
        let m = p.start();
        p.bump();
        prefix_markers.push(m);
    }

    let mut expr = parse_postfix(p);
    if expr.is_none() && !prefix_markers.is_empty() {
        p.error_here(
            Code::S020,
            [
                Arg::Text("expected an expression after unary operator".into()),
                Arg::Text("Add an operand.".into()),
            ],
        );
    }

    for m in prefix_markers.into_iter().rev() {
        expr = Some(m.complete(p, SyntaxKind::PREFIX_EXPR));
    }
    expr
}

/// Parses primary expression followed by an iterative chain of postfix operations
/// (`.field`, `?.field`, `<TypeArgs>(args)`, `(args)`, `[index]`, `?`, refused `++`/`--`).
fn parse_postfix(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let mut lhs = atoms::parse_primary(p)?;

    loop {
        match p.current() {
            SyntaxKind::DOT | SyntaxKind::QUESTION_DOT => {
                let wrap = lhs.precede(p);
                p.bump();
                if p.at(SyntaxKind::NAME) || p.current().is_reserved_keyword() {
                    p.bump();
                    // Member name after `.` can always end a statement (`docs/design.md:7305`).
                    p.last_token_can_end_stmt = true;
                } else {
                    p.error_here(
                        Code::S020,
                        [
                            Arg::Text("expected field or method name after `.`".into()),
                            Arg::Text("Write a member name after `.`.".into()),
                        ],
                    );
                }
                lhs = wrap.complete(p, SyntaxKind::FIELD_EXPR);
            }
            SyntaxKind::LT if !p.current_break_before() && p.is_expr_type_args_call() => {
                let wrap = lhs.precede(p);
                decls::parse_type_arg_list(p);
                parse_arg_list(p);
                lhs = wrap.complete(p, SyntaxKind::CALL_EXPR);
            }
            SyntaxKind::L_PAREN if !p.current_break_before() => {
                let wrap = lhs.precede(p);
                parse_arg_list(p);
                lhs = wrap.complete(p, SyntaxKind::CALL_EXPR);
            }
            SyntaxKind::L_BRACKET if !p.current_break_before() => {
                if p.check_and_skip_excess_nesting(SyntaxKind::L_BRACKET, SyntaxKind::R_BRACKET) {
                    break;
                }
                let wrap = lhs.precede(p);
                p.bump(); // `[`
                p.nesting_depth += 1;
                p.bracket_stack.push(BracketKind::Bracket);
                expr_or_error(p, "index expression");
                p.bracket_stack.pop();
                p.nesting_depth -= 1;
                p.expect(SyntaxKind::R_BRACKET, "`]`");
                lhs = wrap.complete(p, SyntaxKind::INDEX_EXPR);
            }
            SyntaxKind::QUESTION => {
                // Check for refused JS ternary `c ? a : b` (`docs/design.md:28328`):
                // a `?` followed on the same line by something that starts a value and later `:`
                // is ternary; otherwise postfix `?` (Result propagation).
                if is_ternary_after_question(p) {
                    let q_range = p.current_range();
                    let wrap = lhs.precede(p);
                    p.bump(); // `?`
                    p.error_at(
                        Code::S014,
                        q_range,
                        [
                            Arg::Text(
                                "`c ? a : b` is JavaScript's, and Laros has no `? :` operator"
                                    .into(),
                            ),
                            Arg::Text("Write `if (c) a else b`.".into()),
                        ],
                    );
                    let _ = parse_expr(p);
                    if p.eat(SyntaxKind::COLON) {
                        let _ = parse_expr(p);
                    }
                    lhs = wrap.complete(p, SyntaxKind::ERROR);
                } else {
                    let wrap = lhs.precede(p);
                    p.bump(); // `?`
                    lhs = wrap.complete(p, SyntaxKind::TRY_EXPR);
                }
            }
            SyntaxKind::REFUSED_PLUS_PLUS | SyntaxKind::REFUSED_MINUS_MINUS
                if !p.current_break_before() =>
            {
                // Lexer already emitted S014; wrap cleanly so the tree stays valid (`docs/design.md:28344`).
                let wrap = lhs.precede(p);
                p.bump();
                lhs = wrap.complete(p, SyntaxKind::BIN_EXPR);
            }
            _ => break,
        }
    }

    Some(lhs)
}

fn is_ternary_after_question(p: &mut Parser<'_>) -> bool {
    if p.nth_break_before(1) {
        return false;
    }
    let next = p.nth(1);
    let starts_val = matches!(
        next,
        SyntaxKind::NAME
            | SyntaxKind::NUMBER
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::KW_TRUE
            | SyntaxKind::KW_FALSE
            | SyntaxKind::KW_NULL
            | SyntaxKind::L_PAREN
    );
    if !starts_val {
        return false;
    }
    // Bounded scan on the same line (up to 16 tokens) for `:`.
    for i in 2..16 {
        let k = p.nth(i);
        if k == SyntaxKind::EOF || p.nth_break_before(i) {
            return false;
        }
        if k == SyntaxKind::COLON {
            return true;
        }
        if matches!(k, SyntaxKind::SEMI | SyntaxKind::R_BRACE) {
            return false;
        }
    }
    false
}

fn expr_or_error(p: &mut Parser<'_>, desc: &str) {
    if parse_expr(p).is_none() {
        p.error_here(
            Code::S020,
            [
                Arg::Text(format!("expected {desc}").into()),
                Arg::Text(format!("Add a valid {desc}.").into()),
            ],
        );
    }
}
