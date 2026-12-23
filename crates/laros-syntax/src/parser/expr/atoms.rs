//! Primary expressions.

use std::num::IntErrorKind;

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::lexer::Unit;
use crate::parser::expr::if_expr::parse_if_expr;
use crate::parser::expr::{
    expect_expr_after, parse_expr, parse_match_expr, parse_string_expr, record_map, timer,
};
use crate::parser::stmt::stray_at_keyword;
use crate::parser::{CompletedMarker, Nest, Parser, markup, stmt};

/// Whether a primary expression starts at the cursor: exactly when [`parse_primary`]
/// parses one, which debug builds check on every call.
pub(super) fn at_primary_start(p: &mut Parser<'_>) -> bool {
    if matches!(
        stray_at_keyword(p),
        Some(SyntaxKind::KW_IF | SyntaxKind::KW_MATCH)
    ) {
        return true;
    }
    match p.current() {
        SyntaxKind::L_BRACE => !record_map::at_header_body(p),
        SyntaxKind::LT => p.at_tag_start(),
        kind => is_primary_start(kind),
    }
}

/// Whether a token of `kind` can start a primary expression, whatever stands around it. A `<` can
/// when it starts a tag.
pub(in crate::parser) const fn is_primary_start(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NUMBER
            | SyntaxKind::DURATION_LIT
            | SyntaxKind::SIZE_LIT
            | SyntaxKind::PERCENT_LIT
            | SyntaxKind::KW_TRUE
            | SyntaxKind::KW_FALSE
            | SyntaxKind::PLACEHOLDER
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::MULTILINE_STRING_OPEN
            | SyntaxKind::BAD_STRING
            | SyntaxKind::TAGGED_STRING_NAME
            | SyntaxKind::KW_NULL
            | SyntaxKind::KW_NOTHING
            | SyntaxKind::KW_NOT_FOUND
            | SyntaxKind::KW_SELF
            | SyntaxKind::KW_RAISE
            | SyntaxKind::KW_IF
            | SyntaxKind::KW_MATCH
            | SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE
            | SyntaxKind::NAME
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_FUNCTION
    )
}

pub(super) fn parse_primary(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let starts = cfg!(debug_assertions).then(|| at_primary_start(p));
    let parsed = parse_primary_inner(p);
    debug_assert!(
        starts.is_none_or(|starts| starts == parsed.is_some()),
        "at_primary_start disagrees with parse_primary"
    );
    parsed
}

/// JavaScript's spread, where a value goes: refused, with what Laros writes there instead.
fn parse_spread(p: &mut Parser<'_>) -> CompletedMarker {
    let instead = match p.innermost_bracket() {
        Some(Nest::Bracket) => NoteId::SpreadInList,
        Some(Nest::Paren) => NoteId::SpreadInCall,
        _ => NoteId::SpreadElsewhere,
    };
    p.refuse_spread(instead)
}

fn parse_primary_inner(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    // `@if` and `@match` in code: refused, and read as `if` and `match` (`S034`).
    match stray_at_keyword(p) {
        Some(SyntaxKind::KW_IF) => return Some(parse_if_expr(p)),
        Some(SyntaxKind::KW_MATCH) => return Some(parse_match_expr(p)),
        _ => {}
    }
    match p.current() {
        SyntaxKind::PLACEHOLDER if p.spread_at(0) => Some(parse_spread(p)),
        // Literals
        SyntaxKind::NUMBER => {
            // Check for `RateLit`: `decimal_lit "per" duration_lit` (`10 per 1m`).
            if at_rate(p) {
                let m = p.start();
                report_prefixed_rate(p);
                p.bump(); // number
                p.bump(); // `per`
                p.bump(); // duration
                return Some(m.complete(p, SyntaxKind::RATE_EXPR));
            }
            if at_unit_after_blank(p) {
                return Some(parse_number_apart_from_unit(p));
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
        SyntaxKind::KW_FUNCTION => Some(parse_js_function_expr(p)),
        SyntaxKind::KW_IF => Some(parse_if_expr(p)),
        SyntaxKind::KW_MATCH => Some(parse_match_expr(p)),
        SyntaxKind::L_PAREN => Some(p.nested_node(Nest::Paren, |p| {
            let m = p.start();
            p.bump(); // `(`
            expect_expr_after(p, "(");
            p.expect_close();
            m.complete(p, SyntaxKind::PAREN_EXPR)
        })),
        SyntaxKind::L_BRACKET => Some(record_map::parse_list_expr(p)),
        SyntaxKind::L_BRACE if record_map::at_header_body(p) => None,
        SyntaxKind::L_BRACE => Some(record_map::parse_brace_expr(p)),
        // `<tag>` starts markup wherever a value can start (Language specification → Markup → Modes
        // → Where a tag can start).
        SyntaxKind::LT if p.at_tag_start() => Some(markup::parse_element(p)),
        // `@{ … }` in code is an error (`S062`), read as the value it holds, with its
        // statements parsed so `validate` adds no `S031`.
        SyntaxKind::AT_BRACE => Some(p.nested_node(Nest::Block, |p| {
            let m = p.start();
            p.error_here(Code::S062, []);
            p.bump(); // `@{`
            stmt::parse_stmt_list(p, SyntaxKind::R_BRACE, stmt::StmtList::Insertion);
            p.expect_close();
            m.complete(p, SyntaxKind::INSERTION_EXPR)
        })),
        SyntaxKind::NAME => {
            if timer::at_timer_word(p) {
                return Some(timer::parse_timer_or_call(p));
            }

            // Record literal: `TypeName { ... }`, `Box<number> { ... }`, or `pkg.User { ... }`
            // (any valid `Type` followed by `{` on the same line, or on the next one where that
            // goes on with it).
            if let Some(after_ty) = p.scan_type_lookahead(0)
                && p.nth(after_ty) == SyntaxKind::L_BRACE
                && (!p.nth_break_before(after_ty) || record_map::fields_go_on_below(p, after_ty))
                && !p.in_bare_header()
            {
                return Some(record_map::parse_record_expr(p));
            }

            Some(parse_path_expr(p))
        }
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
            // Type constructors / built-in type values (e.g. `string` in expressions if ever
            // written).
            Some(parse_path_expr(p))
        }
        _ => None,
    }
}

/// Whether a rate stands at the cursor's number, `10 per 1m`. `per` is a name anywhere else, so on
/// the line below a whole statement it starts another one (Language specification → Lexical
/// structure → Statements and line breaks).
fn at_rate(p: &mut Parser<'_>) -> bool {
    p.nth_is_contextual_kw(1, "per")
        && p.nth(2) == SyntaxKind::DURATION_LIT
        && (!p.nth_break_before(1) || p.goes_on_over_lines())
}

/// Whether nothing but a blank stands between the decimal number at the cursor and a unit's name, as
/// in `after(5 s)`, and the value ends or goes on with an operator after it: `f(5 d.x)` lacks a `,`.
///
/// Only in brackets. In a block a word left over on a statement's line, as in `number x = 30 s`, is
/// a second statement there, and that's its error (Compiler → 10. The front end → The parser →
/// Recovery).
fn at_unit_after_blank(p: &mut Parser<'_>) -> bool {
    if p.nth(1) != SyntaxKind::NAME
        || Unit::from_suffix(p.nth_text(1)).is_none()
        || matches!(p.innermost_bracket(), None | Some(Nest::Block))
    {
        return false;
    }
    let is_decimal = !p.current_text().contains(|c: char| c.is_ascii_alphabetic());
    let (number, unit) = (p.current_range(), p.nth_range(1));
    let between = &p.text()[TextRange::new(number.end(), unit.start())];
    is_decimal
        && !between.is_empty()
        && between.trim_start_matches([' ', '\t']).is_empty()
        && (p.nth_break_before(2)
            || matches!(
                p.nth(2),
                SyntaxKind::COMMA
                    | SyntaxKind::SEMI
                    | SyntaxKind::R_PAREN
                    | SyntaxKind::R_BRACKET
                    | SyntaxKind::R_BRACE
                    | SyntaxKind::PLUS
                    | SyntaxKind::MINUS
                    | SyntaxKind::STAR
                    | SyntaxKind::SLASH
                    | SyntaxKind::EOF
            ))
}

/// The number at the cursor and its unit, with a blank between them, as one error node: neither is
/// a value of its own.
fn parse_number_apart_from_unit(p: &mut Parser<'_>) -> CompletedMarker {
    let (number, unit) = (p.current_range(), p.nth_range(1));
    let joined = format!("{}{}", p.current_text(), p.nth_text(1));
    let whole = number.cover(unit);
    let args = [p.quote(whole), Arg::Text(joined.as_str().into())];
    p.error_with_fix(Code::S171, whole, args, &joined);
    let m = p.start();
    p.bump(); // number
    p.bump(); // unit
    m.complete(p, SyntaxKind::ERROR)
}

/// Reports the number at the cursor, a rate's, when it's hex, binary or octal: a rate takes a
/// decimal one (Language specification → Lexical structure → Literals → Unit literals).
fn report_prefixed_rate(p: &mut Parser<'_>) {
    let (number, duration) = (p.current_range(), p.nth_range(2));
    let text = p.current_text();
    let radix = match text.get(..2) {
        Some("0x") => 16,
        Some("0b") => 2,
        Some("0o") => 8,
        _ => return,
    };
    let decimal = match u128::from_str_radix(&text[2..].replace('_', ""), radix) {
        Ok(value) => value.to_string(),
        Err(error) if *error.kind() == IntErrorKind::PosOverflow => "…".to_owned(),
        Err(_) => return, // the lexer reported its digits
    };
    let args = [
        p.quote(number),
        Arg::Text(decimal.into()),
        p.quote(duration),
    ];
    p.error_at(Code::S141, number, args);
}

pub(crate) fn parse_path_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    p.bump();
    m.complete(p, SyntaxKind::PATH_EXPR)
}

/// JavaScript's function expression where a value goes, `function (a) { … }` (`S096`): one
/// error at `function`, and one error node through its parameters and its block, so what
/// stands around it reads on (Compiler → 10. The front end → The parser → Recovery, rule 1).
/// A statement's `function` declares a function, and never comes here.
fn parse_js_function_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    let keyword = p.current_range();
    p.error_at(Code::S096, keyword, []);
    p.bump(); // `function`
    // A name or a return type, up to the parameters.
    while !p.at(SyntaxKind::L_PAREN)
        && !p.at(SyntaxKind::L_BRACE)
        && !p.at(SyntaxKind::EOF)
        && !p.current_break_before()
        && !p.at_enclosing_close_bracket()
        && !p.at(SyntaxKind::R_BRACE)
        && !p.at(SyntaxKind::SEMI)
    {
        p.bump_unit();
    }
    if p.at(SyntaxKind::L_PAREN) {
        p.skip_construct();
    }
    if p.at(SyntaxKind::L_BRACE) {
        p.skip_construct();
    }
    m.complete(p, SyntaxKind::ERROR)
}
