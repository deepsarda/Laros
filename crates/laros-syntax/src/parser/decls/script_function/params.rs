//! The parameters of a function written as in TypeScript, as Laros writes them, for a message:
//! `(id: string, size = 2)` is `string id, number size = 2`. A type that nothing tells is a `…`.

use crate::SyntaxKind;
use crate::name_case::right_name;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::script_function::UNTOLD;
use crate::parser::parts::{
    PartEnd, default_in, end_of_brackets, end_of_part, end_of_type, type_of_field,
};

/// The most parameters a message writes out: a `…` stands for more.
const MOST_PARAMS: usize = 6;

/// The longest parameter a message copies as it's written, in bytes.
const LONGEST_COPY: usize = 40;

/// A parameter.
#[derive(Debug)]
enum Param {
    Named {
        name: String,
        /// Its type in Laros, where one is written or its default tells it.
        ty: Option<String>,
        /// Its ` = value`, or nothing.
        default: String,
    },
    /// One that's right in Laros, and more than a type and a name: `void done(number n)`.
    AsWritten(String),
    /// One that can't be told, like `[a, b]`.
    Untold,
}

/// A function's parameters, or one more of them than a message shows.
#[derive(Debug, Default)]
pub(super) struct Params(Vec<Param>);

impl Params {
    /// The ones at `params`: a `(`, or the one name of `n => …`, which may be a `_`.
    pub(super) fn at(p: &mut Parser<'_>, params: Ahead) -> Self {
        match params.kind {
            SyntaxKind::L_PAREN => {}
            SyntaxKind::NAME => return Self(vec![named(p, params, None, String::new())]),
            _ => return Self(vec![Param::Untold]),
        }
        let mut list = Vec::new();
        let mut at = params.end;
        while list.len() <= MOST_PARAMS {
            let first = code_at(p, at);
            at = match first.kind {
                SyntaxKind::COMMA | SyntaxKind::SEMI => first.end,
                SyntaxKind::R_PAREN
                | SyntaxKind::R_BRACE
                | SyntaxKind::R_BRACKET
                | SyntaxKind::EOF => break,
                _ => {
                    let (param, end) = param_at(p, first);
                    list.push(param);
                    end_of_part(p, end).next.start
                }
            };
        }
        Self(list)
    }

    /// Gives each one with no type the one in its place in `types`, as `(a) => a` has them from its
    /// constant's `(a: number) => number`.
    pub(super) fn with_types_of(mut self, types: Self) -> Self {
        for (param, typed) in self.0.iter_mut().zip(types.0) {
            if let (
                Param::Named { ty, .. },
                Param::Named {
                    ty: Some(other), ..
                },
            ) = (param, typed)
            {
                ty.get_or_insert(other);
            }
        }
        self
    }

    /// The type of the one called `name`.
    pub(super) fn type_of(&self, name: &str) -> Option<&str> {
        self.0.iter().find_map(|param| match param {
            Param::Named {
                name: own,
                ty: Some(ty),
                ..
            } if own == name => Some(ty.as_str()),
            _ => None,
        })
    }

    /// `number a, number b`.
    pub(super) fn text(&self) -> String {
        let mut params: Vec<_> = self.0.iter().take(MOST_PARAMS).map(Param::text).collect();
        if self.0.len() > MOST_PARAMS {
            params.push(UNTOLD.to_owned());
        }
        params.join(", ")
    }
}

impl Param {
    fn text(&self) -> String {
        match self {
            Self::Named { name, ty, default } => {
                format!("{} {name}{default}", ty.as_deref().unwrap_or(UNTOLD))
            }
            Self::AsWritten(text) => text.clone(),
            Self::Untold => UNTOLD.to_owned(),
        }
    }
}

fn named(p: &Parser<'_>, name: Ahead, ty: Option<String>, default: String) -> Param {
    Param::Named {
        name: p.text()[name.start..name.end].to_owned(),
        ty,
        default,
    }
}

/// The parameter whose first token is `first`, and where what's read of it ends.
fn param_at(p: &mut Parser<'_>, first: Ahead) -> (Param, usize) {
    let param = match first.kind {
        SyntaxKind::PLACEHOLDER => rest_at(p, first),
        SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET => taken_apart_at(p, first),
        SyntaxKind::NAME => name_first_at(p, first).or_else(|| type_first_at(p, first)),
        _ => type_first_at(p, first),
    };
    param.unwrap_or_else(|| (Param::Untold, end_of_part(p, first.start).last))
}

/// `...rest: string[]`, which is a list.
fn rest_at(p: &mut Parser<'_>, dots: Ahead) -> Option<(Param, usize)> {
    let name = code_at(p, dots.end);
    if name.kind != SyntaxKind::NAME {
        return None;
    }
    let colon = code_at(p, name.end);
    let (ty, end) = if colon.kind == SyntaxKind::COLON {
        let (ty, end) = type_after(p, colon, name)?;
        (ty.map(|(ty, _)| ty), end.last)
    } else {
        (None, name.end)
    };
    let list = match ty {
        Some(ty) if ty.starts_with("List<") => ty,
        ty => format!("List<{}>", ty.as_deref().unwrap_or(UNTOLD)),
    };
    Some((named(p, name, Some(list), String::new()), end))
}

/// `{ a, b }: Props`, which is one parameter, `Props props`, where its type has a name.
fn taken_apart_at(p: &mut Parser<'_>, open: Ahead) -> Option<(Param, usize)> {
    let end = end_of_brackets(p, open.start)?;
    let colon = code_at(p, end);
    if colon.kind != SyntaxKind::COLON {
        return None;
    }
    let (ty, end) = type_after(p, colon, open)?;
    let ty = ty?.0;
    let is_name = ty.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let name = right_name(&ty, false).filter(|_| is_name)?;
    let param = Param::Named {
        name,
        ty: Some(ty),
        default: String::new(),
    };
    Some((param, end.last))
}

/// `name: string`, `name?: string`, `name = "x"` or a name alone.
fn name_first_at(p: &mut Parser<'_>, name: Ahead) -> Option<(Param, usize)> {
    let mut next = code_at(p, name.end);
    let mut end = name.end;
    let optional = next.kind == SyntaxKind::QUESTION;
    if optional {
        end = next.end;
        next = code_at(p, next.end);
    }
    let mut ty = None;
    if next.kind == SyntaxKind::COLON {
        let (written, type_end) = type_after(p, next, name)?;
        ty = written;
        end = type_end.last;
        next = type_end.next;
    }
    match next.kind {
        SyntaxKind::EQ => {
            let ty = ty.map(|(ty, _)| ty);
            Some(with_default(p, name, ty, next))
        }
        SyntaxKind::COMMA | SyntaxKind::R_PAREN => {
            let ty = ty.map(|(ty, or_null)| if optional { or_null } else { ty });
            Some((named(p, name, ty, String::new()), end))
        }
        _ => None,
    }
}

/// `string name`, as Laros writes it.
fn type_first_at(p: &mut Parser<'_>, first: Ahead) -> Option<(Param, usize)> {
    let PartEnd { last, next: name } = end_of_type(p, first.start);
    if name.kind != SyntaxKind::NAME {
        return None;
    }
    let after = code_at(p, name.end);
    if after.kind == SyntaxKind::L_PAREN {
        let end = end_of_brackets(p, after.start)?;
        let written = &p.text()[first.start..end];
        let is_short = written.len() <= LONGEST_COPY && !written.contains('\n');
        return is_short.then(|| (Param::AsWritten(written.to_owned()), end));
    }
    let called = &p.text()[name.start..name.end];
    let ty = type_of_field(p, &p.text()[first.start..last], called).map(|(ty, _)| ty);
    if after.kind == SyntaxKind::EQ {
        return Some(with_default(p, name, ty, after));
    }
    Some((named(p, name, ty, String::new()), name.end))
}

/// The parameter `name` of type `ty`, whose default value stands after `eq`, which tells its type
/// where none is written.
fn with_default(p: &mut Parser<'_>, name: Ahead, ty: Option<String>, eq: Ahead) -> (Param, usize) {
    let value = code_at(p, eq.end);
    let end = end_of_part(p, value.start).last;
    let default = default_in(p, value, end);
    let ty = ty.or_else(|| default.told.map(str::to_owned));
    (named(p, name, ty, default.text), end)
}

/// A type in Laros, and the same type when `null` is allowed too.
type Written = Option<(String, String)>;

/// The type after `colon`, for what's called as the text of `name` says, and where it ends.
fn type_after(p: &mut Parser<'_>, colon: Ahead, name: Ahead) -> Option<(Written, PartEnd)> {
    let start = code_at(p, colon.end).start;
    let end = end_of_type(p, start);
    let called = &p.text()[name.start..name.end];
    Some((type_of_field(p, &p.text()[start..end.last], called), end))
}
