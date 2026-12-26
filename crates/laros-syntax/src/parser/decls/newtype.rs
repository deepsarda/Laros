//! `newtype Email(string)`, and one with its base type after an `=`, as TypeScript gives a type
//! another name (Language specification → Types → Newtypes).

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S178};

use crate::SyntaxKind;
use crate::parser::decls::header::skip_words_before;
use crate::parser::decls::items::parse_name_alone;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::{dispatch, parse_type_node};
use crate::parser::foreign::{
    LarosType, Takes, parse_type_in_a_mistake, report_undeclared, type_at, what_to_write,
    written_in,
};
use crate::parser::stmt::ends_line;
use crate::parser::type_scan::TypeNames;
use crate::parser::{Checkpoint, Missing, Parser, note};

pub(super) fn parse_newtype_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let from = p.checkpoint();
    p.bump(); // `newtype`
    let name = parse_name_alone(p, NoteId::ANewtype);
    if at_base_without_parens(p) {
        parse_base_without_parens(p, from, name);
        return SyntaxKind::NEWTYPE_DECL;
    }
    // `extends B`, or another word a newtype doesn't take: a type goes in the parentheses.
    let at_words = p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::NAME;
    if at_words && !p.current_break_before() {
        let said = p.said_at_cursor();
        if !skip_words_before(p, SyntaxKind::L_PAREN, Missing::Sign("("), said) {
            return SyntaxKind::NEWTYPE_DECL;
        }
    }
    if !skip_string_left_open(p) {
        let _ = p.paren_header(|p| {
            let _ = parse_type_node(p);
            skip_string_left_open(p);
        });
    }
    SyntaxKind::NEWTYPE_DECL
}

/// Whether the base type stands at the cursor with no parentheses: after an `=` or a `:`, or alone
/// up to the line's end.
fn at_base_without_parens(p: &mut Parser<'_>) -> bool {
    match p.current() {
        SyntaxKind::EQ | SyntaxKind::COLON => true,
        SyntaxKind::L_PAREN => false,
        _ => !p.current_break_before() && at_type_alone(p),
    }
}

/// Whether a type stands at the cursor, however it's written, and nothing after it on its line.
fn at_type_alone(p: &mut Parser<'_>) -> bool {
    type_at(p, 0, TypeNames::Foreign).is_some_and(|ty| ends_line(p, ty.end))
}

/// Reads the base type at the cursor of the newtype called `name` that starts at `from`, with one
/// error over the declaration. Nothing after an `=` is the same mistake.
fn parse_base_without_parens(p: &mut Parser<'_>, from: Checkpoint, name: Option<TextRange>) {
    // Between them stand no type parameters, whose own error `laros fix` leaves.
    let follows_name = p.last_token_range() == name;
    if matches!(p.current(), SyntaxKind::EQ | SyntaxKind::COLON) {
        let err = p.start();
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
    }
    let at_type = if p.current_break_before() {
        at_type_alone(p) // what else stands on the line below is no part of it
    } else {
        type_at(p, 0, TypeNames::Any).is_some()
    };
    let base = if at_type {
        parse_type_in_a_mistake(p)
    } else {
        None
    };
    let more = !ends_line(p, 0) && !dispatch::at_top_level_recovery(p);
    if more {
        // TypeScript's `string & { … }`.
        let err = p.start();
        p.skip_rest_of_line();
        err.complete_unless_empty(p, SyntaxKind::ERROR);
    }
    // A name that's missing is the one error.
    if let (Some(name), Some(whole)) = (name, p.span_since(from)) {
        report_base(p, whole, name, base, follows_name && !more);
    }
}

/// Reports `whole`, the newtype called `name` whose `base` stands with no parentheses. `is_all`
/// when nothing else stands in it.
fn report_base(
    p: &mut Parser<'_>,
    whole: TextRange,
    name: TextRange,
    base: Option<LarosType>,
    is_all: bool,
) {
    let called = &p.text()[name];
    let in_parens = |ty: &str| format!("newtype {called}({ty})");
    let ty = base
        .as_ref()
        .map(|ty| ty.text.as_str())
        .filter(|&ty| ty != "void");
    let right = in_parens(ty.unwrap_or("string"));
    if let Some(ty) = &base
        && let Some(declared) = &ty.declares
        && ty.is_to_declare()
    {
        let fix = written_in(NoteId::WriteType, declared.named(called));
        p.error_at(
            S178 {
                what: NoteId::ANewtypeHoldsOneType,
                fix,
            },
            whole,
        );
        return;
    }
    if let Some(ty) = &base
        && report_undeclared(p, whole, ty, right.clone(), Takes::AnyType)
    {
        return; // `List<string | number>`
    }
    let message = note(NoteId::ABaseGoesInParentheses);
    if base.as_ref().is_some_and(|ty| ty.holds_anything) {
        let fix = written_in(NoteId::WriteTypeAsIn, right);
        p.error_at(S178 { what: message, fix }, whole);
        return;
    }
    let message = S178 {
        what: message,
        fix: what_to_write(base.as_ref(), right.clone()),
    };
    let has_comment = ["<!--", "/*", "//"]
        .iter()
        .any(|open| p.text()[whole].contains(open));
    let is_told = base.as_ref().is_some_and(LarosType::is_told);
    if ty.is_some() && is_told && is_all && !has_comment {
        p.error_with_fix(message, whole, right);
    } else {
        p.error_at(message, whole);
    }
}
