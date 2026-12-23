//! The lists in a declaration's header: type parameters, and the parameters of a function, a
//! component, a page, a layout, a lambda, a union's case and a `tag`.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::decls::foreign_types::type_at;
use crate::parser::decls::lists::skip_extra_commas;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::typed_name::{TypedName, parse_typed_name};
use crate::parser::decls::{parse_attributes, parse_name_def};
use crate::parser::{ListItemEnd, Nest, Parser, expr, note, token};

/// Whose parameters a list holds: it decides what one is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ParamSite {
    Function,
    Component,
    Page,
    Layout,
    Lambda,
    /// The fields of a union's case, `Circle(number radius)`.
    Case,
    Tag,
}

impl ParamSite {
    /// What a parameter is, where it's a type and a name and nothing more.
    const fn plain_pair(self) -> Option<NoteId> {
        match self {
            Self::Case => Some(NoteId::ACaseField),
            Self::Tag => Some(NoteId::ATagParameter),
            Self::Lambda => Some(NoteId::ALambdasParameter),
            _ => None,
        }
    }

    /// Whether its list, where it's written, holds at least one.
    const fn holds_one(self) -> bool {
        matches!(self, Self::Case | Self::Tag)
    }

    /// What its list holds, as the error for a `,` with none before it names it.
    const fn item(self) -> NoteId {
        match self {
            Self::Case => NoteId::AField,
            _ => NoteId::AParameter,
        }
    }

    /// Whose parameter takes no attributes, as a message names it.
    const fn refuses_attributes(self) -> Option<NoteId> {
        match self {
            Self::Function => Some(NoteId::AFunction),
            Self::Component => Some(NoteId::AComponent),
            Self::Page => Some(NoteId::APage),
            Self::Layout => Some(NoteId::ALayout),
            Self::Lambda => Some(NoteId::ALambda),
            Self::Case | Self::Tag => None,
        }
    }
}

/// `<T, U>` after the name being declared: at least one name.
pub(super) fn parse_type_param_list(p: &mut Parser<'_>) {
    let _ = p.nested(Nest::TypeArgs, |p| {
        let from = p.checkpoint();
        let m = p.start();
        p.bump(); // `<`
        loop {
            if p.at(SyntaxKind::COMMA) {
                skip_extra_commas(p, NoteId::ATypeParameter);
                if p.at(SyntaxKind::GT) {
                    break;
                }
            }
            let param = p.start();
            parse_name_def(p);
            // A parameter that took no token is none: its error stands at the token.
            param.complete_unless_empty(p, SyntaxKind::TYPE_PARAM);
            if !p.eat(SyntaxKind::COMMA) || p.at(SyntaxKind::GT) {
                break;
            }
        }
        if !p.at(SyntaxKind::GT) && !skip_string_left_open(p) {
            if !p.found_mistake_since(from) {
                p.error_expected(token(">"));
            }
            skip_to_gt(p);
        }
        p.eat(SyntaxKind::GT);
        m.complete(p, SyntaxKind::TYPE_PARAM_LIST);
    });
}

/// Skips what a list of type parameters can't hold, like the bound of `<T extends Animal>`, up to
/// its `>` on the line, or to where the header goes on.
fn skip_to_gt(p: &mut Parser<'_>) {
    let err = p.start();
    while !(matches!(
        p.current(),
        SyntaxKind::GT | SyntaxKind::L_PAREN | SyntaxKind::L_BRACE | SyntaxKind::EQ
    ) || p.at_line_item_end())
    {
        p.skip_construct();
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}

/// `( params )` of a declaration, whose name is at `owner`. Returns whether the list was opened
/// and closed: without one, a `{` missing after it is the same mistake.
pub(super) fn parse_param_list(
    p: &mut Parser<'_>,
    site: ParamSite,
    owner: Option<TextRange>,
) -> bool {
    if !p.at(SyntaxKind::L_PAREN) {
        if !skip_string_left_open(p) {
            p.error_expected(token("("));
        }
        return false;
    }
    let from = p.checkpoint();
    let empty = p.nth(1) == SyntaxKind::R_PAREN;
    let closed = parse_params(p, site.item(), |p| parse_param(p, site));
    if empty
        && site.holds_one()
        && let (Some(name), Some(parens)) = (owner, p.span_since(from))
    {
        p.error_at(Code::S111, parens, [p.quote(name)]);
    }
    closed
}

/// `( params )` of a lambda. Before it's known for one, its `(` could as well start a value, so a
/// `...` in it, in a file, is reported as one where a value goes.
pub(crate) fn parse_lambda_param_list(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::L_PAREN) {
        p.error_expected(token("("));
        return;
    }
    parse_params(p, ParamSite::Lambda.item(), |p| {
        if p.refused_placeholder_at(0) {
            p.refuse_placeholder();
        } else {
            parse_param(p, ParamSite::Lambda);
        }
    });
}

/// The list at the `(` of what `expected` names, each read with `param`. Returns whether it's
/// closed.
fn parse_params(p: &mut Parser<'_>, expected: NoteId, param: impl Fn(&mut Parser<'_>)) -> bool {
    let closed = p.nested(Nest::Paren, |p| {
        let m = p.start();
        p.bump(); // `(`
        let mut end = ListItemEnd::End;
        while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
            if p.at(SyntaxKind::FAT_ARROW)
                || (p.at(SyntaxKind::L_BRACE) && !at_taken_apart_param(p))
            {
                break;
            }
            if p.at(SyntaxKind::COMMA) {
                skip_extra_commas(p, expected);
                continue;
            }
            end = p.list_item(SyntaxKind::R_PAREN, &param);
            if end != ListItemEnd::Next {
                break;
            }
        }
        let closed = p.close_list(end);
        m.complete(p, SyntaxKind::PARAM_LIST);
        closed
    });
    // A list nested too deep is skipped whole, with its own error.
    closed.unwrap_or(true)
}

/// One parameter: its type and name, then its value or, for a function's, its own parameters
/// (`void mark(boolean done)`).
fn parse_param(p: &mut Parser<'_>, site: ParamSite) {
    let m = p.start();
    if p.at(SyntaxKind::L_BRACE) {
        parse_taken_apart_param(p);
        m.complete(p, SyntaxKind::ERROR);
        return;
    }
    let from = p.checkpoint();
    if let Some(attributes) = parse_attributes(p)
        && let Some(owner) = site.refuses_attributes()
        && !p.found_mistake_since(from)
    {
        p.error_at(Code::S110, attributes, [note(owner), p.quote(attributes)]);
        if matches!(p.current(), SyntaxKind::COMMA | SyntaxKind::R_PAREN) {
            m.complete(p, SyntaxKind::PARAM); // `f(@owner)`: there's no more of it to read
            return;
        }
    }
    let typed = parse_typed_name(p, true);
    let at_more = matches!(p.current(), SyntaxKind::L_PAREN | SyntaxKind::EQ);
    match site.plain_pair() {
        Some(pair) if at_more => refuse_more_than_a_pair(p, pair, typed.as_ref()),
        _ => parse_param_end(p),
    }
    skip_string_left_open(p);
    // A parameter that took no token is none: its error stands at the token.
    m.complete_unless_empty(p, SyntaxKind::PARAM);
}

/// What may follow a parameter's name: its own parameters, or its value.
fn parse_param_end(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::L_PAREN) {
        parse_param_list(p, ParamSite::Function, None);
    } else if p.eat(SyntaxKind::EQ) {
        expr::expect_expr_after(p, "=");
    }
}

/// Reads, in an error node, the default or the parameters written after a `pair` that takes
/// neither, at the cursor, and reports them unless they have a mistake of their own. `typed` is
/// the pair, if it has a name.
pub(super) fn refuse_more_than_a_pair(p: &mut Parser<'_>, pair: NoteId, typed: Option<&TypedName>) {
    let at_params = p.at(SyntaxKind::L_PAREN);
    let function = match typed {
        Some(typed) if at_params => Some(function_type(p, typed)),
        _ => None,
    };
    let from = p.checkpoint();
    let err = p.start();
    parse_param_end(p);
    err.complete(p, SyntaxKind::ERROR);
    let Some(range) = p.span_since(from) else {
        return;
    };
    if p.found_mistake_since(from) {
        return;
    }
    let what = if at_params {
        NoteId::ParametersOfItsOwn
    } else {
        NoteId::ADefaultValue
    };
    let fix = match function {
        Some(function) => Arg::Note(
            NoteId::GiveItAFunctionType,
            [Arg::Text(function.into())].into(),
        ),
        None => remove_it(p, range),
    };
    p.error_at(Code::S109, range, [note(pair), note(what), fix]);
}

/// The most parameters whose types a message writes out.
const MOST_TYPES: usize = 6;

/// The pair that `typed`, with its own parameters at the cursor, is meant to be: `void
/// changed(number v)` is `(number) => void changed`.
fn function_type(p: &mut Parser<'_>, typed: &TypedName) -> String {
    let params = param_types(p).unwrap_or_else(|| "number".to_owned());
    let name = &p.text()[typed.name];
    format!("({params}) => {} {name}", typed.type_text(p))
}

/// The types in the parameter list at the cursor, `number, string` of `(number a, string b)`, if
/// it holds nothing else.
fn param_types(p: &mut Parser<'_>) -> Option<String> {
    let mut types = Vec::new();
    let mut n = 1;
    while p.nth(n) != SyntaxKind::R_PAREN {
        let (end, ty) = type_at(p, n)?;
        types.push(ty);
        n = end + usize::from(p.nth(end) == SyntaxKind::NAME);
        match p.nth(n) {
            SyntaxKind::COMMA if types.len() < MOST_TYPES => n += 1,
            SyntaxKind::R_PAREN => {}
            _ => return None,
        }
    }
    Some(types.join(", "))
}

/// The fix that removes the text in `range`.
pub(super) fn remove_it(p: &Parser<'_>, range: TextRange) -> Arg {
    Arg::Note(NoteId::RemoveIt, [p.quote(range)].into())
}

/// Whether the `{` at the cursor, where a parameter goes, takes one apart as JavaScript does,
/// `{ a, b: c, d = 1 }`, rather than starting the body after a `)` left out: names alone stand in
/// it, with the names and simple values given them, and what follows a parameter follows it.
fn at_taken_apart_param(p: &mut Parser<'_>) -> bool {
    let mut n = 1;
    while matches!(
        p.nth(n),
        SyntaxKind::NAME
            | SyntaxKind::COMMA
            | SyntaxKind::COLON
            | SyntaxKind::EQ
            | SyntaxKind::NUMBER
            | SyntaxKind::KW_TRUE
            | SyntaxKind::KW_FALSE
            | SyntaxKind::KW_NULL
            | SyntaxKind::PLACEHOLDER
    ) {
        n += 1;
    }
    p.nth(n) == SyntaxKind::R_BRACE
        && matches!(
            p.nth(n + 1),
            SyntaxKind::R_PAREN | SyntaxKind::COMMA | SyntaxKind::COLON | SyntaxKind::EQ
        )
}

/// `{ a, b }`, with the `: Props` and the value TypeScript lets follow it: one error.
fn parse_taken_apart_param(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    p.skip_construct();
    if let Some(braces) = p.span_since(from) {
        p.error_at(Code::S108, braces, [p.quote(braces)]);
    }
    if p.eat(SyntaxKind::COLON) && p.at(SyntaxKind::L_BRACE) {
        p.skip_construct(); // `{ a }: { a: string }`
    }
    while !(matches!(
        p.current(),
        SyntaxKind::COMMA | SyntaxKind::L_BRACE | SyntaxKind::FAT_ARROW | SyntaxKind::EOF
    ) || p.at_enclosing_close_bracket())
    {
        p.skip_construct();
    }
}
