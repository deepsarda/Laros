//! One member of a union: a type, `type User` or `number`, or a new case, `Circle(number radius)`
//! (Language specification → Types → Unions → Members: type cases and new cases).

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S020};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::attributes::token_after_attributes;
use crate::parser::decls::names::{parse_new_name, why_no_name};
use crate::parser::decls::params::{ParamSite, parse_param_list};
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::types::{at_question, parse_type_node};
use crate::parser::decls::{dispatch, parse_attributes};
use crate::parser::foreign::{Form, Takes, quote_line, report_undeclared, type_at, written_in};
use crate::parser::type_scan::TypeNames;
use crate::parser::{CompletedMarker, Parser, note, quoted, token};

/// What goes on with a union after a member's first name.
const GOES_ON_WITH_MEMBER: [SyntaxKind; 5] = [
    SyntaxKind::PIPE,
    SyntaxKind::L_PAREN,
    SyntaxKind::LT,
    SyntaxKind::DOT,
    SyntaxKind::SEMI,
];

/// Whether the item below the union stands at the cursor, where a member goes: `record R { … }`,
/// `number n = 1`, or `page.title = "x"`, whose field is no type's name. Its attributes are its own.
fn at_item_below_union(p: &mut Parser<'_>) -> bool {
    if !p.current_break_before() || at_type_member(p) {
        return false;
    }
    if p.at(SyntaxKind::AT) {
        return token_after_attributes(p).is_some_and(|token| starts_item(p, token));
    }
    let sets_a_field =
        |p: &mut Parser<'_>| p.nth(1) == SyntaxKind::DOT && p.scan_type_lookahead(0).is_none();
    dispatch::at_item_below(p, &GOES_ON_WITH_MEMBER)
        || p.is_type_then_value_ident()
        || (p.at(SyntaxKind::NAME) && sets_a_field(p))
}

/// Whether the `type` before a member that's a type stands at the cursor, and no module of that name:
/// `type User`, and not `type.User`.
fn at_type_word(p: &mut Parser<'_>) -> bool {
    p.at_contextual_kw("type") && p.nth(1) != SyntaxKind::DOT
}

/// Whether `type User` stands at the cursor, a member that's a type. TypeScript's `type User = …`
/// is a declaration.
fn at_type_member(p: &mut Parser<'_>) -> bool {
    let is_type = at_type_word(p) && !p.nth_break_before(1);
    if !is_type || p.nth(1) == SyntaxKind::EQ {
        return false;
    }
    let after = p.scan_type_lookahead(1).unwrap_or(2);
    p.nth(after) != SyntaxKind::EQ
}

/// Whether `token`, the first after some attributes, starts an item, and no member of a union: a
/// word only an item starts with, or a type or a word with what no member has after it on its line.
fn starts_item(p: &Parser<'_>, token: Ahead) -> bool {
    let mut next = code_at(p, token.end);
    match token.kind {
        SyntaxKind::KW_FUNCTION | SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE => return true,
        SyntaxKind::NAME
            if &p.text()[token.start..token.end] == "type" && next.kind != SyntaxKind::DOT =>
        {
            return false;
        }
        SyntaxKind::NAME
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN => {}
        _ => return false,
    }
    if next.kind == SyntaxKind::DOT {
        let name = code_at(p, next.end); // `stripe.Event`
        next = code_at(p, name.end);
    }
    if next.kind == SyntaxKind::LT {
        next = after_type_args(p, next);
    }
    if next.kind == SyntaxKind::QUESTION {
        next = code_at(p, next.end);
    }
    !next.break_before && next.kind != SyntaxKind::EOF && !GOES_ON_WITH_MEMBER.contains(&next.kind)
}

/// The token after the type arguments that `open`, a `<`, starts, or the one no type has in it.
fn after_type_args(p: &Parser<'_>, open: Ahead) -> Ahead {
    let mut depth = 0usize;
    let mut token = open;
    loop {
        match token.kind {
            SyntaxKind::LT => depth += 1,
            SyntaxKind::GT => depth -= 1,
            SyntaxKind::NAME
            | SyntaxKind::DOT
            | SyntaxKind::COMMA
            | SyntaxKind::QUESTION
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_VOID
            | SyntaxKind::KW_NEVER => {}
            _ => return token,
        }
        token = code_at(p, token.end);
        if depth == 0 {
            return token;
        }
    }
}

/// A member of a union that was read.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Member {
    /// The kind of the type it is. `None` for a case.
    pub(super) kind: Option<SyntaxKind>,
    /// The type or the case with the `?` after it, which no member takes. `None` also where it has
    /// another mistake.
    pub(super) nullable: Option<TextRange>,
}

/// One member of a union, or, in an example, the placeholder for one left out.
pub(super) fn parse_union_member(p: &mut Parser<'_>) -> Member {
    if p.eat_placeholder_item() {
        return Member::default();
    }
    if at_item_below_union(p) {
        p.error_expected_here(note(NoteId::AUnionMember));
        return Member::default();
    }
    parse_member(p)
}

/// The member at the cursor.
pub(super) fn parse_member(p: &mut Parser<'_>) -> Member {
    let m = p.start();
    parse_attributes(p);
    let ctx = p.ctx().union_member(p.nest.len());
    let from = p.checkpoint();
    let ty = p.with_ctx(ctx, |p| {
        if at_type_word(p) {
            p.bump();
            return parse_type_node(p);
        }
        if let Some(ty) = parse_type_as_no_member_is_written(p) {
            return Some(ty);
        }
        if at_type_without_word(p) {
            return parse_type_node(p);
        }
        parse_case(p);
        None
    });
    let kind = ty.map(|ty| ty.kind(p));
    let is_clean = !p.found_mistake_since(from);
    let is_nullable = kind == Some(SyntaxKind::NULLABLE_TYPE) || eat_question(p);
    let nullable = p.span_since(from).filter(|_| is_nullable && is_clean);
    // A member that took no token is none: its error stands at the token.
    m.complete_unless_empty(p, SyntaxKind::UNION_MEMBER);
    Member { kind, nullable }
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

/// Reads the type at the cursor, with no `type` before it, that no member is written as: `() =>
/// string`, or TypeScript's `Todo[]`. Its one error writes it as a member, with the `type` where
/// that one needs it. `None` where no such type stands there.
fn parse_type_as_no_member_is_written(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let ty = type_at(p, 0, TypeNames::Foreign)?;
    if ty.form != Form::TypeScript && !p.at(SyntaxKind::L_PAREN) {
        return None;
    }
    let laros = ty.in_laros(p);
    if !needs_word(&laros.text) {
        return parse_type_node(p);
    }
    let range = ty.range(p);
    let member = format!("type {}", laros.text);
    if !report_undeclared(p, range, &laros, member.clone(), Takes::AnyType) {
        let found = quoted(quote_line(p, range));
        let advice = if laros.holds_anything {
            NoteId::WriteTypeAsIn
        } else {
            NoteId::WriteType
        };
        let fix = written_in(advice, member);
        p.error_at(
            S020 {
                expected: token("type"),
                found,
                fix,
            },
            range,
        );
    }
    parse_type_node(p)
}

/// Whether `ty`, a type as Laros writes it, is a member only with a `type` before it: neither its
/// lowercase name nor what stands after the name says that it's a type.
fn needs_word(ty: &str) -> bool {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let after_name = ty.trim_start_matches(is_name);
    !ty.starts_with(|c: char| c.is_ascii_lowercase()) && !after_name.starts_with(['<', '.'])
}

/// A case, `Circle(number r)`.
fn parse_case(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::NAME) || why_no_name(p, 0).is_some() {
        let case = parse_new_name(p);
        if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
            parse_param_list(p, ParamSite::Case, case);
        }
    } else if !skip_string_left_open(p) {
        p.error_expected_here(note(NoteId::AUnionMember));
    }
}
