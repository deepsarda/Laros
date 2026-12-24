//! The parameters of a function written as in TypeScript, as Laros writes them, for a message:
//! `(id: string, size = 2)` is `string id, number size = 2`. A type that nothing tells is a `…`.

use laros_diagnostics::MessageLine;

use crate::SyntaxKind;
use crate::name_case::{name_of_value, right_name};
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::script_function::UNTOLD;
use crate::parser::foreign::{is_foreign_none, is_none_of, list_to_write};
use crate::parser::parts::{
    DefaultValue, PartEnd, default_in, end_of_brackets, end_of_part, end_of_type, type_of_field,
};

/// The longest parameter a message copies as it's written, in bytes.
const LONGEST_COPY: usize = 40;

/// A parameter.
#[derive(Debug)]
pub(super) enum Param {
    Named {
        name: String,
        /// Where its name stands, unless it has none of its own.
        at: Option<usize>,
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

/// A function's parameters, or as many of them as a message has room for.
#[derive(Debug, Default)]
pub(super) struct Params(pub(super) Vec<Param>);

impl Params {
    /// The ones at `params`: a `(`, or the one name of `n => …`, which may be a `_`.
    pub(super) fn at(p: &mut Parser<'_>, params: Ahead) -> Self {
        match params.kind {
            SyntaxKind::L_PAREN => {}
            SyntaxKind::NAME => return Self(vec![named(p, params, None, String::new())]),
            _ => return Self(vec![Param::Untold]),
        }
        let mut list = Vec::new();
        for_each_part(p, params, |p, first| {
            let (param, end) = param_at(p, first);
            let chars = param.chars();
            list.push(param);
            (chars, end)
        });
        Self(list)
    }

    /// Gives each one with no type the one in its place in `types`, as `(a) => a` has them from its
    /// constant's `(a: number) => number`.
    pub(super) fn with_types_of(mut self, types: &Self) -> Self {
        for (param, typed) in self.0.iter_mut().zip(&types.0) {
            param.take_type_of(typed);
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
        let params: Vec<_> = self.0.iter().map(Param::text).collect();
        list_to_write(&params, ", ")
    }
}

/// What stands in the parentheses that open with `open`, for a message that writes a header out
/// whose types stand first: each as it's written, or with a `…` for one on more than one line.
/// Where they hold a mistake they aren't `right`, so each is written [as Laros has it](Params::at).
pub(in crate::parser::decls) fn params_to_write(
    p: &mut Parser<'_>,
    open: Ahead,
    right: bool,
) -> String {
    if !right {
        return Params::at(p, open).text();
    }
    let mut params = Vec::new();
    for_each_part(p, open, |p, first| {
        // A `,` between a type's arguments ends nothing.
        let ty = end_of_type(p, first.start).last;
        let end = end_of_part(p, ty.max(first.end)).last;
        let written = &p.text()[first.start..end];
        let is_plain = !written.contains(['\n', '\r']) && !written.contains("<!--");
        let param = if is_plain { written } else { UNTOLD };
        params.push(param.to_owned());
        (param.chars().count(), end)
    });
    list_to_write(&params, ", ")
}

/// Reads the parts of the parentheses that open with `open`, as many as a message has room for.
/// `read` takes the first token of each, and gives how many characters a message has for it and where
/// what it read ends.
pub(super) fn for_each_part<'a>(
    p: &mut Parser<'a>,
    open: Ahead,
    mut read: impl FnMut(&mut Parser<'a>, Ahead) -> (usize, usize),
) {
    let mut chars = 0;
    let mut at = open.end;
    while chars <= MessageLine::Fix.most_chars() {
        let first = code_at(p, at);
        at = match first.kind {
            SyntaxKind::COMMA | SyntaxKind::SEMI => first.end,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACE | SyntaxKind::R_BRACKET | SyntaxKind::EOF => {
                return;
            }
            _ => {
                let (more, end) = read(p, first);
                chars += more;
                end_of_part(p, end).next.start
            }
        };
    }
}

impl Param {
    /// Gives it the type of `other`, where it has none.
    pub(super) fn take_type_of(&mut self, other: &Self) {
        if let (
            Self::Named { ty, .. },
            Self::Named {
                ty: Some(other), ..
            },
        ) = (self, other)
        {
            ty.get_or_insert_with(|| other.clone());
        }
    }

    /// How many characters it has in a message.
    pub(super) fn chars(&self) -> usize {
        self.text().chars().count()
    }

    fn text(&self) -> String {
        match self {
            Self::Named {
                name, ty, default, ..
            } => {
                format!("{} {name}{default}", ty.as_deref().unwrap_or(UNTOLD))
            }
            Self::AsWritten(text) => text.clone(),
            Self::Untold => UNTOLD.to_owned(),
        }
    }
}

/// A field of a record that has its fields in parentheses, as Java, C# and Kotlin write one.
#[derive(Debug)]
pub(in crate::parser::decls) struct FieldInParens {
    /// As Laros writes it, or a `…` where that can't be told.
    pub(in crate::parser::decls) text: String,
    /// Where its name starts, unless Laros would write that another way.
    pub(in crate::parser::decls) name: Option<usize>,
    /// Whether it's one word or one type: no field, but the type of one, or a class to start from.
    pub(in crate::parser::decls) is_one_word: bool,
    /// Where the `,` or the `)` after it stands.
    pub(in crate::parser::decls) end: usize,
}

/// The fields in the parentheses that open with `open`.
pub(in crate::parser::decls) fn fields_at(p: &mut Parser<'_>, open: Ahead) -> Vec<FieldInParens> {
    let mut fields = Vec::new();
    let mut at = open.end;
    loop {
        let first = code_at(p, at);
        at = match first.kind {
            SyntaxKind::COMMA | SyntaxKind::SEMI => first.end,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACE | SyntaxKind::R_BRACKET | SyntaxKind::EOF => {
                return fields;
            }
            _ => {
                let first = after_modifiers(p, first);
                let (param, last) = param_at(p, first);
                let end = end_of_part(p, last).next.start;
                let is_one_word = end_of_type(p, first.start).next.start == end;
                fields.push(param.into_field(end, is_one_word));
                end
            }
        };
    }
}

/// The first token of a field that starts with `first`, after the words that other languages write
/// before one: Kotlin's `val x: Int`, Java's `final int x`.
pub(super) fn after_modifiers(p: &Parser<'_>, mut first: Ahead) -> Ahead {
    while first.kind == SyntaxKind::NAME
        && matches!(
            &p.text()[first.start..first.end],
            "val"
                | "var"
                | "let"
                | "const"
                | "final"
                | "readonly"
                | "pub"
                | "public"
                | "private"
                | "protected"
                | "internal"
                | "override"
        )
    {
        let next = code_at(p, first.end);
        if !matches!(
            next.kind,
            SyntaxKind::NAME
                | SyntaxKind::KW_STRING
                | SyntaxKind::KW_NUMBER
                | SyntaxKind::KW_BOOLEAN
        ) {
            break;
        }
        first = next;
    }
    first
}

impl Param {
    /// The parameter as a record's field, which ends at byte `end`.
    fn into_field(self, end: usize, is_one_word: bool) -> FieldInParens {
        let Self::Named {
            name,
            at,
            ty,
            default,
        } = self
        else {
            return FieldInParens {
                text: UNTOLD.to_owned(),
                name: None,
                is_one_word,
                end,
            };
        };
        let right = name_of_value(&name);
        FieldInParens {
            text: format!("{} {right}{default}", ty.as_deref().unwrap_or(UNTOLD)),
            name: at.filter(|_| right == name),
            is_one_word,
            end,
        }
    }
}

pub(super) fn named(p: &Parser<'_>, name: Ahead, ty: Option<String>, default: String) -> Param {
    Param::Named {
        name: p.text()[name.start..name.end].to_owned(),
        at: Some(name.start),
        ty,
        default,
    }
}

/// The parameter whose first token is `first`, and where what's read of it ends.
pub(super) fn param_at(p: &mut Parser<'_>, first: Ahead) -> (Param, usize) {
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
        at: None,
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
    let from = next.end;
    if next.kind == SyntaxKind::COLON {
        let (written, type_end) = type_after(p, next, name)?;
        ty = written;
        end = type_end.last;
        next = type_end.next;
    }
    match next.kind {
        SyntaxKind::EQ => {
            let written = p.text().get(from..end).unwrap_or_default();
            Some(with_default(
                p,
                name,
                ty,
                next,
                NoneIn::AnyFunction(written),
            ))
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
    let ty = type_of_field(p, &p.text()[first.start..last], called);
    if after.kind == SyntaxKind::EQ {
        let written = &p.text()[first.start..last];
        let none = NoneIn::AnyFunction(written);
        return Some(with_default(p, name, ty, after, none));
    }
    let ty = ty.map(|(ty, _)| ty);
    Some((named(p, name, ty, String::new()), name.end))
}

/// Where a default value stands that may be a `None`, which is `null` in some languages and may be
/// a case of a union in Laros.
#[derive(Debug, Clone, Copy)]
pub(super) enum NoneIn<'a> {
    /// In a function as another language writes one, `def f(a: str = None)`.
    ForeignFunction,
    /// In one that may be Laros's own but for its header, after a type that's written so.
    AnyFunction(&'a str),
}

impl NoneIn<'_> {
    /// Whether `value`, the default of a parameter of type `ty`, is such a `null`.
    fn is_null(self, p: &Parser<'_>, value: &str, ty: &Written) -> bool {
        match (self, ty) {
            (Self::ForeignFunction, _) => is_foreign_none(p, value),
            (Self::AnyFunction(written), Some((laros, _))) => is_none_of(p, value, written, laros),
            (Self::AnyFunction(_), None) => false,
        }
    }
}

/// The parameter `name` of type `ty`, whose default value stands after `eq`, which shows its type
/// where none is written. Where it's `null`, or a `none` that is, the type allows that, as
/// TypeScript's and Python's may without a word: `a: string = undefined`.
pub(super) fn with_default(
    p: &mut Parser<'_>,
    name: Ahead,
    ty: Written,
    eq: Ahead,
    none: NoneIn<'_>,
) -> (Param, usize) {
    let value = code_at(p, eq.end);
    let end = end_of_part(p, value.start).last;
    let written = p.text().get(value.start..end).unwrap_or_default();
    let default = if none.is_null(p, written, &ty) {
        DefaultValue::null()
    } else {
        default_in(p, value, end)
    };
    let ty = match ty {
        Some((_, or_null)) if default.is_null() => Some(or_null),
        Some((ty, _)) => Some(ty),
        None => Some(default.ty.text).filter(|ty| ty != UNTOLD),
    };
    (named(p, name, ty, default.text), end)
}

/// A type in Laros, and the same type when `null` is allowed too.
pub(super) type Written = Option<(String, String)>;

/// The type after `colon`, for what's called as the text of `name` says, and where it ends.
fn type_after(p: &mut Parser<'_>, colon: Ahead, name: Ahead) -> Option<(Written, PartEnd)> {
    let start = code_at(p, colon.end).start;
    let end = end_of_type(p, start);
    let called = &p.text()[name.start..name.end];
    Some((type_of_field(p, &p.text()[start..end.last], called), end))
}
