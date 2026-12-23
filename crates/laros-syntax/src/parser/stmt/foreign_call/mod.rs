//! A value declared with what a function of React's or of Node's gives: `const [count, setCount] =
//! useState(0)`, `const box = useRef(null)`, `const fs = require("fs")` (Language specification →
//! Declarations → The order of parts; API reference → 3.10 JavaScript globals and what replaces
//! them).
//!
//! Laros has another form for each of them, so the declaration and the call are one mistake with
//! one error, which writes that form out. Where the code doesn't tell all of it, the error says in
//! words what Laros has for the function.

mod advice;
mod require;
mod state;

use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::parse_expr;
use crate::parser::foreign::{NamedCall, at_foreign_null, call_at, is_declaring_word};
use crate::parser::parts::{self, Names, after_type, opens_at};
use crate::parser::stmt::foreign_call::advice::{Advice, advice_for};
use crate::parser::{ListItemEnd, Nest, Parser, decls};

/// A function whose value a declaration of another form stands for in Laros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Function {
    UseState,
    UseReducer,
    UseRef,
    UseMemo,
    UseCallback,
    UseContext,
    CreateContext,
    Require,
}

impl Function {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "useState" => Self::UseState,
            "useReducer" => Self::UseReducer,
            "useRef" => Self::UseRef,
            "useMemo" => Self::UseMemo,
            "useCallback" => Self::UseCallback,
            "useContext" => Self::UseContext,
            "createContext" => Self::CreateContext,
            "require" => Self::Require,
            _ => return None,
        })
    }
}

/// What the declaration names.
#[derive(Debug, Clone, Copy)]
enum Declared<'a> {
    One {
        name: &'a str,
        /// The type after it, as TypeScript writes one.
        ty: Option<&'a str>,
    },
    /// The parts of the value, in the brackets that open at this byte.
    Parts(usize),
}

/// A declaration with such a value, read ahead of the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) struct ForeignCall<'a> {
    function: Function,
    declared: Declared<'a>,
    call: NamedCall,
}

/// The declaration at the cursor whose value is a call of such a function, if one stands there.
pub(super) fn foreign_call_at<'a>(p: &mut Parser<'a>) -> Option<ForeignCall<'a>> {
    if !is_declaring_word(p, 0) {
        return None;
    }
    let first = p.nth_range(1);
    let (declared, value) = if opens_at(p, 1) {
        let parts = Declared::Parts(first.start().into());
        (parts, parts::value_after(p, 1)?)
    } else if p.nth(1) == SyntaxKind::NAME {
        let mut after = code_at(p, first.end().into());
        let mut ty = None;
        if after.kind == SyntaxKind::COLON {
            let start = after.end;
            after = after_type(p, start)?;
            ty = Some(p.text()[start..after.start].trim());
        }
        if after.kind != SyntaxKind::EQ {
            return None;
        }
        let name = &p.text()[first];
        (Declared::One { name, ty }, after.end)
    } else {
        return None;
    };
    let call = call_at(p, value)?;
    let function = Function::named(&p.text()[call.name])?;
    // Node's `require("http").createServer()` goes on with what the module has.
    (call.is_last || function == Function::Require).then_some(ForeignCall {
        function,
        declared,
        call,
    })
}

/// Reads the [declaration at the cursor](foreign_call_at) into the error node open around it. Its
/// names are declared. The function is no name to look up, since the one error is about it, and
/// what it's given is read as any value.
pub(super) fn parse_foreign_call<'a>(p: &mut Parser<'a>, declaration: ForeignCall<'a>) {
    let Advice {
        at,
        instead,
        copied,
    } = advice_for(p, &declaration);
    p.error_at(Code::S156, at, [p.quote(at), instead]);
    p.bump(); // `const`
    match declaration.declared {
        Declared::Parts(_) => {
            parts::parse_parts(p, Names::Values);
            parts::skip_type(p);
        }
        Declared::One { .. } => {
            let value = p.start();
            decls::parse_name_def(p);
            let ty = p.start();
            parts::skip_type(p);
            ty.complete_unless_empty(p, SyntaxKind::ERROR);
            value.complete(p, SyntaxKind::VALUE_DECL);
        }
    }
    let open = declaration.call.open.start;
    while !p.at(SyntaxKind::EOF) && p.nth_offset(0) < open {
        p.bump_unit(); // the `=`, the function's name and its type arguments
    }
    if p.at(SyntaxKind::L_PAREN) {
        parse_arguments(p);
    }
    if let Some(value) = copied {
        p.cover(value);
    }
    if !declaration.call.is_last {
        p.skip_rest_of_line();
    }
}

/// Reads the `(…)` at the cursor, each argument straight into the node open around it.
fn parse_arguments(p: &mut Parser<'_>) {
    let _ = p.nested(Nest::Paren, |p| {
        p.bump(); // `(`
        let mut end = ListItemEnd::End;
        while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
            end = p.list_item(SyntaxKind::R_PAREN, |p| {
                if at_foreign_null(p, 0) {
                    p.bump(); // the advice has a `null` for it
                    return;
                }
                let _ = parse_expr(p);
                if p.at(SyntaxKind::BANG)
                    && matches!(p.nth(1), SyntaxKind::COMMA | SyntaxKind::R_PAREN)
                {
                    p.bump(); // of TypeScript's `null!`
                }
            });
            if end != ListItemEnd::Next {
                break;
            }
        }
        p.close_list(end)
    });
}
