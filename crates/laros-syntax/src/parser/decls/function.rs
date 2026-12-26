//! Functions, with a body or, in an `interface`, without one, and the clauses a function, a
//! component, a page and a layout take.

use laros_base::TextRange;
use laros_diagnostics::messages::{S101, S112};

use crate::SyntaxKind;
use crate::ast::ClauseKeyword;
use crate::parser::decls::body::Body;
use crate::parser::decls::bounds::refuse_limits_of_function;
use crate::parser::decls::dispatch;
use crate::parser::decls::header::{Header, Lacks, skip_extra_closes};
use crate::parser::decls::heritage::refuse_heritage;
use crate::parser::decls::names::parse_new_name;
use crate::parser::decls::params::{ParamSite, parse_param_list, parse_type_param_list};
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::typed_name::parse_type_and_name;
use crate::parser::decls::types::{NameAlone, parse_type_name, refuse_declaration_as_type};
use crate::parser::decls::{
    nameless, parse_name_ref, parse_return_type, parse_type_arg_list, parse_type_node,
    value_as_body,
};
use crate::parser::foreign::{
    ReturnType, Takes, join_type_errors_of_function, parse_type_in_a_mistake,
    report_no_return_type, report_return_type_behind, tokens_range, whole_type_at,
};
use crate::parser::type_scan::{LtBelow, TypeNames};
use crate::parser::{Missing, Parser, stmt};

/// A function from its `function`, read into the node open around it.
pub(crate) fn parse_function_decl_body(p: &mut Parser<'_>) {
    let header = Header::start(p);
    parse_function_after(p, header);
}

/// A function whose `header` started before the cursor, from its return type on.
pub(crate) fn parse_function_after(p: &mut Parser<'_>, mut header: Header) {
    let head = parse_head(p, &mut header, Site::Function);
    parse_clauses(p, true);
    let lacks = head.name.map_or(Lacks::Brace, Lacks::FunctionBody);
    p.last_body_returned = None;
    header.body(p, Body::Code, lacks);
    if let Some(name) = head.lacks_type {
        let gives_a_value = p.last_body_returned;
        report_no_return_type(p, name, gives_a_value);
    }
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
    /// Its name, where it doesn't say what it gives back and no error says that yet.
    lacks_type: Option<TextRange>,
}

/// The return type, the name, the type parameters and the parameters.
fn parse_head(p: &mut Parser<'_>, header: &mut Header, site: Site) -> Head {
    let from = p.checkpoint();
    let has_no_type_in_front = at_name_with_no_return_type(p);
    // `function (number a) { … }`, as JavaScript writes one with no name: that's the one error.
    let no_name_either = nameless::params_at(p, 0);
    let name = if refuse_declaration_as_type(p) {
        None
    } else if has_no_type_in_front || no_name_either {
        parse_new_name(p)
    } else {
        parse_type_and_name(p, Takes::AnyType, "function").map(|typed| typed.name)
    };
    let before_types = p.checkpoint();
    let limited = if at_type_params(p) {
        parse_type_param_list(p).filter(|_| site == Site::Function)
    } else {
        None
    };
    let type_params = p.span_since(before_types);
    let is_closed = parse_param_list(p, ParamSite::Function, name);
    header.part(is_closed);
    skip_extra_closes(p);
    if let Some(limited) = limited {
        refuse_limits_of_function(p, &limited, is_closed);
    }
    let lacks_type = name.filter(|&name| {
        let returned = if has_no_type_in_front {
            parse_type_after_params(p, name)
        } else {
            ReturnType::InFront
        };
        join_type_errors_of_function(p, from, name, returned)
    });
    if header.is_said {
        p.repeat_errors_since(from);
    }
    Head {
        name,
        type_params,
        lacks_type: lacks_type.filter(|_| !header.is_said),
    }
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

/// Reads the type that the function called `name` gives back, where it stands after the parameters: behind a
/// `:` as in TypeScript, or a `->` as in Rust and Python. Returns whether one does.
fn parse_type_after_params(p: &mut Parser<'_>, name: TextRange) -> ReturnType {
    let at_arrow =
        p.at(SyntaxKind::MINUS) && p.nth(1) == SyntaxKind::GT && p.nth_is_contiguous_with_prev(1);
    let sign = 1 + usize::from(at_arrow);
    // Python's body stands below its `:`.
    if !(at_arrow || p.at(SyntaxKind::COLON))
        || p.current_break_before()
        || p.nth_break_before(sign)
    {
        return ReturnType::Nowhere;
    }
    let Some(ty) = whole_type_at(p, sign, TypeNames::Any, LtBelow::TypeArgs) else {
        return ReturnType::Nowhere;
    };
    let written = tokens_range(p, 0, sign);
    report_return_type_behind(p, name, written, ty);
    let err = p.start();
    for _ in 0..sign {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
    if p.at(SyntaxKind::KW_VOID) {
        parse_return_type(p);
    } else {
        parse_type_in_a_mistake(p);
    }
    ReturnType::Behind
}

/// A function an `interface` lists, whose `header` started before the cursor, from its return type on: its
/// first line alone. `attributes` is where the ones before it stand. The first part that it can't have is
/// the one error: they're all the same mistake.
pub(super) fn parse_signature(
    p: &mut Parser<'_>,
    mut header: Header,
    attributes: Option<TextRange>,
) {
    let start = header.word.start();
    let head = parse_head(p, &mut header, Site::Signature);
    if let Some(name) = head.lacks_type {
        report_no_return_type(p, name, None);
    }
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
    parse_clauses(p, true);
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

/// Parses each clause at the cursor, after a declaration's parameters. Only a function `has_bounds`.
pub(super) fn parse_clauses(p: &mut Parser<'_>, has_bounds: bool) {
    while p.at(SyntaxKind::NAME)
        && let Some(keyword) = ClauseKeyword::from_text(p.current_text())
    {
        if keyword == ClauseKeyword::Where && !has_bounds && refuse_heritage(p, SyntaxKind::L_BRACE)
        {
            continue;
        }
        let m = p.start();
        p.bump();
        match keyword {
            ClauseKeyword::Where => parse_bounds(p),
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
