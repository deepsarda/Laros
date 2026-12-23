//! The type that a function written as in TypeScript returns, as Laros writes it, for a message: the
//! one that's written after its parameters, or the one that its body shows.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at, is_tag_after_lt};
use crate::parser::decls::script_function::UNTOLD;
use crate::parser::decls::script_function::ahead::end_of_function;
use crate::parser::decls::script_function::params::Params;
use crate::parser::decls::script_function::value::{SharedType, ValueType, value_type};
use crate::parser::parts::{end_of_brackets, type_of_field, type_with_any_left_out};

/// The type in `Promise<…>`, which is all of `written`: Laros waits with no word for it, so the
/// function returns what's in it.
pub(in crate::parser::decls) fn promised(written: &str) -> Option<&str> {
    let inside = written.trim().strip_prefix("Promise")?.trim_start();
    inside.strip_prefix('<')?.strip_suffix('>')
}

/// The return type `written` as in TypeScript, in Laros: `string?` for `Promise<string | null>`.
/// `None` where it can't be told.
fn return_type_in_laros<'a>(p: &Parser<'a>, written: &'a str) -> Option<String> {
    let written = promised(written).unwrap_or(written).trim();
    if matches!(written, "void" | "undefined") {
        return Some("void".to_owned());
    }
    // A type written in place of its name has none here.
    type_of_field(p, written, "").map(|(ty, _)| ty)
}

/// The type of a function's result that's `written` as in TypeScript, in Laros. For a type of any
/// value it's the one that the `body` returns, where that tells. `params` are the function's.
pub(super) fn returned_as_written(
    p: &mut Parser<'_>,
    written: TextRange,
    body: Option<Ahead>,
    params: &Params,
) -> String {
    let written = &p.text()[written];
    if let Some(ty) = return_type_in_laros(p, written) {
        return ty;
    }
    let result = promised(written).unwrap_or(written).trim();
    let Some((left_out, _)) = type_with_any_left_out(p, result) else {
        return UNTOLD.to_owned();
    };
    let shown = body
        .map(|body| returned_by(p, body, params))
        .filter(|ty| ty != UNTOLD);
    match shown {
        Some(ty) if left_out.ends_with('?') && ty != "void" => ValueType::or_null(ty),
        Some(ty) => ty,
        None => left_out,
    }
}

/// The type that the body which starts with `first` returns, or a `…` where it doesn't tell.
/// `params` are the function's.
pub(super) fn returned_by(p: &mut Parser<'_>, first: Ahead, params: &Params) -> String {
    let returned = if first.kind == SyntaxKind::L_BRACE {
        returned_by_block(p, first, params)
    } else {
        match value_type(p, first, params) {
            Some(ValueType::Is(ty)) => Some(ty),
            Some(ValueType::Assigns) => Some("void".to_owned()),
            Some(ValueType::Null) | None => None,
        }
    };
    returned.unwrap_or_else(|| UNTOLD.to_owned())
}

/// [`returned_by`] the lambda with no parameters whose body starts with `first`, where it gives a
/// value.
pub(crate) fn type_given_by(p: &mut Parser<'_>, first: Ahead) -> String {
    let ty = returned_by(p, first, &Params::default());
    if ty == "void" { UNTOLD.to_owned() } else { ty }
}

/// What the `return`s of the block at `open` give: `void` with none, and `Markup` where markup
/// stands in it.
fn returned_by_block(p: &mut Parser<'_>, open: Ahead, params: &Params) -> Option<String> {
    let end = end_of_brackets(p, open.start)?;
    let mut code = OwnCode {
        at: open.end,
        end,
        before: open.kind,
    };
    let mut shared = SharedType::default();
    let (mut gives_a_value, mut gives_markup) = (false, false);
    while let Some(token) = code.next(p) {
        gives_markup |= token.is_markup;
        if token.kind != SyntaxKind::KW_RETURN {
            continue;
        }
        let value = code_at(p, code.at);
        if value.break_before || matches!(value.kind, SyntaxKind::SEMI | SyntaxKind::R_BRACE) {
            continue;
        }
        gives_a_value = true;
        shared.add(value_type(p, value, params));
    }
    if gives_markup {
        shared.set("Markup");
    } else if !gives_a_value {
        return Some("void".to_owned());
    }
    match shared.get()? {
        ValueType::Is(ty) => Some(ty),
        ValueType::Null | ValueType::Assigns => None,
    }
}

/// The code of a function's body, without the bodies of the functions in it.
#[derive(Debug)]
struct OwnCode {
    at: usize,
    end: usize,
    before: SyntaxKind,
}

/// A token of [`OwnCode`].
#[derive(Debug, Clone, Copy)]
struct OwnToken {
    kind: SyntaxKind,
    /// Whether it's the `<` of a tag.
    is_markup: bool,
}

impl OwnCode {
    fn next(&mut self, p: &mut Parser<'_>) -> Option<OwnToken> {
        let token = code_at(p, self.at);
        if token.start >= self.end || token.kind == SyntaxKind::EOF {
            return None;
        }
        let is_markup = starts_markup(p, token, self.before);
        let body_end = match token.kind {
            SyntaxKind::FAT_ARROW => {
                let body = code_at(p, token.end);
                (body.kind == SyntaxKind::L_BRACE)
                    .then(|| end_of_brackets(p, body.start))
                    .flatten()
            }
            SyntaxKind::KW_FUNCTION => end_of_function(p, token),
            _ => None,
        };
        (self.at, self.before) = match body_end {
            Some(end) => (end, SyntaxKind::R_BRACE),
            None => (token.end, token.kind),
        };
        Some(OwnToken {
            kind: token.kind,
            is_markup,
        })
    }
}

/// Whether `token`, after one of kind `before`, starts a tag. A `<` compares only after a value on
/// its line.
pub(super) fn starts_markup(p: &Parser<'_>, token: Ahead, before: SyntaxKind) -> bool {
    token.kind == SyntaxKind::LT
        && (token.break_before || before == SyntaxKind::KW_RETURN || !before.can_end_statement())
        && is_tag_after_lt(p, token.end)
}
