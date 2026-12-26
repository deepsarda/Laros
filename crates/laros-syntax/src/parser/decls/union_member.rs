//! One member of a union: a type, `type User` or `number`, or a new case, `Circle(number radius)`
//! (Language specification → Types → Unions → Members: type cases and new cases).

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S204};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::attributes::token_after_attributes;
use crate::parser::decls::names::{parse_new_name, why_no_name};
use crate::parser::decls::params::{ParamSite, parse_fields_in_braces, parse_param_list};
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::types::{at_question, parse_type_node};
use crate::parser::decls::{dispatch, parse_attributes};
use crate::parser::{Missing, Parser};

/// Whether the item below the union stands at the cursor, where a member goes: `record R { … }`,
/// `number n = 1`, `page.title = "x"`, or a function, whose attributes are its own.
fn at_item_below_union(p: &mut Parser<'_>) -> bool {
    let sets_a_field =
        p.nth(1) == SyntaxKind::DOT && p.nth_text(2).starts_with(|c: char| c.is_ascii_lowercase());
    p.current_break_before()
        && (sets_a_field
            || dispatch::at_declaration_for_type(p)
            || token_after_attributes(p).is_some_and(|token| starts_item(p, token)))
}

/// Whether `token` is a word that starts an item. `page.Kind` is a package's type.
fn starts_item(p: &Parser<'_>, token: Ahead) -> bool {
    match token.kind {
        SyntaxKind::KW_FUNCTION | SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE => true,
        SyntaxKind::NAME => {
            dispatch::is_declaration_word(&p.text()[token.start..token.end])
                && matches!(
                    code_at(p, token.end).kind,
                    SyntaxKind::NAME
                        | SyntaxKind::KW_STRING
                        | SyntaxKind::KW_NUMBER
                        | SyntaxKind::KW_BOOLEAN
                )
        }
        _ => false,
    }
}

/// Whether the `type` before a member that's a type stands at the cursor, and no module of that name:
/// `type User`, and not `type.User`.
fn at_type_word(p: &mut Parser<'_>) -> bool {
    p.at_contextual_kw("type") && p.nth(1) != SyntaxKind::DOT
}

/// Whether lookahead token `n` is a case's name with nothing after it that no case has.
pub(super) fn at_case(p: &mut Parser<'_>, n: usize) -> bool {
    let is_name =
        p.nth(n) == SyntaxKind::NAME && p.nth_text(n).starts_with(|c: char| c.is_ascii_uppercase());
    let goes_on = matches!(
        p.nth(n + 1),
        SyntaxKind::PIPE
            | SyntaxKind::PIPE_PIPE
            | SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE
            | SyntaxKind::EOF
    );
    is_name && (goes_on || p.nth_break_before(n + 1))
}

/// One member of a union, or, in an example, the placeholder for one left out. Returns whether it ends
/// with a `?`, which no member takes.
pub(super) fn parse_union_member(p: &mut Parser<'_>) -> bool {
    if p.eat_placeholder_item() {
        return false;
    }
    if at_item_below_union(p) {
        p.error_expected_here(Missing::After(NoteId::MissingCase));
        return false;
    }
    let m = p.start();
    parse_attributes(p);
    let ctx = p.ctx().union_member(p.nest.len());
    let ty = p.with_ctx(ctx, |p| {
        if at_type_word(p) {
            p.bump();
            return parse_type_node(p);
        }
        if at_type_without_word(p) {
            return parse_type_node(p);
        }
        parse_case(p);
        None
    });
    let is_nullable_type = ty.is_some_and(|ty| ty.kind(p) == SyntaxKind::NULLABLE_TYPE);
    let is_nullable = is_nullable_type || eat_question(p);
    // A member that took no token is none: its error stands at the token.
    m.complete_unless_empty(p, SyntaxKind::UNION_MEMBER);
    is_nullable
}

/// Takes the `?` at the cursor, after a case, into an error node, and returns whether one stood there.
fn eat_question(p: &mut Parser<'_>) -> bool {
    let is_there = at_question(p);
    if is_there {
        let err = p.start();
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
    }
    is_there
}

/// Whether a type stands at the cursor that needs no `type` before it: `number`, `pkg.Type` or
/// `List<T>` (Language specification → Types → Unions → Members: type cases and new cases, rule 2).
fn at_type_without_word(p: &mut Parser<'_>) -> bool {
    match p.current() {
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => true,
        SyntaxKind::NAME => {
            p.nth(1) == SyntaxKind::DOT || (p.nth(1) == SyntaxKind::LT && !p.nth_break_before(1))
        }
        _ => false,
    }
}

/// A case, `Circle(number r)`.
fn parse_case(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::NAME) || why_no_name(p, 0).is_some() {
        let case = parse_new_name(p);
        if p.current_break_before() {
            return;
        }
        if p.at(SyntaxKind::L_PAREN) {
            parse_param_list(p, ParamSite::Case, case);
        } else if let Some(case) = case.filter(|_| p.at(SyntaxKind::L_BRACE)) {
            refuse_fields_in_braces(p, case);
        }
    } else if !skip_string_left_open(p) {
        p.error_expected_here(Missing::After(NoteId::MissingCase));
    }
}

/// Reads the fields of `case` in the braces at the cursor, as in Rust. Where the braces and the signs
/// between the fields are all that's wrong, the quick fix writes others.
fn refuse_fields_in_braces(p: &mut Parser<'_>, case: TextRange) {
    let from = p.checkpoint();
    parse_fields_in_braces(p, case);
    let Some(braces) = p.span_since(from) else {
        return;
    };
    let text = &p.text()[braces];
    let fields = text.trim_matches(['{', '}', ';', ',', ' ']);
    if p.found_mistake_since(from) || text.contains('\n') || fields.is_empty() {
        p.repeat_errors_since(from);
        p.error_at(S204::FieldsInBraces {}, braces);
        return;
    }
    let in_parens = format!("({})", fields.replace(';', ","));
    let replaced = TextRange::new(case.end(), braces.end());
    p.error_with_wider_fix(S204::FieldsInBraces {}, braces, replaced, in_parens);
}
