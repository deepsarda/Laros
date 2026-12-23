//! Functions, with a body or, in an `interface`, without one, and the clauses a function, a
//! component, a page and a layout take.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::ast::ClauseKeyword;
use crate::parser::decls::body::Body;
use crate::parser::decls::dispatch;
use crate::parser::decls::foreign_words::refuse_async_after_function;
use crate::parser::decls::header::{Header, Lacks, skip_extra_closes};
use crate::parser::decls::lists::skip_extra_commas;
use crate::parser::decls::names::parse_new_name;
use crate::parser::decls::params::{ParamSite, parse_param_list, parse_type_param_list};
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::typed_name::{parse_type_and_name, report_type_after};
use crate::parser::decls::types::{
    NameAlone, parse_type_in_a_mistake, parse_type_name, refuse_declaration_as_type,
};
use crate::parser::decls::{
    at_type_start, nameless, parse_name_ref, parse_return_type, parse_type_arg_list,
    parse_type_node,
};
use crate::parser::{Parser, note, stmt};

/// A function from its `function`, read into the node open around it.
pub(crate) fn parse_function_decl_body(p: &mut Parser<'_>) {
    let mut header = Header::start(p);
    let head = parse_head(p, &mut header);
    parse_clauses(p);
    let lacks = head.name.map_or(Lacks::Brace, Lacks::FunctionBody);
    header.body(p, Body::Code, lacks);
}

/// A function's header up to its clauses.
struct Head {
    name: Option<TextRange>,
    type_params: Option<TextRange>,
}

/// The return type, the name, the type parameters and the parameters.
fn parse_head(p: &mut Parser<'_>, header: &mut Header) -> Head {
    refuse_async_after_function(p);
    let returns_nothing_yet = at_name_with_no_return_type(p);
    // `function (number a) { … }`, as JavaScript writes one with no name: that's the one error.
    let no_name_either = nameless::params_at(p, 0);
    let name = if refuse_declaration_as_type(p) {
        None
    } else if returns_nothing_yet || no_name_either {
        parse_new_name(p)
    } else {
        parse_type_and_name(p, false).map(|typed| typed.name)
    };
    let type_params = at_type_params(p).then(|| {
        let from = p.checkpoint();
        parse_type_param_list(p);
        p.span_since(from)
    });
    header.part(parse_param_list(p, ParamSite::Function, name));
    skip_extra_closes(p);
    if returns_nothing_yet && let Some(name) = name {
        parse_type_after_params(p, name);
        // `-> string`, a return type as other languages write it, is the same mistake.
        header.part(!p.at(SyntaxKind::MINUS));
    }
    Head {
        name,
        type_params: type_params.flatten(),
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

/// The return type of the function `name`, which none stands before: after its parameters, as in
/// TypeScript, or nowhere.
fn parse_type_after_params(p: &mut Parser<'_>, name: TextRange) {
    let from = p.checkpoint();
    if p.at(SyntaxKind::COLON) && !p.current_break_before() {
        let err = p.start();
        p.bump(); // `:`
        err.complete(p, SyntaxKind::ERROR);
        if at_type_start(p) || p.at(SyntaxKind::KW_VOID) {
            let ty = p.checkpoint();
            let laros = if p.at(SyntaxKind::KW_VOID) {
                parse_return_type(p);
                None
            } else {
                parse_type_in_a_mistake(p)
            };
            if let (Some(whole), Some(ty)) = (p.span_since(from), p.span_since(ty))
                && !p.found_mistake_since(from)
            {
                let text = p.text();
                let ty = laros.as_deref().unwrap_or(&text[ty]);
                let order = format!("function {ty} {}", &text[name]);
                report_type_after(p, whole, order);
            }
            return;
        }
    }
    let example = format!("function void {}()", &p.text()[name]);
    p.error_at(
        Code::S103,
        name,
        [
            p.quote(name),
            note(NoteId::ReturnType),
            Arg::Text(example.into()),
        ],
    );
}

/// A function an `interface` lists, from its `function`: a signature alone. `attributes` is where
/// the ones before it stand. The first part a signature can't have is the one error: they're all
/// the same mistake.
pub(super) fn parse_signature(p: &mut Parser<'_>, attributes: Option<TextRange>) {
    let mut header = Header::start(p);
    let head = parse_head(p, &mut header);
    let mut refused = attributes.map(|range| (range, NoteId::AnAttribute));
    refused = refused.or(head
        .type_params
        .map(|range| (range, NoteId::TypeParameters)));

    let from = p.checkpoint();
    let err = p.start();
    parse_clauses(p);
    refused = refused.or(p.span_since(from).map(|range| (range, NoteId::AClause)));
    if p.at(SyntaxKind::L_BRACE) {
        refused = refused.or(Some((p.current_range(), NoteId::ABody)));
        let from = p.checkpoint();
        // `refused` is set, so its error below stands for all the body holds.
        let ctx = p.ctx().quiet();
        p.with_ctx(ctx, stmt::parse_block);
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

/// Parses each clause at the cursor.
pub(super) fn parse_clauses(p: &mut Parser<'_>) {
    while p.at(SyntaxKind::NAME)
        && let Some(keyword) = ClauseKeyword::from_text(p.current_text())
    {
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
