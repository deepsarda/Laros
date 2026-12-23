//! A component's state as React keeps it, `const [count, setCount] = useState(0)`: what its value
//! and its setter are in Laros, where to set it is an assignment.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::name_case::name_of_value;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::{UNTOLD, ValueType, type_shown_by};
use crate::parser::parts::{default_in, end_of_part, type_of_field, type_with_any_left_out};
use crate::parser::stmt::foreign_call::advice::text_of;
use crate::parser::stmt::foreign_call::{Declared, ForeignCall, Function};

/// The parts of a state, each as Laros writes it.
#[derive(Debug)]
pub(super) struct State<'a> {
    /// Its name in Laros, where it starts lowercase.
    pub(super) name: String,
    /// The function that sets it, if it has a name.
    pub(super) setter: Option<&'a str>,
    pub(super) value: StartingValue,
    /// What it's set to where that function is called.
    pub(super) set_to: String,
}

/// A starting value in Laros. What the code doesn't tell is a `…`.
#[derive(Debug)]
pub(in crate::parser::stmt) struct StartingValue {
    pub(in crate::parser::stmt) ty: String,
    pub(in crate::parser::stmt) text: String,
    pub(in crate::parser::stmt) is_null: bool,
    /// Whether something in the code tells its type.
    pub(super) is_told: bool,
    /// Where the value stands that `text` copies, unless that's a `…`.
    pub(in crate::parser::stmt) copied: Option<TextRange>,
}

impl<'a> State<'a> {
    /// The state that `declaration` keeps. `None` where its parts are no name and setter.
    pub(super) fn of(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Option<Self> {
        let (name, setter) = match declaration.declared {
            Declared::One { name, .. } => (name, None),
            Declared::Parts(open) => name_and_setter(p, open)?,
        };
        let name = name_of_value(name);
        let first = declaration.call.first_argument(p);
        if declaration.function == Function::UseReducer {
            let reducer = first?;
            return Some(Self {
                setter,
                value: reduced_from(p, reducer, &name),
                set_to: match reducer.kind {
                    SyntaxKind::NAME => format!("{}({name}, …)", text_of(p, reducer)),
                    _ => UNTOLD.to_owned(),
                },
                name,
            });
        }
        let text = p.text();
        let type_args = declaration.call.type_args.map(|args| &text[args]);
        // `useState(() => load())` runs the lambda once.
        let first = first.map(|first| match lambda_body(p, first) {
            Some(body) if body.kind != SyntaxKind::L_BRACE => body,
            _ => first,
        });
        let value = first.map(|first| argument_at(p, first));
        Some(Self {
            setter,
            value: value_in_laros_at(p, value, type_args, &name),
            set_to: UNTOLD.to_owned(),
            name,
        })
    }
}

/// The starting value of `useReducer(reducer, value)`. With a function after it that makes the
/// value, that's untold.
fn reduced_from(p: &mut Parser<'_>, reducer: Ahead, name: &str) -> StartingValue {
    let after = end_of_part(p, reducer.start).next;
    if after.kind == SyntaxKind::COMMA {
        let value = code_at(p, after.end);
        let next = end_of_part(p, value.start).next;
        let is_last =
            next.kind != SyntaxKind::COMMA || code_at(p, next.end).kind == SyntaxKind::R_PAREN;
        if is_last && value.kind != SyntaxKind::R_PAREN {
            let value = argument_at(p, value);
            return value_in_laros_at(p, Some(value), None, name);
        }
    }
    StartingValue {
        ty: UNTOLD.to_owned(),
        text: UNTOLD.to_owned(),
        is_null: false,
        is_told: false,
        copied: None,
    }
}

/// The two names of `[count, setCount]`, whose `[` stands at byte `open`, or the first alone.
fn name_and_setter<'a>(p: &Parser<'a>, open: usize) -> Option<(&'a str, Option<&'a str>)> {
    let open = code_at(p, open);
    let name = code_at(p, open.end);
    if open.kind != SyntaxKind::L_BRACKET || name.kind != SyntaxKind::NAME {
        return None;
    }
    let mut next = code_at(p, name.end);
    let mut setter = None;
    if next.kind == SyntaxKind::COMMA {
        next = code_at(p, next.end);
        if next.kind == SyntaxKind::NAME {
            setter = Some(text_of(p, next));
            next = code_at(p, next.end);
        }
    }
    if next.kind == SyntaxKind::COMMA {
        next = code_at(p, next.end);
    }
    (next.kind == SyntaxKind::R_BRACKET).then(|| (text_of(p, name), setter))
}

/// The value that stands at `value`, or `null` where there's none, as the starting value of `name`.
/// `written` is its type in TypeScript, if that's written.
pub(in crate::parser::stmt) fn value_in_laros_at<'a>(
    p: &mut Parser<'a>,
    value: Option<TextRange>,
    written: Option<&'a str>,
    name: &str,
) -> StartingValue {
    const NULL: &str = "null";
    let first = value.map(|value| code_at(p, value.start().into()));
    let text = match (first, value) {
        // TypeScript's `null!` too.
        (Some(first), Some(value)) if first.kind != SyntaxKind::KW_NULL => {
            let text = default_in(p, first, value.end().into()).text;
            text.strip_prefix(" = ").unwrap_or(&text).to_owned()
        }
        _ => NULL.to_owned(),
    };
    let is_null = text == NULL;
    let or_null = |(ty, or_null): (String, String)| if is_null { or_null } else { ty };
    let left_out = written.and_then(|written| type_with_any_left_out(p, written));
    let told = match written {
        Some(written) if left_out.is_none() => type_of_field(p, written, name).map(or_null),
        _ => match first.and_then(|first| type_shown_by(p, first)) {
            Some(ValueType::Is(ty)) => Some(ty),
            Some(ValueType::Null | ValueType::Assigns) | None => None,
        },
    };
    let (is_told, is_copied) = (told.is_some(), text != UNTOLD);
    let ty = told.unwrap_or_else(|| match (left_out, text.as_str()) {
        (None, NULL) => "…?".to_owned(),
        (None, "[]") => "List<…>".to_owned(),
        (None, _) => UNTOLD.to_owned(),
        (Some(left_out), "[]") if left_out.0 == UNTOLD => "List<…>".to_owned(),
        (Some(left_out), _) => or_null(left_out),
    });
    StartingValue {
        ty,
        text,
        is_null,
        is_told,
        copied: value.filter(|_| is_copied),
    }
}

/// Where the argument stands that starts with `first`.
pub(super) fn argument_at(p: &mut Parser<'_>, first: Ahead) -> TextRange {
    range_usize(first.start, end_of_part(p, first.start).last)
}

/// The first token of what the lambda with no parameters gives that starts with `first`, `() => a`.
pub(super) fn lambda_body(p: &Parser<'_>, first: Ahead) -> Option<Ahead> {
    let mut at = first;
    for kind in [
        SyntaxKind::L_PAREN,
        SyntaxKind::R_PAREN,
        SyntaxKind::FAT_ARROW,
    ] {
        if at.kind != kind {
            return None;
        }
        at = code_at(p, at.end);
    }
    Some(at)
}
