//! JavaScript's rest parameter, `...rest`, in the list of a declaration or a lambda (`S068`).
//!
//! Laros has none: a list takes what it gathers, `List<string> rest`. The error covers the whole
//! parameter and writes that list, with the type that's written, in any language's order:
//! `...string rest`, `...rest: string[]`, or Java's `string... rest`. The name counts as declared.

use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::decls::params::parse_param_end;
use crate::parser::decls::parse_name_def;
use crate::parser::foreign::{
    Form, LarosType, Takes, parse_type_in_a_mistake, report_undeclared, type_at, whole_type_at,
    written_in,
};
use crate::parser::type_scan::{LtBelow, TypeNames};
use crate::parser::{Parser, parts};

/// The name a message gives a list that has none, as in `...[a, b]`.
const NO_NAME: &str = "items";

/// Whether a rest parameter stands at the cursor, where a parameter goes: a `...` and what it
/// gathers, or a type, a `...` and a name. One with nothing after it stands for parameters left
/// out.
pub(super) fn at_rest_param(p: &mut Parser<'_>) -> bool {
    if p.at(SyntaxKind::PLACEHOLDER) {
        return p.spread_at(0)
            || p.nth(1) == SyntaxKind::NAME
            || type_at(p, 1, TypeNames::Foreign).is_some();
    }
    type_at(p, 0, TypeNames::Any).is_some_and(|ty| {
        p.nth(ty.end) == SyntaxKind::PLACEHOLDER && p.nth(ty.end + 1) == SyntaxKind::NAME
    })
}

/// Reads the rest parameter at the cursor as an error node, with its one error.
pub(super) fn parse_rest_param(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    let err = p.start();
    // `string... rest`, as Java writes it, or `...string rest`.
    let item = (!p.at(SyntaxKind::PLACEHOLDER))
        .then(|| parse_type(p))
        .flatten();
    let dots = p.current_range();
    p.bump(); // `...`, whose own error in a file is for code left out
    p.cover(dots);
    let (ty, name) = parse_gathered(p);
    parse_param_end(p);
    err.complete(p, SyntaxKind::ERROR);
    let Some(whole) = p.span_since(from) else {
        return;
    };
    let is_of_items = item.is_some();
    let ty = item.or(ty);
    let list = match &ty {
        Some(ty) if is_of_items => format!("List<{}>", ty.text),
        Some(ty) if ty.text.starts_with("List<") => ty.text.clone(),
        Some(ty) => format!("List<{}>", ty.text),
        None => "List<string>".to_owned(),
    };
    let list = format!("{list} {}", name.unwrap_or(NO_NAME));
    if ty.is_some_and(|ty| report_undeclared(p, whole, &ty, list.clone(), Takes::AnyType)) {
        return;
    }
    let fix: Arg = written_in(NoteId::TakeAList, list);
    p.error_at(Code::S068, whole, [fix]);
}

/// Reads what stands after the `...`, and returns the type and the name in it.
fn parse_gathered<'a>(p: &mut Parser<'a>) -> (Option<LarosType>, Option<&'a str>) {
    if parts::opens_at(p, 0) {
        let quiet = p.ctx().quiet();
        p.with_ctx(quiet, |p| parts::parse_param(p, None));
        return (None, None);
    }
    let mut ty = None;
    if at_type_before_name(p) {
        ty = parse_type(p);
    }
    let name = p.at(SyntaxKind::NAME).then(|| {
        let name = p.current_range();
        parse_name_def(p);
        &p.text()[name]
    });
    if p.at(SyntaxKind::COLON) && whole_type_at(p, 1, TypeNames::Any, LtBelow::TypeArgs).is_some() {
        p.bump();
        ty = parse_type(p);
    }
    (ty, name)
}

/// Whether a type stands at the cursor, before the name or with none. Before a `:` stands the name,
/// whatever it's called.
fn at_type_before_name(p: &mut Parser<'_>) -> bool {
    match type_at(p, 0, TypeNames::Foreign) {
        Some(ty) => p.nth(ty.end) != SyntaxKind::COLON,
        None => p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::NAME,
    }
}

/// Reads the type at the cursor, and returns it if a value can have it. No value is there to tell the
/// one meant by a type of any value, so a `…` stands for that.
fn parse_type(p: &mut Parser<'_>) -> Option<LarosType> {
    let laros = whole_type_at(p, 0, TypeNames::Any, LtBelow::TypeArgs)
        .filter(|ty| ty.form != Form::Void)
        .map(|ty| ty.in_laros_leaving_any_out(p));
    let _ = parse_type_in_a_mistake(p);
    laros
}
