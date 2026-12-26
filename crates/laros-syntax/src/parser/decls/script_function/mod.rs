//! A function kept in a constant, as JavaScript and TypeScript write one: `const add = (a: number, b: number)
//! => a + b` (Language specification → Declarations → The order of parts).
//!
//! It has one error, at the word before its name, and its header has none of its own: not a type that's
//! missing or stands after its name. **It's read as the function it is**, so its name is declared and its
//! body is read as ever.
//!
//! The parts of a function are read ahead here for the other forms of these languages too.

mod ahead;

use laros_diagnostics::messages::S196;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::params::{ParamSite, parse_param_list, parse_type_param_list};
use crate::parser::decls::parse_name_def;
use crate::parser::decls::value_as_body::at_no_value;
use crate::parser::stmt::{self, StmtList};

pub(crate) use self::ahead::{ScriptFunction, constant_function_at, params_after};
pub(super) use self::ahead::{after_type_params, declared_at};

/// Reads the constant at the cursor, whose value is `function`, as the function it's meant to be,
/// into the node open around it, with one error at its `const`.
pub(crate) fn parse_constant_function(p: &mut Parser<'_>, function: ScriptFunction) {
    p.error_here(S196::FunctionInAVariable {});
    let from = p.checkpoint();
    parse_header(p, function);
    p.repeat_errors_since(from);
    if let Some(header) = p.span_since(from) {
        p.cover(header);
    }
    parse_body(p);
}

fn parse_header(p: &mut Parser<'_>, function: ScriptFunction) {
    skip_to(p, function.name.start().into());
    parse_name_def(p);
    skip_to(p, function.params);
    if p.at(SyntaxKind::LT) {
        let _ = parse_type_param_list(p);
    }
    if p.at(SyntaxKind::NAME) {
        let list = p.start();
        let param = p.start();
        parse_name_def(p);
        param.complete(p, SyntaxKind::PARAM);
        list.complete(p, SyntaxKind::PARAM_LIST);
    } else if p.at(SyntaxKind::L_PAREN) {
        parse_param_list(p, ParamSite::Function, None);
    }
    skip_to(p, function.body.start);
}

/// Reads the body at the cursor: a block, or the one statement of it that a value is, if
/// it isn't missing.
fn parse_body(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::L_BRACE) {
        stmt::parse_block(p);
        return;
    }
    if at_no_value(p) {
        return;
    }
    let block = p.start();
    laros_base::maybe_grow(|| stmt::in_function(p, |p| stmt::parse_stmt(p, StmtList::Code)));
    block.complete_unless_empty(p, SyntaxKind::BLOCK);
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
