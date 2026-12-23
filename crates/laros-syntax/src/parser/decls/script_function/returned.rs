//! The type that a function written as in TypeScript returns, as Laros writes it, for a message: the
//! one that's written after its parameters, or the one that its body shows.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at, is_tag_after_lt};
use crate::parser::decls::script_function::UNTOLD;
use crate::parser::decls::script_function::ahead::end_of_function;
use crate::parser::decls::script_function::params::Params;
use crate::parser::decls::script_function::value::{ValueType, value_type};
use crate::parser::parts::{end_of_brackets, type_of_field};

/// The type in `Promise<…>`, which is all of `written`: Laros waits with no word for it, so the
/// function returns what's in it.
pub(in crate::parser::decls) fn promised(written: &str) -> Option<&str> {
    let inside = written.trim().strip_prefix("Promise")?.trim_start();
    inside.strip_prefix('<')?.strip_suffix('>')
}

/// The return type `written` as in TypeScript, in Laros: `string?` for `Promise<string | null>`.
/// `None` where it can't be told.
pub(crate) fn return_type_in_laros<'a>(p: &Parser<'a>, written: &'a str) -> Option<String> {
    let written = promised(written).unwrap_or(written).trim();
    if matches!(written, "void" | "undefined") {
        return Some("void".to_owned());
    }
    // A type written in place of its name has none here.
    type_of_field(p, written, "").map(|(ty, _)| ty)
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
    let (mut told, mut has_null, mut has_others) = (None::<String>, false, false);
    let mut gives_markup = false;
    while let Some(token) = code.next(p) {
        gives_markup |= token.is_markup;
        if token.kind != SyntaxKind::KW_RETURN {
            continue;
        }
        let value = code_at(p, code.at);
        if value.break_before || matches!(value.kind, SyntaxKind::SEMI | SyntaxKind::R_BRACE) {
            continue;
        }
        match value_type(p, value, params) {
            Some(ValueType::Is(ty)) if told.as_ref().is_none_or(|told| *told == ty) => {
                told = Some(ty);
            }
            Some(ValueType::Null) => has_null = true,
            // Two types, or one that isn't told.
            Some(ValueType::Is(_) | ValueType::Assigns) | None => has_others = true,
        }
    }
    if gives_markup {
        told = Some("Markup".to_owned());
    } else if has_others {
        return None;
    }
    match told {
        Some(ty) if has_null => Some(ValueType::or_null(ty)),
        Some(ty) => Some(ty),
        None => (!has_null).then(|| "void".to_owned()),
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
