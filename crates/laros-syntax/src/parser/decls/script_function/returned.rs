//! The type that a function written as in TypeScript returns, as Laros writes it, for a message: the
//! one that's written after its parameters, or the one that its body shows.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::script_function::UNTOLD;
use crate::parser::decls::script_function::ahead::end_of_function;
use crate::parser::decls::script_function::of_other_languages::end_of_other_function;
use crate::parser::decls::script_function::params::Params;
use crate::parser::foreign::is_foreign_function_word;
use crate::parser::parts::{
    MARKUP, SharedType, ValueType, end_of_brackets, end_of_value, type_of_field, type_shown_with,
    type_with_any_left_out,
};
use crate::parser::tag_starts::TagStarts;

/// The type in `Promise<…>`, which is all of `written`: Laros waits with no word for it, so the
/// function returns what's in it.
pub(in crate::parser::decls) fn promised(written: &str) -> Option<&str> {
    let inside = written.trim().strip_prefix("Promise")?.trim_start();
    inside.strip_prefix('<')?.strip_suffix('>')
}

/// The return type `written` as in TypeScript, in Laros: `string?` for `Promise<string | null>`.
/// `None` where it can't be told.
pub(super) fn return_type_in_laros<'a>(p: &Parser<'a>, written: &'a str) -> Option<String> {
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

/// The type that the value shows which starts with `first`, in the body of a function that has
/// `params`.
fn value_type(p: &mut Parser<'_>, first: Ahead, params: &Params) -> Option<ValueType> {
    type_shown_with(p, first, &|name| params.type_of(name))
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
            Some(ValueType::Null | ValueType::List) | None => None,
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
    let mut code = OwnCode::of_block(open, end);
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
        shared.set(MARKUP);
    } else if !gives_a_value {
        return Some("void".to_owned());
    }
    match shared.get()? {
        ValueType::Is(ty) => Some(ty),
        ValueType::Null | ValueType::List | ValueType::Assigns => None,
    }
}

/// The code of a function's body, without the bodies of the functions in it.
#[derive(Debug)]
struct OwnCode {
    at: usize,
    end: usize,
    tags: TagStarts,
    before: SyntaxKind,
    /// What the brackets open there hold, innermost last.
    open: Vec<Holds>,
    /// What the brackets hold that the last token closed, if it did.
    closed: Option<Holds>,
}

/// What brackets hold, as far as that tells what a `=>` in them is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Holds {
    /// The arguments of a call.
    Arguments,
    /// The value that a `match` compares.
    Matched,
    /// The arms of a `match`.
    Arms,
    Other,
}

/// A token of [`OwnCode`], or an element.
#[derive(Debug, Clone, Copy)]
struct OwnToken {
    kind: SyntaxKind,
    is_markup: bool,
}

impl OwnCode {
    /// The code in the block at `open`, which ends at byte `end`.
    fn of_block(open: Ahead, end: usize) -> Self {
        Self {
            at: open.end,
            end,
            tags: TagStarts::after(open.kind),
            before: open.kind,
            open: Vec::new(),
            closed: None,
        }
    }

    fn next(&mut self, p: &mut Parser<'_>) -> Option<OwnToken> {
        let token = code_at(p, self.at);
        if token.start >= self.end || token.kind == SyntaxKind::EOF {
            return None;
        }
        let is_markup = self.tags.starts_with(p, token);
        let element_end = p.end_of_element_in_code(token, &self.tags);
        // An element's text is no code, and the body of a function in it isn't its own.
        let end = element_end.or_else(|| {
            self.note_bracket(token.kind);
            self.end_of_inner_body(p, token)
        });
        self.at = end.unwrap_or(token.end);
        self.pass(token.kind);
        if element_end.is_some() {
            self.pass(SyntaxKind::SLASH_GT);
        } else if end.is_some() {
            self.pass(SyntaxKind::R_BRACE);
        }
        Some(OwnToken {
            kind: token.kind,
            is_markup,
        })
    }

    fn pass(&mut self, kind: SyntaxKind) {
        self.tags.pass(kind);
        self.before = kind;
    }

    /// Keeps what the brackets hold that a token of `kind` opens or closes, if it does.
    fn note_bracket(&mut self, kind: SyntaxKind) {
        let closed = self.closed.take();
        match kind {
            SyntaxKind::L_PAREN => self.open.push(match self.before {
                SyntaxKind::KW_MATCH => Holds::Matched,
                _ if self.tags.at_value() => Holds::Other,
                _ => Holds::Arguments,
            }),
            SyntaxKind::L_BRACE if closed == Some(Holds::Matched) => self.open.push(Holds::Arms),
            SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET => self.open.push(Holds::Other),
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACE | SyntaxKind::R_BRACKET => {
                self.closed = self.open.pop();
            }
            _ => {}
        }
    }

    /// Where the body ends of the function that `token` starts, or whose `=>` it is.
    ///
    /// An arm of a `match` has a `=>` too, and its value is the function's own. So is the markup that
    /// a call makes of each row, in `rows.map(row => <li>a</li>)`.
    fn end_of_inner_body(&self, p: &mut Parser<'_>, token: Ahead) -> Option<usize> {
        let holds = self.open.last();
        match token.kind {
            SyntaxKind::KW_FUNCTION => end_of_function(p, token),
            SyntaxKind::NAME if is_foreign_function_word(&p.text()[token.start..token.end]) => {
                end_of_other_function(p, token)
            }
            SyntaxKind::FAT_ARROW if holds != Some(&Holds::Arms) => {
                let body = code_at(p, token.end);
                if body.kind == SyntaxKind::L_BRACE {
                    end_of_brackets(p, body.start)
                } else {
                    (holds != Some(&Holds::Arguments)).then(|| end_of_value(p, body).last)
                }
            }
            _ => None,
        }
    }
}
