//! Primary expressions.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Diagnostic, messages::S062, words::Place};

use crate::SyntaxKind;
use crate::parser::expr::if_expr::parse_if_expr;
use crate::parser::expr::number::parse_number;
use crate::parser::expr::statements_in_braces::parse_statements_in_braces;
use crate::parser::expr::{
    expect_expr_after, parse_expr, parse_match_expr, parse_string_expr, record_map, timer,
};
use crate::parser::stmt::stray_at_keyword;
use crate::parser::{CompletedMarker, Nest, Parser, decls, markup, parts, stmt};

/// Refuses the call of the `notFound` at `word`, whose `(` is at the cursor: it's a word and no function. The quick
/// fix takes out a `()` with nothing in it.
fn refuse_call_of_not_found(p: &mut Parser<'_>, word: TextRange) {
    let parens = TextRange::at(p.current_range().start(), TextSize::of("()"));
    if p.text()[parens.start().into()..].starts_with("()") {
        let without = (parens, String::new());
        p.error_of_word_with_changes("notFound", Place::CalledWord, word, [without]);
    } else {
        p.error_of_word("notFound", Place::CalledWord, word);
    }
}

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
        SyntaxKind::KW_ASYNC => words_before_function(p).is_some(),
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
            | SyntaxKind::KW_SWITCH
            | SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE
            | SyntaxKind::NAME
            | SyntaxKind::KW_FUNCTION
    ) || kind.is_builtin_type()
}

/// How many words of other languages, like `async`, stand at the cursor before a `function` that's a value.
fn words_before_function(p: &mut Parser<'_>) -> Option<usize> {
    let count = decls::words_in_front(p, 0);
    (count > 0 && p.nth(count) == SyntaxKind::KW_FUNCTION).then_some(count)
}

/// The `function` that's a value, if [words of other languages](words_before_function) stand before it at
/// the cursor. They're part of its one error.
fn parse_function_after_words(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let count = words_before_function(p)?;
    let words = p.current_range();
    decls::take_words(p, count);
    Some(parse_js_function_expr(p, words))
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

fn parse_primary_inner(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    // `@if` and `@match` in code: refused, and read as `if` and `match` (`S034`).
    match stray_at_keyword(p) {
        Some(SyntaxKind::KW_IF) => return Some(parse_if_expr(p)),
        Some(SyntaxKind::KW_MATCH) => return Some(parse_match_expr(p)),
        _ => {}
    }
    // From here on, a misspelled `iff` is the `if` it's meant to be.
    stmt::read_misspelled_keyword_of_value(p);
    if let Some(value) = stmt::parse_switch_of_value(p) {
        return Some(value);
    }
    match p.current() {
        SyntaxKind::PLACEHOLDER if p.spread_at(0) => Some(p.refuse_placeholder()),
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
            let (m, word) = (p.start(), p.current_range());
            p.bump();
            if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
                refuse_call_of_not_found(p, word);
            }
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
            if !p.current().ends_value() && !p.current_break_before() {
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
        SyntaxKind::KW_ASYNC => parse_function_after_words(p),
        SyntaxKind::NAME => {
            let function = parse_function_after_words(p);
            if function.is_some() {
                return function;
            }

            if timer::at_timer_word(p) {
                return Some(timer::parse_timer_or_call(p));
            }

            if record_map::at_record_expr(p) {
                return Some(record_map::parse_record_expr(p));
            }

            Some(parse_path_expr(p))
        }
        // The `number` of `number.parse(text)`.
        kind if kind.is_builtin_type() => Some(parse_path_expr(p)),
        _ => None,
    }
}

pub(crate) fn parse_path_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    p.bump();
    m.complete(p, SyntaxKind::PATH_EXPR)
}

/// JavaScript's function expression where a value goes, `function (a) { … }`: one error at
/// `function` and the words before it, which start with `first`, and one error node through its
/// parameters, TypeScript's return type and its block, so what stands around it reads on (Compiler →
/// 10. The front end → The parser → Recovery, rule 1). A statement's `function` declares a function, and
/// never comes here.
fn parse_js_function_expr(p: &mut Parser<'_>, first: TextRange) -> CompletedMarker {
    let m = p.start();
    let words = first.cover(p.current_range());
    p.error_of_word("function", Place::Before, words);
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
