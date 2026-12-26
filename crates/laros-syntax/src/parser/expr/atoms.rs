//! Primary expressions.

use laros_base::TextRange;
use laros_diagnostics::{
    Diagnostic, NoteId,
    messages::{S062, S096},
};

use crate::SyntaxKind;
use crate::parser::expr::if_expr::parse_if_expr;
use crate::parser::expr::number::parse_number;
use crate::parser::expr::statements_in_braces::parse_statements_in_braces;
use crate::parser::expr::without_repeats::{list_of_set_at, spread_set_at};
use crate::parser::expr::{
    expect_expr_after, parse_expr, parse_match_expr, parse_string_expr, record_map, timer,
};
use crate::parser::stmt::stray_at_keyword;
use crate::parser::{CompletedMarker, Nest, Parser, decls, markup, parts, stmt};

/// `@{ … }` in code, which is an error and read as the value it holds, with its statements parsed so
/// `validate` adds no `S031`. The quick fix leaves a value on one line without its `@{` and `}`.
fn parse_insertion_in_code(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    let open = p.current_range();
    let error = p.record_to_amend(Diagnostic::new(S062 {}, p.anchor(open)), open);
    p.bump(); // `@{`
    let inside = p.checkpoint();
    stmt::parse_stmt_list(p, SyntaxKind::R_BRACE, stmt::StmtList::Insertion);
    let (is_clean, close) = (p.clean_since(inside), p.current_range());
    let code = &p.text()[TextRange::new(open.end(), close.start().max(open.end()))];
    // Without its `}`, the value would be one word with a name that touches it.
    let is_apart = !p.text()[close.end().into()..].starts_with(char::is_alphanumeric);
    let is_value = is_clean && !code.trim().is_empty() && !code.contains(['\n', ';']);
    if is_value && is_apart && p.at(SyntaxKind::R_BRACE) {
        p.give_edit(error, [open, close].map(|brace| (brace, String::new())));
    }
    p.expect_close();
    m.complete(p, SyntaxKind::INSERTION_EXPR)
}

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
    let Some(set) = spread_set_at(p) else {
        return p.refuse_spread(instead, None);
    };
    // `[...new Set(tags), tag]`: joined to the others is the list without its repeats.
    let spread = p.refuse_spread(instead, Some(&set));
    p.make_part_of_error([set.new]);
    spread
}

fn parse_primary_inner(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    // `@if` and `@match` in code: refused, and read as `if` and `match` (`S034`).
    match stray_at_keyword(p) {
        Some(SyntaxKind::KW_IF) => return Some(parse_if_expr(p)),
        Some(SyntaxKind::KW_MATCH) => return Some(parse_match_expr(p)),
        _ => {}
    }
    if let Some(list) = list_of_set_at(p) {
        return Some(list.parse(p));
    }
    // From here on, a misspelled `iff` is the `if` it's meant to be.
    stmt::read_misspelled_keyword_of_value(p);
    if let Some(value) = stmt::parse_switch_of_value(p) {
        return Some(value);
    }
    match p.current() {
        SyntaxKind::PLACEHOLDER if p.spread_at(0) => Some(parse_spread(p)),
        // Literals
        SyntaxKind::NUMBER => Some(parse_number(p)),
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
                parse_expr(p);
            }
            Some(m.complete(p, SyntaxKind::RAISE_EXPR))
        }
        SyntaxKind::KW_FUNCTION => {
            let word = p.current_range();
            Some(parse_js_function_expr(p, word))
        }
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
        SyntaxKind::L_BRACE => {
            let statements = parse_statements_in_braces(p);
            Some(statements.unwrap_or_else(|| record_map::parse_brace_expr(p)))
        }
        // `<tag>` starts markup wherever a value can start (Language specification → Markup → Modes
        // → Where a tag can start).
        SyntaxKind::LT if p.at_tag_start() => Some(markup::parse_element(p)),
        SyntaxKind::AT_BRACE => Some(p.nested_node(Nest::Block, parse_insertion_in_code)),
        SyntaxKind::NAME => {
            let words = p.current_range();
            let count = decls::words_in_front(p, 0);
            if count > 0 && p.nth(count) == SyntaxKind::KW_FUNCTION {
                decls::take_words(p, count); // they're part of the function's own error
                return Some(parse_js_function_expr(p, words));
            }

            if timer::at_timer_word(p) {
                return Some(timer::parse_timer_or_call(p));
            }

            if record_map::at_record_expr(p) {
                return Some(record_map::parse_record_expr(p, false));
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

pub(crate) fn parse_path_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    p.bump();
    m.complete(p, SyntaxKind::PATH_EXPR)
}

/// JavaScript's function expression where a value goes, `function (a) { … }` (`S096`): one error at
/// `function` and the words before it, which start with `first`, and one error node through its
/// parameters, TypeScript's return type and its block, so what stands around it reads on (Compiler →
/// 10. The front end → The parser → Recovery, rule 1). A statement's `function` declares a function, and
/// never comes here.
fn parse_js_function_expr(p: &mut Parser<'_>, first: TextRange) -> CompletedMarker {
    let m = p.start();
    let words = first.cover(p.current_range());
    p.error_at(S096 {}, words);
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
    if at_type_before_block(p) {
        parts::skip_type(p);
    }
    if p.at(SyntaxKind::L_BRACE) {
        p.skip_construct();
    }
    m.complete(p, SyntaxKind::ERROR)
}

/// Whether a type stands at the cursor behind a `:`, with the `{` of a function's block after it. The `:`
/// of `a ? function () { } : b` has none.
fn at_type_before_block(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COLON) && {
        let ty = p.current_range().end().into();
        parts::end_of_type(p, ty).next.kind == SyntaxKind::L_BRACE
    }
}
