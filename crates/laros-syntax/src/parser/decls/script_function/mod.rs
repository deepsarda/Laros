//! A function kept in a constant, as JavaScript and TypeScript write one: `const add = (a: number, b: number)
//! => a + b` (Language specification → Declarations → The order of parts).
//!
//! It has one error, at the word before its name, and its header has none of its own: not a type that's
//! missing or stands after its name. **It's read as the function it is**, so its name is declared and its
//! body is read as ever.
//!
//! The parts of a function, of its type parameters and of fields in parentheses are read ahead here for the
//! other forms of these languages too.

mod ahead;
mod type_params;

use laros_diagnostics::messages::S196;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::at_declaration;
use crate::parser::decls::params::{ParamSite, parse_param_list, parse_type_param_list};
use crate::parser::decls::parse_name_def;
use crate::parser::parts::end_of_part;
use crate::parser::stmt::{self, StmtList};

pub(crate) use self::ahead::{ScriptFunction, constant_function_at, kept_function_at};
pub(super) use self::ahead::{declared_at, end_of_function};
pub(super) use self::type_params::{TypeParams, after_type_params, type_params_at, type_params_of};
pub(crate) use self::type_params::{end_of_type_params, opens_params_after};

/// What an advice writes for a type that nothing tells.
pub(crate) const UNTOLD: &str = "…";

/// Reads the constant at the cursor, whose value is `function`, as the function it's meant to be,
/// into the node open around it, with one error at its `const`.
pub(crate) fn parse_constant_function(p: &mut Parser<'_>, function: ScriptFunction) {
    p.error_here(S196::FunctionInAVariable {});
    let from = p.checkpoint();
    parse_header(p, &function);
    p.repeat_errors_since(from);
    if let Some(header) = p.span_since(from) {
        p.cover(header);
    }
    if function.body.is_some() {
        parse_body(p);
    }
}

fn parse_header(p: &mut Parser<'_>, function: &ScriptFunction) {
    skip_to(p, function.name.start().into());
    parse_name_def(p);
    if let Some(open) = function.type_params {
        skip_to(p, open.start);
        let _ = parse_type_param_list(p);
    }
    skip_to(p, function.params.start);
    if function.params.kind != SyntaxKind::L_PAREN {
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
    if at_statement_below(p) {
        return;
    }
    let block = p.start();
    laros_base::maybe_grow(|| stmt::in_function(p, |p| stmt::parse_stmt(p, StmtList::Code)));
    block.complete_unless_empty(p, SyntaxKind::BLOCK);
}

/// Whether the cursor starts a line as only a statement or a declaration does, so it's no
/// function's value.
pub(super) fn at_statement_below(p: &mut Parser<'_>) -> bool {
    p.current_break_before()
        && !stmt::at_assignment(p)
        && (at_declaration(p) || stmt::starts_statement_only(p))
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
pub(crate) fn skip_to(p: &mut Parser<'_>, at: usize) {
    let err = p.start();
    bump_to(p, at);
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}

/// Takes what stands before byte `at` into the node open around it, an error node.
pub(super) fn bump_to(p: &mut Parser<'_>, at: usize) {
    while !p.at(SyntaxKind::EOF) && p.nth_offset(0) < at {
        p.bump_unit();
    }
}
