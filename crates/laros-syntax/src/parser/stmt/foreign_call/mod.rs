//! A value declared with what a function of React's or of Node's gives: `const [count, setCount] =
//! useState(0)`, `const box = useRef(null)`, `const fs = require("fs")`. Or with one of Laros's own
//! words, called as if it were a function: `const count = ref(0)` (Language specification →
//! Declarations → The order of parts; API reference → 3.10 JavaScript globals and what replaces
//! them).
//!
//! Laros has another form for each of them, so the declaration and the call are one mistake with
//! one error, which writes that form out. Where the code doesn't tell all of it, the error says in
//! words what Laros has for the function.

mod advice;
mod require;
mod state;

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::expr::parse_expr;
use crate::parser::foreign::{NamedCall, at_foreign_null, call_at, is_declaring_word};
use crate::parser::parts::{self, Names, opens_at};
use crate::parser::stmt::foreign_call::advice::{Advice, advice_for, left_out_of};
use crate::parser::stmt::several::{Item, item_at, parse_name_and_type};
use crate::parser::{ListItemEnd, Nest, Parser};

pub(super) use self::advice::form_of;
pub(super) use self::state::{StartingValue, value_in_laros_at};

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
    /// Laros's own `derived`, called.
    Derived,
    /// Laros's own `ref`, called as in Vue.
    Ref,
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
            "derived" => Self::Derived,
            "ref" => Self::Ref,
            _ => return None,
        })
    }

    /// Whether it's one of Laros's own words, so an error can't say that Laros has none.
    const fn is_own_word(self) -> bool {
        matches!(self, Self::Derived | Self::Ref)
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
    let first = p.nth_offset(1);
    if opens_at(p, 1) {
        let value = parts::value_after(p, 1)?;
        return call_that_gives(p, Declared::Parts(first), value);
    }
    let item = item_at(p, first)?;
    foreign_call_of(p, item)
}

/// The call of such a function that's the value of `item`.
pub(super) fn foreign_call_of<'a>(p: &mut Parser<'a>, item: Item<'a>) -> Option<ForeignCall<'a>> {
    let declared = Declared::One {
        name: &p.text()[item.name],
        ty: item.ty,
    };
    call_that_gives(p, declared, item.value?.start)
}

/// The call at byte `value`, when it's one of such a function.
fn call_that_gives<'a>(
    p: &mut Parser<'a>,
    declared: Declared<'a>,
    value: usize,
) -> Option<ForeignCall<'a>> {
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
            parse_name_and_type(p);
            value.complete(p, SyntaxKind::VALUE_DECL);
        }
    }
    parse_call_of(p, declaration, copied);
}

/// Reads the `=` at the cursor and the call after it. What's `copied` into its error is written
/// there as Laros does.
pub(super) fn parse_call_of(
    p: &mut Parser<'_>,
    declaration: ForeignCall<'_>,
    copied: Option<TextRange>,
) {
    let left_out = left_out_of(p, &declaration);
    let open = declaration.call.open.start;
    while !p.at(SyntaxKind::EOF) && p.nth_offset(0) < open {
        p.bump_unit(); // the `=`, the function's name and its type arguments
    }
    if p.at(SyntaxKind::L_PAREN) {
        parse_arguments(p);
    }
    for range in [copied, left_out].into_iter().flatten() {
        p.cover(range);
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
                let is_foreign_null = at_foreign_null(p, 0);
                let is_claimed = p.nth(1) == SyntaxKind::BANG
                    && matches!(p.nth(2), SyntaxKind::COMMA | SyntaxKind::R_PAREN);
                // The advice has a `null` for `undefined`, and for TypeScript's `null!`.
                if is_foreign_null {
                    p.bump();
                } else if is_claimed && p.at(SyntaxKind::KW_NULL) {
                    let null = p.start();
                    p.bump();
                    null.complete(p, SyntaxKind::NULL_EXPR);
                } else {
                    let _ = parse_expr(p);
                    return;
                }
                if is_claimed {
                    p.bump(); // `!`
                }
            });
            if end != ListItemEnd::Next {
                break;
            }
        }
        p.close_list(end)
    });
}
