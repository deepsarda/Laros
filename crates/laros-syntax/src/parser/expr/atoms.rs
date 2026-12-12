//! Primary expressions, string literals, lambdas, `if` expressions, timers, and argument lists.

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::expr::{parse_expr, parse_match_expr, record_map};
use crate::parser::{BracketKind, CompletedMarker, Parser, decls, markup, stmt};

pub(super) fn parse_primary(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    match p.current() {
        // Literals
        SyntaxKind::NUMBER => {
            // Check for `RateLit`: `decimal_lit "per" duration_lit` (`10 per 1m`).
            if p.nth_is_contextual_kw(1, "per") && p.nth(2) == SyntaxKind::DURATION_LIT {
                let m = p.start();
                p.bump(); // number
                p.bump(); // `per`
                p.bump(); // duration
                return Some(m.complete(p, SyntaxKind::RATE_EXPR));
            }
            let m = p.start();
            p.bump();
            Some(m.complete(p, SyntaxKind::LITERAL_EXPR))
        }
        SyntaxKind::DURATION_LIT
        | SyntaxKind::SIZE_LIT
        | SyntaxKind::PERCENT_LIT
        | SyntaxKind::KW_TRUE
        | SyntaxKind::KW_FALSE
        | SyntaxKind::PLACEHOLDER => {
            let m = p.start();
            p.bump();
            Some(m.complete(p, SyntaxKind::LITERAL_EXPR))
        }
        SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN | SyntaxKind::BAD_STRING => {
            Some(parse_string_expr(p))
        }
        SyntaxKind::TAGGED_STRING_NAME => {
            let m = p.start();
            p.bump(); // tag name
            parse_string_expr(p);
            Some(m.complete(p, SyntaxKind::TAGGED_STRING_EXPR))
        }
        SyntaxKind::KW_NULL => {
            let m = p.start();
            p.bump();
            Some(m.complete(p, SyntaxKind::NULL_EXPR))
        }
        SyntaxKind::KW_NOTHING => {
            let m = p.start();
            p.bump();
            Some(m.complete(p, SyntaxKind::NOTHING_EXPR))
        }
        SyntaxKind::KW_NOT_FOUND => {
            let m = p.start();
            p.bump();
            Some(m.complete(p, SyntaxKind::NOT_FOUND_EXPR))
        }
        SyntaxKind::KW_SELF => {
            let m = p.start();
            p.bump();
            Some(m.complete(p, SyntaxKind::SELF_EXPR))
        }
        SyntaxKind::KW_RAISE => {
            let m = p.start();
            p.bump();
            if !p.at(SyntaxKind::EOF)
                && !p.at(SyntaxKind::R_BRACE)
                && !p.at(SyntaxKind::SEMI)
                && !p.at(SyntaxKind::R_PAREN)
                && !p.at(SyntaxKind::COMMA)
                && !p.current_break_before()
            {
                let _ = parse_expr(p);
            }
            Some(m.complete(p, SyntaxKind::RAISE_EXPR))
        }
        SyntaxKind::KW_IF => Some(parse_if_expr(p)),
        SyntaxKind::KW_MATCH => Some(parse_match_expr(p)),
        SyntaxKind::L_PAREN => {
            if p.check_and_skip_excess_nesting(SyntaxKind::L_PAREN, SyntaxKind::R_PAREN) {
                return Some(p.start().complete(p, SyntaxKind::ERROR));
            }
            let m = p.start();
            p.bump(); // `(`
            p.nesting_depth += 1;
            p.bracket_stack.push(BracketKind::Paren);
            let _ = parse_expr(p);
            p.bracket_stack.pop();
            p.nesting_depth -= 1;
            p.expect(SyntaxKind::R_PAREN, "`)`");
            Some(m.complete(p, SyntaxKind::PAREN_EXPR))
        }
        SyntaxKind::L_BRACKET => Some(record_map::parse_list_expr(p)),
        SyntaxKind::L_BRACE => Some(record_map::parse_brace_expr(p)),
        // `<tag>` starts markup wherever a value can start (`docs/design.md:10778`).
        SyntaxKind::LT if p.nth(1) == SyntaxKind::NAME && p.nth_is_contiguous_with_prev(1) => {
            Some(markup::parse_element(p))
        }
        // `@{ expr }` in code mode is an error (`S023`), recovered by parsing valid stmt list
        // so `validate` doesn't emit a spurious cascading `S031`.
        SyntaxKind::AT_BRACE => {
            let m = p.start();
            p.error_here(Code::S023, []);
            p.bump(); // `@{`
            p.bracket_stack.push(BracketKind::BlockBrace);
            stmt::parse_stmt_list(p, SyntaxKind::R_BRACE, false);
            p.bracket_stack.pop();
            p.expect(SyntaxKind::R_BRACE, "`}`");
            Some(m.complete(p, SyntaxKind::INSERTION_EXPR))
        }
        SyntaxKind::NAME => {
            // Timers: `after(5s) { ... }`, `every(1m) { ... }`, `everyFrame(number dt) { ... }`
            if matches!(p.current_text(), "after" | "every" | "everyFrame") && is_timer_expr(p) {
                return Some(parse_timer_expr(p));
            }

            // Record literal: `TypeName { ... }`, `Box<number> { ... }`, or `pkg.User { ... }`
            // (any valid `Type` followed by `{` on the same line).
            if let Some(after_ty) = p.scan_type_lookahead(0)
                && p.nth(after_ty) == SyntaxKind::L_BRACE
                && !p.nth_break_before(after_ty)
            {
                return Some(record_map::parse_record_expr(p));
            }

            Some(parse_path_expr(p))
        }
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
            // Type constructors / built-in type values (e.g. `string` in expressions if ever written).
            Some(parse_path_expr(p))
        }
        _ => None,
    }
}

pub(crate) fn parse_path_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    p.bump();
    m.complete(p, SyntaxKind::PATH_EXPR)
}

/// Parses a single-line `"..."`, multi-line `"""..."""`, or recovered `'...'`/`` `...` `` string.
pub(crate) fn parse_string_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    if p.at(SyntaxKind::BAD_STRING) {
        p.bump();
        return m.complete(p, SyntaxKind::STRING_EXPR);
    }

    let is_multi = p.at(SyntaxKind::MULTILINE_STRING_OPEN);
    let open_range = p.current_range();
    p.bump(); // `"` or `"""`

    let str_mode = if is_multi {
        Mode::StringMulti
    } else {
        Mode::StringSingle
    };
    let close_kind = if is_multi {
        SyntaxKind::MULTILINE_STRING_CLOSE
    } else {
        SyntaxKind::STRING_CLOSE
    };

    p.switch_mode(str_mode);
    loop {
        match p.current() {
            k if k == close_kind => {
                p.bump();
                break;
            }
            SyntaxKind::EOF => {
                let (msg, fix) = if is_multi {
                    (
                        "this `\"\"\"` string is never closed",
                        "Close it with `\"\"\"` on its own line.",
                    )
                } else {
                    (
                        "this string isn't closed before the end of its line",
                        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
                    )
                };
                p.error_at(
                    Code::S007,
                    open_range,
                    [Arg::Text(msg.into()), Arg::Text(fix.into())],
                );
                break;
            }
            SyntaxKind::DOLLAR_L_BRACE => {
                let interp = p.start();
                let hole_range = p.current_range();
                p.bump(); // `${`
                p.switch_mode(Mode::Code);
                p.nesting_depth += 1;
                p.bracket_stack.push(BracketKind::BlockBrace);
                if !p.at(SyntaxKind::R_BRACE) && !p.current_break_before() && !p.at(SyntaxKind::EOF)
                {
                    let _ = parse_expr(p);
                }
                p.bracket_stack.pop();
                p.nesting_depth -= 1;
                if p.at(SyntaxKind::R_BRACE) && !p.current_break_before() {
                    p.bump();
                } else {
                    p.error_at(
                        Code::S007,
                        hole_range,
                        [
                            Arg::Text("this `${` isn't closed on its line".into()),
                            Arg::Text("Put the expression on one line, or compute it into a constant first.".into()),
                        ],
                    );
                }
                interp.complete(p, SyntaxKind::STRING_INTERP);
                p.switch_mode(str_mode);
            }
            SyntaxKind::STRING_TEXT | SyntaxKind::STRING_ESCAPE => {
                p.bump();
            }
            _ => {
                p.bump();
            }
        }
    }

    p.switch_mode(Mode::Code);
    m.complete(p, SyntaxKind::STRING_EXPR)
}

pub(super) fn parse_lambda(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    decls::parse_param_list(p);
    if !p.expect(SyntaxKind::FAT_ARROW, "`=>`") {
        return m.complete(p, SyntaxKind::LAMBDA_EXPR);
    }
    if p.at(SyntaxKind::L_BRACE) {
        // Disambiguate `(T x) => { "a": 1 }` (map) vs `(T x) => { stmt }` (block) vs `() => {}` (empty braces).
        if p.nth(1) == SyntaxKind::R_BRACE || record_map::is_map_or_braces_after_lbrace(p) {
            record_map::parse_brace_expr(p);
        } else {
            stmt::parse_block(p);
        }
    } else {
        // Lambda body may be an expression or an assignment (`() => count += 1`).
        let body_m = p.start();
        let _ = parse_expr(p);
        if matches!(
            p.current(),
            SyntaxKind::EQ
                | SyntaxKind::PLUS_EQ
                | SyntaxKind::MINUS_EQ
                | SyntaxKind::STAR_EQ
                | SyntaxKind::SLASH_EQ
                | SyntaxKind::PERCENT_EQ
        ) && !p.current_break_before()
        {
            p.bump();
            let _ = parse_expr(p);
            body_m.complete(p, SyntaxKind::ASSIGN_STMT);
        } else {
            body_m.abandon(p);
        }
    }
    m.complete(p, SyntaxKind::LAMBDA_EXPR)
}

fn parse_if_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    p.bump(); // `if`
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        let _ = parse_expr(p);
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    if p.at(SyntaxKind::L_BRACE) {
        stmt::parse_block(p);
    } else {
        let _ = parse_expr(p);
    }
    if p.eat(SyntaxKind::KW_ELSE) {
        if p.at(SyntaxKind::L_BRACE) {
            stmt::parse_block(p);
        } else {
            let _ = parse_expr(p);
        }
    }
    m.complete(p, SyntaxKind::IF_EXPR)
}

fn is_timer_expr(p: &mut Parser<'_>) -> bool {
    if p.nth(1) != SyntaxKind::L_PAREN {
        return false;
    }
    let mut depth = 0usize;
    for i in 1..48 {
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

fn parse_timer_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    let is_every_frame = p.current_text() == "everyFrame";
    p.bump(); // `after` | `every` | `everyFrame`
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        if is_every_frame {
            decls::parse_type(p);
            decls::parse_name_def(p);
        } else {
            let _ = parse_expr(p);
        }
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    stmt::parse_block(p);
    m.complete(p, SyntaxKind::TIMER_EXPR)
}

pub(crate) fn parse_arg_list(p: &mut Parser<'_>) {
    let m = p.start();
    parse_arg_list_inner(p);
    m.complete(p, SyntaxKind::ARG_LIST);
}

pub(crate) fn parse_arg_list_inner(p: &mut Parser<'_>) {
    if p.check_and_skip_excess_nesting(SyntaxKind::L_PAREN, SyntaxKind::R_PAREN) {
        return;
    }
    if !p.expect(SyntaxKind::L_PAREN, "`(`") {
        return;
    }
    p.nesting_depth += 1;
    p.bracket_stack.push(BracketKind::Paren);

    while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
        if p.at(SyntaxKind::L_BRACE)
            && p.nth(1) != SyntaxKind::R_BRACE
            && !record_map::is_map_or_braces_after_lbrace(p)
        {
            break;
        }
        let arg = p.start();
        if (p.at(SyntaxKind::NAME) || p.current().is_reserved_keyword())
            && p.nth(1) == SyntaxKind::COLON
        {
            decls::parse_name_ref(p);
            p.bump(); // `:`
        }
        if parse_expr(p).is_none() {
            arg.abandon(p);
            if p.at_enclosing_close_bracket() {
                break;
            }
            p.error_bump(
                "expected argument expression",
                "Write an argument or close with `)`.",
            );
        } else {
            arg.complete(p, SyntaxKind::ARG);
        }
        if !p.eat(SyntaxKind::COMMA) {
            break;
        }
    }

    p.bracket_stack.pop();
    p.nesting_depth -= 1;
    p.expect(SyntaxKind::R_PAREN, "`)`");
}
