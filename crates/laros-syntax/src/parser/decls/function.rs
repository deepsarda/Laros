//! Functions, with a body or, in an `interface`, without one, and the clauses a function, a
//! component, a page and a layout take.

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::ast::ClauseKeyword;
use crate::parser::ahead::code_at;
use crate::parser::decls::body::Body;
use crate::parser::decls::bounds::{parse_bounds_of_others, refuse_bounds_of_function};
use crate::parser::decls::dispatch;
use crate::parser::decls::foreign_words::{
    is_start_written, refuse_async_after_function, type_and_name_at,
};
use crate::parser::decls::header::{Header, Lacks, skip_extra_closes};
use crate::parser::decls::lists::skip_extra_commas;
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
use crate::parser::{Parser, note, stmt};

/// A function from its `function`, read into the node open around it.
pub(crate) fn parse_function_decl_body(p: &mut Parser<'_>) {
    let is_written = is_start_written(p);
    let mut header = Header::start(p);
    let head = parse_head(p, &mut header, is_written, Site::Function);
    parse_clauses(p, head.name);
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

/// What the error for a word before a function's return type and name, `async`, writes out of its
/// header: whatever that is, it has no error of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Written {
    Nothing,
    /// The return type and the name.
    Start,
    /// All of it, which is written as in TypeScript.
    Header,
}

impl Written {
    /// What such an error writes of the header at the cursor. It writes nothing of the lines below
    /// the `function`.
    fn at_cursor(p: &mut Parser<'_>) -> Self {
        if p.current_break_before() {
            Self::Nothing
        } else if at_name_with_no_return_type(p) {
            let name = p.current_range();
            match declared_at(p, name) {
                Some(_) => Self::Header,
                None => Self::Start,
            }
        } else if type_and_name_at(p, 0).is_some() {
            Self::Start
        } else {
            Self::Nothing
        }
    }
}

/// Reads with `read`, which reports nothing where it's `said` already.
fn read_unless_said<R>(
    p: &mut Parser<'_>,
    said: bool,
    read: impl FnOnce(&mut Parser<'_>) -> R,
) -> R {
    let ctx = if said { p.ctx().quiet() } else { p.ctx() };
    p.with_ctx(ctx, read)
}

/// The return type, the name, the type parameters and the parameters. `is_written` when the error
/// for a word before the `function` writes how it starts.
fn parse_head(p: &mut Parser<'_>, header: &mut Header, is_written: bool, site: Site) -> Head {
    let is_written = refuse_async_after_function(p) || is_written;
    let written = if is_written {
        Written::at_cursor(p)
    } else {
        Written::Nothing
    };
    let from = p.checkpoint();
    let head = read_unless_said(p, written == Written::Header, |p| {
        parse_parts_of_head(p, header, written, site)
    });
    if written == Written::Header
        && let Some(range) = p.span_since(from)
    {
        p.cover(range);
    }
    head
}

fn parse_parts_of_head(
    p: &mut Parser<'_>,
    header: &mut Header,
    written: Written,
    site: Site,
) -> Head {
    let is_start_said = written != Written::Nothing;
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
        let typed = read_unless_said(p, is_start_said, |p| parse_type_and_name(p, Takes::AnyType));
        typed.map(|typed| typed.name)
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
    let params = if writes_all || written == Written::Header {
        ParamSite::FunctionWrittenOut
    } else {
        ParamSite::Function
    };
    read_unless_said(p, writes_all, |p| {
        header.part(parse_param_list(p, params, name));
        skip_extra_closes(p);
        if returns_nothing_yet && let Some(name) = name {
            read_unless_said(p, is_start_said, |p| parse_type_after_params(p, name));
            // `-> string`, a return type as other languages write it, is the same mistake.
            header.part(!p.at(SyntaxKind::MINUS));
        }
    });
    if let (Some(bounded), Some(name)) = (bounded, name) {
        let is_right = !p.found_mistake_since(from);
        if writes_all && !is_right {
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
                let order = format!("function {returned} {}", &p.text()[name]);
                report_type_after(p, whole, &ty, order, Takes::AnyType);
            }
            return;
        }
    }
    let returned = returned_type(p, name);
    let example = format!("function {returned} {}()", &p.text()[name]);
    p.error_at(
        Code::S103,
        name,
        [
            p.quote(name),
            note(NoteId::ReturnType),
            written_in(NoteId::WriteItBeforeTheName, example),
        ],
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
    let order = format!("function {returned} {}", &p.text()[name]);
    let args = [quote_line(p, whole), written_in(NoteId::WriteType, order)];
    p.error_at(Code::S104, whole, args);
    true
}

/// A function an `interface` lists, from its `function`: a signature alone. `attributes` is where
/// the ones before it stand. The first part a signature can't have is the one error: they're all
/// the same mistake.
pub(super) fn parse_signature(p: &mut Parser<'_>, attributes: Option<TextRange>) {
    let is_written = is_start_written(p);
    let mut header = Header::start(p);
    let head = parse_head(p, &mut header, is_written, Site::Signature);
    let mut refused = attributes.map(|range| (range, NoteId::AnAttribute));
    refused = refused.or(head
        .type_params
        .map(|range| (range, NoteId::TypeParameters)));

    let from = p.checkpoint();
    let err = p.start();
    parse_clauses(p, head.name);
    refused = refused.or(p.span_since(from).map(|range| (range, NoteId::AClause)));
    let in_braces = p.at(SyntaxKind::L_BRACE);
    if in_braces || value_as_body::at_arrow(p) {
        refused = refused.or(Some((p.current_range(), NoteId::ABody)));
        let from = p.checkpoint();
        // `refused` is set, so its error below stands for all the body holds.
        let ctx = p.ctx().quiet();
        p.with_ctx(ctx, |p| {
            if in_braces {
                stmt::parse_block(p);
            } else {
                value_as_body::parse_value_as_body(p, Body::Code, true);
            }
        });
        if let Some(body) = p.span_since(from) {
            p.cover(body);
        }
    }
    // None of it is the signature's, so later stages don't read it as such.
    err.complete_unless_empty(p, SyntaxKind::ERROR);
    if let Some((range, what)) = refused {
        p.error_at(Code::S101, range, [note(what)]);
    }
}

/// Parses each clause at the cursor, of the declaration called `declared`.
pub(super) fn parse_clauses(p: &mut Parser<'_>, declared: Option<TextRange>) {
    while p.at(SyntaxKind::NAME)
        && let Some(keyword) = ClauseKeyword::from_text(p.current_text())
    {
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
            skip_extra_commas(p, NoteId::ATypeParameter);
        }
        if dispatch::at_declaration_for_type(p) {
            p.error_expected_here(note(NoteId::AName));
            return;
        }
        parse_bounded_name(p);
        if skip_string_left_open(p) || !p.expect(SyntaxKind::KW_IS, "is") {
            return;
        }
        let _ = parse_type_node(p);
        if !p.eat(SyntaxKind::COMMA) {
            return;
        }
    }
}

/// The type parameter a bound is on, by its name alone. Type arguments after it, as in `T<U> is
/// Eq`, are one error node with one error.
fn parse_bounded_name(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    let name = p.current_range();
    parse_name_ref(p);
    if !at_type_params(p) {
        return;
    }
    let args = p.checkpoint();
    let err = p.start();
    parse_type_arg_list(p, None);
    err.complete(p, SyntaxKind::ERROR);
    if let Some(args) = p.span_since(args)
        && !p.found_mistake_since(from)
    {
        p.error_at(Code::S112, args, [p.quote(args), p.quote(name)]);
    }
}

/// `Catalog, Session?`: the types of a `requires` or a `uses`, each by its name alone.
fn parse_type_names(p: &mut Parser<'_>) {
    loop {
        if p.at(SyntaxKind::COMMA) {
            skip_extra_commas(p, NoteId::AType);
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
