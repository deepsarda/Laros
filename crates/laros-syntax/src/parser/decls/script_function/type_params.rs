//! Type parameters, read ahead of the cursor with what other languages write after the name of one:
//! a bound, `<T extends Named>` or `<T: Named>`, and a default, `<T = string>`. In Laros a function
//! has its bounds in a clause, `where T is Named`. Nothing else has any, and there are no defaults
//! (Language specification → Types → Generics).

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::script_function::ahead::ScriptFunction;
use crate::parser::parts::end_of_type;

/// The type parameters of a declaration.
#[derive(Debug, Clone, Default)]
pub(in crate::parser::decls) struct TypeParams<'a> {
    params: Vec<TypeParam<'a>>,
    /// Whether a `>` closes them.
    pub(in crate::parser::decls) is_closed: bool,
}

/// One type parameter, by where it stands.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser::decls) struct TypeParam<'a> {
    /// Where it starts, in bytes: at a word before its name, or at that.
    pub(in crate::parser::decls) start: usize,
    pub(in crate::parser::decls) name: TextRange,
    text: &'a str,
    /// Its bound and its default.
    pub(in crate::parser::decls) refused: Option<TextRange>,
}

impl<'a> TypeParams<'a> {
    pub(in crate::parser::decls) fn iter(&self) -> std::slice::Iter<'_, TypeParam<'a>> {
        self.params.iter()
    }

    /// `<T, U>`, or nothing.
    pub(in crate::parser::decls) fn names(&self) -> String {
        if self.params.is_empty() {
            return String::new();
        }
        let names: Vec<_> = self.params.iter().map(|param| param.text).collect();
        format!("<{}>", names.join(", "))
    }

    /// Where each bound and each default stands.
    pub(in crate::parser::decls) fn refused(&self) -> impl Iterator<Item = TextRange> {
        self.params.iter().filter_map(|param| param.refused)
    }
}

/// The type parameters that open with `open`, and the token after them. Where one has a bound, the
/// `>` may be missing before the `(`.
pub(in crate::parser::decls) fn type_params_at<'a>(
    p: &mut Parser<'a>,
    open: Ahead,
) -> Option<(TypeParams<'a>, Ahead)> {
    let mut read = TypeParams::default();
    let mut token = code_at(p, open.end);
    loop {
        match token.kind {
            SyntaxKind::GT => {
                read.is_closed = true;
                return Some((read, code_at(p, token.end)));
            }
            SyntaxKind::COMMA => token = code_at(p, token.end),
            SyntaxKind::NAME => {
                let (param, next) = type_param_at(p, token);
                read.params.push(param);
                match next.kind {
                    SyntaxKind::COMMA | SyntaxKind::GT => token = next,
                    SyntaxKind::L_PAREN if param.refused.is_some() => return Some((read, next)),
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
}

/// The type parameter that starts with `first`, and the token after it.
fn type_param_at<'a>(p: &mut Parser<'a>, first: Ahead) -> (TypeParam<'a>, Ahead) {
    let mut name = first;
    let mut next = code_at(p, name.end);
    let is_word = matches!(
        &p.text()[name.start..name.end],
        "const" | "in" | "out" | "reified"
    );
    if is_word && next.kind == SyntaxKind::NAME {
        (name, next) = (next, code_at(p, next.end));
    }
    let text = &p.text()[name.start..name.end];
    let more = next.start;
    let mut end = name.end;
    if starts_bound(p, next) {
        (end, next) = after_bounds(p, next);
    }
    if next.kind == SyntaxKind::EQ {
        let value = code_at(p, next.end);
        let default = end_of_type(p, value.start);
        let is_missing = default.last <= value.start;
        end = if is_missing { next.end } else { default.last };
        next = default.next;
    }
    let param = TypeParam {
        start: first.start,
        name: range_usize(name.start, name.end),
        text,
        refused: (end > name.end).then(|| range_usize(more, end)),
    };
    (param, next)
}

/// Whether `token`, after a type parameter's name, stands before a bound.
fn starts_bound(p: &Parser<'_>, token: Ahead) -> bool {
    match token.kind {
        SyntaxKind::COLON | SyntaxKind::KW_IS => true,
        SyntaxKind::NAME => matches!(
            &p.text()[token.start..token.end],
            "extends" | "implements" | "super"
        ),
        _ => false,
    }
}

/// Where the bounds after `word` end, in bytes, and the token after them. A `&` or a `+` may join several.
fn after_bounds(p: &mut Parser<'_>, word: Ahead) -> (usize, Ahead) {
    let mut end = word.end;
    loop {
        let first = code_at(p, end);
        let ty = end_of_type(p, first.start);
        if ty.last <= first.start {
            return (end, ty.next); // it's missing
        }
        let is_joined = matches!(
            ty.next.kind,
            SyntaxKind::REFUSED_BIT_AND | SyntaxKind::PLUS | SyntaxKind::AMP_AMP
        );
        if !is_joined {
            return (ty.last, ty.next);
        }
        end = ty.next.end;
    }
}

/// The type parameters of `function`.
pub(in crate::parser::decls) fn type_params_of<'a>(
    p: &mut Parser<'a>,
    function: &ScriptFunction,
) -> TypeParams<'a> {
    let read = function
        .type_params
        .and_then(|open| type_params_at(p, open));
    read.map(|(params, _)| params).unwrap_or_default()
}

/// The type parameters after `name`, if some stand there, and the token after them.
pub(in crate::parser::decls) fn after_type_params<'a>(
    p: &mut Parser<'a>,
    name: TextRange,
) -> (TypeParams<'a>, Ahead) {
    let next = code_at(p, name.end().into());
    let read = if next.kind == SyntaxKind::LT && !next.break_before {
        type_params_at(p, next)
    } else {
        None
    };
    read.unwrap_or_else(|| (TypeParams::default(), next))
}

/// Where the token stands that follows the type parameters which open at byte `open`.
pub(crate) fn end_of_type_params(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    let open = code_at(p, open);
    Some(type_params_at(p, open)?.1.start)
}

/// Whether the parameters of the function called `name` open after it, on its line. Type parameters
/// may stand before them.
pub(crate) fn opens_params_after(p: &mut Parser<'_>, name: TextRange) -> bool {
    let open = after_type_params(p, name).1;
    open.kind == SyntaxKind::L_PAREN && !open.break_before
}
