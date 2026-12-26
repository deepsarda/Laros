//! Functions, with a body or, in an `interface`, without one, and the clauses a function, a
//! component, a page and a layout take.

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S101, S103, S104, S112},
};

use crate::SyntaxKind;
use crate::ast::ClauseKeyword;
use crate::name_case::name_of_value;
use crate::parser::ahead::code_at;
use crate::parser::decls::body::Body;
use crate::parser::decls::bounds::{parse_bounds_of_others, refuse_bounds_of_function};
use crate::parser::decls::dispatch;
use crate::parser::decls::header::{Header, Lacks, skip_extra_closes};
use crate::parser::decls::heritage::refuse_heritage;
use crate::parser::decls::names::parse_new_name;
use crate::parser::decls::params::{ParamSite, parse_param_list, parse_type_param_list};
use crate::parser::decls::script_function::{
    UNTOLD, declared_at, header_of, params_to_write, promised, returned_type, skip_to,
};
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::typed_name::parse_type_and_name;
use crate::parser::decls::types::{NameAlone, parse_type_name, refuse_declaration_as_type};
use crate::parser::decls::{
    at_type_start, nameless, parse_name_ref, parse_return_type, parse_type_arg_list,
    parse_type_node, value_as_body,
};
use crate::parser::foreign::{
    Form, Takes, in_laros, parse_type_in_a_mistake, quote_line, report_type_after, type_at,
    whole_type_at, written_in,
};
use crate::parser::parts::{end_of_brackets, end_of_type};
use crate::parser::stmt::ends_line;
use crate::parser::type_scan::{LtBelow, TypeNames};
use crate::parser::{Missing, Parser, stmt};

/// A function from its `function`, read into the node open around it.
pub(crate) fn parse_function_decl_body(p: &mut Parser<'_>) {
    let mut header = Header::start(p);
    let head = parse_head(p, &mut header, Site::Function);
    parse_clauses(p, head.name, true);
    let lacks = head.name.map_or(Lacks::Brace, Lacks::FunctionBody);
    header.body(p, Body::Code, lacks);
}

/// What a function's header belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Site {
    Function,
    /// One in an `interface`, which takes no type parameters. So nothing is said of their bounds.
    Signature,
}

/// A function's header up to its clauses.
struct Head {
    name: Option<TextRange>,
    type_params: Option<TextRange>,
}

/// The return type, the name, the type parameters and the parameters.
fn parse_head(p: &mut Parser<'_>, header: &mut Header, site: Site) -> Head {
    let from = p.checkpoint();
    let start = p.nth_offset(0);
    let returns_nothing_yet = at_name_with_no_return_type(p);
    // `function (number a) { … }`, as JavaScript writes one with no name: that's the one error.
    let no_name_either = nameless::params_at(p, 0);
    let name = if refuse_declaration_as_type(p) {
        None
    } else if returns_nothing_yet || no_name_either {
        parse_new_name(p)
    } else {
        parse_type_and_name(p, Takes::AnyType, "function").map(|typed| typed.name)
    };
    let is_start_right = !returns_nothing_yet && !p.found_mistake_since(from);
    let from = p.checkpoint();
    let bounded = if at_type_params(p) {
        parse_type_param_list(p).filter(|_| site == Site::Function)
    } else {
        None
    };
    let type_params = p.span_since(from);
    let from = p.checkpoint();
    let open = p.nth_offset(0);
    let open = code_at(p, open);
    // The error for a bound writes all of the header, so nothing else in it has one.
    let writes_all = bounded.is_some()
        && name.is_some()
        && open.kind == SyntaxKind::L_PAREN
        && end_of_brackets(p, open.start).is_some();
    let params = if writes_all {
        ParamSite::FunctionWrittenOut
    } else {
        ParamSite::Function
    };
    header.part(parse_param_list(p, params, name));
    skip_extra_closes(p);
    if returns_nothing_yet && let Some(name) = name {
        parse_type_after_params(p, name);
        // `-> string`, a return type as other languages write it, is the same mistake.
        header.part(!p.at(SyntaxKind::MINUS));
    }
    if let (Some(bounded), Some(name)) = (bounded, name) {
        let is_right = !p.found_mistake_since(from);
        if writes_all && !is_right {
            p.repeat_errors_since(from);
            p.cover_since(from);
        }
        let in_other_order = returns_nothing_yet.then(|| declared_at(p, name)).flatten();
        let right = if let Some(function) = in_other_order {
            header_of(p, &function)
        } else {
            let start = &p.text()[start..usize::from(name.start())];
            let returned = if is_start_right { start.trim() } else { UNTOLD };
            let params = params_to_write(p, open, is_right);
            bounded.header(returned, &p.text()[name], &params)
        };
        refuse_bounds_of_function(p, &bounded, right);
    }
    Head { name, type_params }
}

/// Whether type parameters, `<T>`, stand at the cursor, after a declaration's name.
pub(super) fn at_type_params(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::LT) && !p.current_break_before()
}

/// Whether a function's name stands at the cursor, where its return type goes: with its `(` after
/// it, or its type parameters, which a lowercase name can't have as a type's arguments.
fn at_name_with_no_return_type(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && (p.nth(1) == SyntaxKind::L_PAREN
            || (p.nth(1) == SyntaxKind::LT
                && !p
                    .current_text()
                    .starts_with(|c: char| c.is_ascii_uppercase())))
}

/// The return type of the function `name`, which none stands before: after its parameters, as in
/// TypeScript, or nowhere.
fn parse_type_after_params(p: &mut Parser<'_>, name: TextRange) {
    let from = p.checkpoint();
    if p.at(SyntaxKind::COLON) && !p.current_break_before() {
        if parse_promise_after_params(p, name) {
            return;
        }
        let is_written_out = at_type_written_out(p);
        let err = p.start();
        p.bump(); // `:`
        err.complete(p, SyntaxKind::ERROR);
        if is_written_out || at_type_start(p) || p.at(SyntaxKind::KW_VOID) {
            let ty = if p.at(SyntaxKind::KW_VOID) {
                let void = p.current_range();
                parse_return_type(p);
                Some(in_laros(p, void))
            } else {
                parse_type_in_a_mistake(p)
            };
            if let (Some(whole), Some(ty)) = (p.span_since(from), ty) {
                let returned = if ty.is_told_by_value() && p.at(SyntaxKind::L_BRACE) {
                    returned_type(p, name)
                } else {
                    ty.text.clone()
                };
                let order = format!("function {returned} {}", name_of_value(&p.text()[name]));
                report_type_after(p, whole, &ty, order, Takes::AnyType);
            }
            return;
        }
    }
    let returned = returned_type(p, name);
    let example = format!("function {returned} {}()", name_of_value(&p.text()[name]));
    p.error_at(
        S103 {
            name: p.quote(name),
            what: NoteId::ReturnType,
            fix: written_in(NoteId::WriteItBeforeTheName, example),
        },
        name,
    );
}

/// Whether a type that starts like none of Laros's stands after the `:` at the cursor, and no body:
/// `: { id: string } {`, `: "a" | "b" {`.
fn at_type_written_out(p: &mut Parser<'_>) -> bool {
    let start = p.nth_offset(1);
    if end_of_type(p, start).next.kind == SyntaxKind::L_BRACE {
        return whole_type_at(p, 1, TypeNames::Any, LtBelow::TypeArgs)
            .is_some_and(|ty| p.nth(ty.end) == SyntaxKind::L_BRACE);
    }
    type_at(p, 1, TypeNames::Any)
        .is_some_and(|ty| ty.form == Form::TypeScript && ends_line(p, ty.end))
}

/// Reads the `: Promise<T>` at the cursor, if one stands there, as an error node, and returns whether
/// one did. In Laros the function `name` returns the `T`, so that's what its error says to write.
fn parse_promise_after_params(p: &mut Parser<'_>, name: TextRange) -> bool {
    let Some(ty) = type_at(p, 1, TypeNames::Any) else {
        return false;
    };
    let written = ty.range(p);
    if promised(&p.text()[written]).is_none() {
        return false;
    }
    let whole = p.current_range().cover(written);
    let returned = returned_type(p, name);
    skip_to(p, written.end().into());
    let order = format!("function {returned} {}", name_of_value(&p.text()[name]));
    let message = S104 {
        found: quote_line(p, whole),
        fix: written_in(NoteId::WriteType, order),
    };
    p.error_at(message, whole);
    true
}

/// A function an `interface` lists, from its `function`: its first line alone. `attributes` is where
/// the ones before it stand. The first part that it can't have is the one error: they're all the same
/// mistake.
pub(super) fn parse_signature(p: &mut Parser<'_>, attributes: Option<TextRange>) {
    let start = p.current_range().start();
    let mut header = Header::start(p);
    let head = parse_head(p, &mut header, Site::Signature);
    if let Some(attributes) = attributes {
        let taken_out = TextRange::new(attributes.start(), start);
        p.error_with_wider_fix(S101::AnythingElse {}, attributes, taken_out, "");
    } else if let Some(types) = head.type_params {
        p.error_at(S101::AnythingElse {}, types);
    }
    let end = p.last_token_range().map_or(start, TextRange::end);

    // None of what follows is the signature's, so later stages don't read it as such.
    let from = p.checkpoint();
    let err = p.start();
    parse_clauses(p, head.name, true);
    let clauses = p.span_since(from);
    let sign = p.current_range();
    let has_body = p.at(SyntaxKind::L_BRACE) || value_as_body::at_arrow(p);
    if has_body {
        let from = p.checkpoint();
        if p.at(SyntaxKind::L_BRACE) {
            stmt::parse_block(p);
        } else {
            value_as_body::parse_value_as_body(p, Body::Code, true);
        }
        // The error below stands for all the body holds.
        p.repeat_errors_since(from);
    }
    let body = p.span_since(from).filter(|_| has_body);
    err.complete_unless_empty(p, SyntaxKind::ERROR);
    if attributes.is_some() || head.type_params.is_some() {
        return;
    }
    if let Some(clauses) = clauses {
        let taken_out = TextRange::new(end, clauses.end());
        p.error_with_wider_fix(S101::AnythingElse {}, clauses, taken_out, "");
    } else if let Some(body) = body {
        p.error_with_wider_fix(S101::Body {}, sign, TextRange::new(end, body.end()), "");
    }
}

/// Parses each clause at the cursor, of the declaration called `declared`. Only a function `has_bounds`.
pub(super) fn parse_clauses(p: &mut Parser<'_>, declared: Option<TextRange>, has_bounds: bool) {
    while p.at(SyntaxKind::NAME)
        && let Some(keyword) = ClauseKeyword::from_text(p.current_text())
    {
        if keyword == ClauseKeyword::Where && !has_bounds && refuse_heritage(p, SyntaxKind::L_BRACE)
        {
            continue;
        }
        let m = p.start();
        let word = p.current_range();
        p.bump();
        match keyword {
            ClauseKeyword::Where => {
                if !parse_bounds_of_others(p, word, declared) {
                    parse_bounds(p);
                }
            }
            ClauseKeyword::Reports => {
                if !refuse_declaration_as_type(p) {
                    let _ = parse_type_node(p);
                }
            }
            ClauseKeyword::Requires | ClauseKeyword::Uses => parse_type_names(p),
        }
        m.complete(p, SyntaxKind::CLAUSE);
    }
}

/// `T is Comparable, U is Printable` of a `where`.
fn parse_bounds(p: &mut Parser<'_>) {
    loop {
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas();
        }
        if dispatch::at_declaration_for_type(p) {
            p.error_expected_here(Missing::Name);
            return;
        }
        parse_bounded_name(p);
        if skip_string_left_open(p) || !p.expect(SyntaxKind::KW_IS, "is") {
            return;
        }
        let _ = parse_type_name(p, NameAlone::TypeName);
        if !p.eat(SyntaxKind::COMMA) {
            return;
        }
    }
}

/// The type parameter a bound is on, by its name alone. Type arguments after it, as in `T<U> is
/// Eq`, are one error node with one error.
fn parse_bounded_name(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    parse_name_ref(p);
    if !at_type_params(p) {
        return;
    }
    let args = p.checkpoint();
    let err = p.start();
    parse_type_arg_list(p);
    err.complete(p, SyntaxKind::ERROR);
    if let Some(args) = p.span_since(args)
        && !p.found_mistake_since(from)
    {
        p.error_with_fix(S112 {}, args, "");
    }
}

/// `Catalog, Session?`: the types of a `requires` or a `uses`, each by its name alone.
fn parse_type_names(p: &mut Parser<'_>) {
    loop {
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas();
        }
        let name = parse_type_name(p, NameAlone::TypeName);
        if let Some(name) = name
            && p.at(SyntaxKind::QUESTION)
        {
            let nullable = name.precede(p);
            p.bump();
            nullable.complete(p, SyntaxKind::NULLABLE_TYPE);
        }
        if !p.eat(SyntaxKind::COMMA) {
            return;
        }
    }
}
