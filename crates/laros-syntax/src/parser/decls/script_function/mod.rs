//! A function as JavaScript and TypeScript write one: its types stand after its names, or are left
//! out, and it may be a lambda kept in a constant (Language specification → Declarations → The order
//! of parts).
//!
//! ```text
//! async function load(id: string): Promise<string> { … }
//! const add = (a: number, b: number) => a + b
//! ```
//!
//! Its one error says what to write for its first word, and writes out [its header](header_of) in
//! Laros. So nothing that the header says is another error: not a type that's missing or stands
//! after its name.

mod ahead;
mod params;
mod returned;
mod value;

use laros_base::TextRange;
use laros_diagnostics::NoteId;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::name_case::right_name;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::decls::at_declaration;
use crate::parser::decls::params::{ParamSite, parse_param_list, parse_type_param_list};
use crate::parser::decls::parse_name_def;
use crate::parser::foreign::report_word_as;
use crate::parser::parts::{end_of_brackets, end_of_part, end_of_type};
use crate::parser::stmt::{self, StmtList};

use self::params::Params;
use self::returned::returned_by;

pub(crate) use self::ahead::{ScriptFunction, constant_function_at};
pub(super) use self::ahead::{declared_at, end_of_function, type_params_of};
pub(super) use self::returned::promised;
pub(crate) use self::returned::{return_type_in_laros, type_given_by};
pub(crate) use self::value::{ValueType, type_shown_by};

/// What an advice writes for a type that nothing tells.
pub(crate) const UNTOLD: &str = "…";

/// The header of `function` in Laros, through its parameters: `function number add(number a, number
/// b)`. A type that nothing tells is a `…`.
fn header_of(p: &mut Parser<'_>, function: &ScriptFunction) -> String {
    let Signature { params, returned } = signature_of(p, function);
    let written = &p.text()[function.name];
    // One with a capital has an error of its own, which renames it.
    let name = right_name(written, false).unwrap_or_else(|| written.to_owned());
    let type_params = type_params_of(p, function);
    format!("function {returned} {name}{type_params}({})", params.text())
}

/// [`header_of`] the function called `name`, with no parameters where they aren't closed.
pub(super) fn header_after_name(p: &mut Parser<'_>, name: TextRange) -> String {
    match declared_at(p, name) {
        Some(function) => header_of(p, &function),
        None => format!("function void {}()", &p.text()[name]),
    }
}

/// The type to write for what the function called `name` returns.
pub(super) fn returned_type(p: &mut Parser<'_>, name: TextRange) -> String {
    match declared_at(p, name) {
        Some(function) => signature_of(p, &function).returned,
        None => "void".to_owned(),
    }
}

/// What a function takes and returns, in Laros.
struct Signature {
    params: Params,
    returned: String,
}

fn signature_of(p: &mut Parser<'_>, function: &ScriptFunction) -> Signature {
    let mut params = Params::at(p, function.params);
    let mut returns = function.returns;
    if let Some(ty) = function.constant_type {
        let (types, returned) = function_type_at(p, ty).unwrap_or_default();
        params = params.with_types_of(types);
        returns = returns.or(returned);
    }
    let returned = match (returns, function.body) {
        (Some(ty), _) => {
            return_type_in_laros(p, &p.text()[ty]).unwrap_or_else(|| UNTOLD.to_owned())
        }
        (None, Some(body)) => returned_by(p, body, &params),
        (None, None) => "void".to_owned(),
    };
    Signature { params, returned }
}

/// The parameters of the function type at byte `at`, `(a: number) => number`, and where the type
/// that it returns stands.
fn function_type_at(p: &mut Parser<'_>, at: usize) -> Option<(Params, Option<TextRange>)> {
    let open = code_at(p, at);
    if open.kind != SyntaxKind::L_PAREN {
        return None;
    }
    let close = end_of_brackets(p, open.start)?;
    let arrow = code_at(p, close);
    if arrow.kind != SyntaxKind::FAT_ARROW {
        return None;
    }
    let start = code_at(p, arrow.end).start;
    let end = end_of_type(p, start)?.last;
    Some((Params::at(p, open), Some(range_usize(start, end))))
}

/// Reads the constant at the cursor, whose value is `function`, as the function it's meant to be,
/// into the node open around it, with one error over its header.
pub(crate) fn parse_constant_function(p: &mut Parser<'_>, function: ScriptFunction) {
    let word = p.current_range();
    let written = p.quote(word);
    let example = format!("{} {{ … }}", header_of(p, &function));
    let from = p.checkpoint();
    let ctx = p.ctx().quiet();
    p.with_ctx(ctx, |p| parse_header(p, &function));
    if let Some(header) = p.span_since(from) {
        p.cover(header);
        report_word_as(p, header, written, NoteId::AFunction, example);
    }
    if function.body.is_some() {
        parse_body(p);
    }
    if let Some(end) = function.callback_end {
        skip_to(p, end); // what the function reads, which Laros sees itself
    }
}

fn parse_header(p: &mut Parser<'_>, function: &ScriptFunction) {
    skip_to(p, function.name.start().into());
    parse_name_def(p);
    if let Some(open) = function.type_params {
        skip_to(p, open.start);
        parse_type_param_list(p);
    }
    skip_to(p, function.params.start);
    if function.params.kind == SyntaxKind::NAME {
        parse_names_alone(p, function.params.end);
    } else {
        parse_param_list(p, ParamSite::Function, None);
    }
    skip_to(p, function.header_end);
}

/// Reads the body at the cursor: a block, or the one statement of it that a value is. On a line
/// below, what only a statement starts like is the next one, and the body is missing.
fn parse_body(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::L_BRACE) {
        stmt::parse_block(p);
        return;
    }
    let is_next = p.current_break_before()
        && !stmt::at_assignment(p)
        && (at_declaration(p) || stmt::starts_statement_only(p));
    if is_next {
        return;
    }
    let block = p.start();
    laros_base::maybe_grow(|| stmt::parse_stmt(p, StmtList::Code));
    block.complete_unless_empty(p, SyntaxKind::BLOCK);
}

/// Reads the parameters up to byte `end`, each a name with its type after it, as `props: Props`: the
/// type is an error node, so nothing is said of one that Laros doesn't have.
pub(super) fn parse_names_alone(p: &mut Parser<'_>, end: usize) {
    let list = p.start();
    let close = if p.eat(SyntaxKind::L_PAREN) {
        end - ")".len()
    } else {
        end
    };
    while !p.at(SyntaxKind::EOF) && p.nth_offset(0) < close {
        let at = p.nth_offset(0);
        let next = end_of_part(p, at).next.start.min(close);
        let param = p.start();
        if p.at(SyntaxKind::NAME) {
            parse_name_def(p);
        }
        skip_to(p, next);
        param.complete_unless_empty(p, SyntaxKind::PARAM);
        if !p.eat(SyntaxKind::COMMA) {
            skip_to(p, close);
        }
    }
    p.eat(SyntaxKind::R_PAREN);
    list.complete(p, SyntaxKind::PARAM_LIST);
}

/// Takes what stands before byte `at` as one error node.
pub(super) fn skip_to(p: &mut Parser<'_>, at: usize) {
    let err = p.start();
    while !p.at(SyntaxKind::EOF) && p.nth_offset(0) < at {
        p.bump_unit();
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}
