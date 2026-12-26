//! The lists in a declaration's header: type parameters, and the parameters of a function, a
//! component, a page, a layout, a lambda, a union's case and a `tag`.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S109, S110, S111, S202},
    words,
};

use crate::SyntaxKind;
use crate::ast::ClauseKeyword;
use crate::parser::ahead::code_at;
use crate::parser::decls::lists::parse_fields;
use crate::parser::decls::script_function::{TypeParams, skip_to, type_params_at};
use crate::parser::decls::self_param::eat_self_param;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::typed_name::{TypedName, parse_typed_name};
use crate::parser::decls::{parse_attributes, parse_name_def};
use crate::parser::foreign::{
    Place, Takes, fills_a_message, join_type_errors, list_to_write, parse_type_in_a_mistake,
    type_at,
};
use crate::parser::parts::Params;
use crate::parser::type_scan::TypeNames;
use crate::parser::{ListItemEnd, Missing, Nest, Parser, expr, parts};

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

    /// The word that declares it and what it's called, where its body is markup.
    pub(super) const fn of_markup(self) -> Option<(&'static str, NoteId)> {
        match self {
            Self::Component => Some(("component", NoteId::AComponent)),
            Self::Page => Some(("page", NoteId::APage)),
            Self::Layout => Some(("layout", NoteId::ALayout)),
            _ => None,
        }
    }

    /// Whether its list, where it's written, holds at least one.
    const fn holds_one(self) -> bool {
        matches!(self, Self::Case | Self::Tag)
    }

    /// What its list holds, as the error for a `,` with none before it names it.
    const fn item(self) -> &'static str {
        match self {
            Self::Case => "field",
            _ => "parameter",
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

/// `<T, U>` after the name being declared: at least one name. Where one has a bound or a default,
/// as in other languages, it returns what's written, and the caller says what to write instead:
/// that depends on what's declared.
#[must_use]
pub(super) fn parse_type_param_list<'a>(p: &mut Parser<'a>) -> Option<TypeParams<'a>> {
    let start = p.nth_offset(0);
    let open = code_at(p, start);
    let written = type_params_at(p, open)
        .map(|(written, _)| written)
        .filter(|written| written.refused().next().is_some());
    let mut parts = written.iter().flat_map(TypeParams::iter).peekable();
    let read = p.nested(Nest::TypeArgs, |p| {
        let from = p.checkpoint();
        let m = p.start();
        p.bump(); // `<`
        loop {
            if p.at(SyntaxKind::COMMA) {
                p.skip_extra_commas();
                if p.at(SyntaxKind::GT) {
                    break;
                }
            }
            let at = p.nth_offset(0);
            let part = parts.next_if(|part| part.start == at);
            if let Some(part) = part {
                skip_to(p, part.name.start().into());
            }
            let param = p.start();
            parse_name_def(p);
            // A parameter that took no token is none: its error stands at the token.
            param.complete_unless_empty(p, SyntaxKind::TYPE_PARAM);
            if let Some(refused) = part.and_then(|part| part.refused) {
                skip_to(p, refused.end().into());
            }
            if !p.eat(SyntaxKind::COMMA) || p.at(SyntaxKind::GT) {
                break;
            }
        }
        if !p.at(SyntaxKind::GT) && !skip_string_left_open(p) {
            if written.is_none() && !p.found_mistake_since(from) {
                p.error_expected(Missing::Sign(">"));
            }
            skip_to_gt(p);
        }
        p.eat(SyntaxKind::GT);
        m.complete(p, SyntaxKind::TYPE_PARAM_LIST);
    });
    // A list nested too deep is skipped whole, with its own error.
    read.ok().and(written)
}

/// [`parse_type_param_list`] in front of a function's name, as Java and Kotlin have it. The error for that
/// function is about it too.
pub(crate) fn parse_type_params_before_name(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    let _ = parse_type_param_list(p);
    p.repeat_errors_since(from);
}

/// Skips what a list of type parameters can't hold, up to its `>` on the line, or to where the
/// header goes on.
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
        if !lacks_its_parens(p, site, owner) && !skip_string_left_open(p) {
            p.error_expected(Missing::Sign("("));
        }
        return false;
    }
    let from = p.checkpoint();
    let empty = p.nth(1) == SyntaxKind::R_PAREN;
    let closed = parse_params(p, |p| parse_param(p, site, owner));
    // A function's header has one error for all of its types.
    if site != ParamSite::Function {
        join_type_errors(p, from);
    }
    if empty
        && site.holds_one()
        && let (Some(name), Some(parens)) = (owner, p.span_since(from))
    {
        let message = S111 {
            name: p.quote(name),
        };
        p.error_with_fix(message, parens, "");
    }
    closed
}

/// Reports the page, the component or the function `owner` whose body or clauses come right behind its
/// name, with no `( )`. Returns whether it's one.
fn lacks_its_parens(p: &mut Parser<'_>, site: ParamSite, owner: Option<TextRange>) -> bool {
    let is_header_right = p.at(SyntaxKind::L_BRACE)
        || (p.at(SyntaxKind::NAME) && ClauseKeyword::from_text(p.current_text()).is_some());
    let Some(name) = owner.filter(|_| is_header_right) else {
        return false;
    };
    let kind = match site {
        ParamSite::Component => "component",
        ParamSite::Page => "page",
        ParamSite::Function => {
            // With its return type.
            let before = p.text()[..usize::from(name.start())].trim_end();
            before
                .rfind("function")
                .map_or("function", |at| &before[at..])
        }
        _ => return false,
    };
    let place = p.place_of_missing();
    let message = S202::ParenthesesAfterAName {
        kind,
        name: p.quote(name.cover(place)),
    };
    p.error_missing_here(message);
    p.fix_last_error_by_adding("()");
    true
}

/// The fields of the union's case `owner` in the braces at the cursor, which other languages have there
/// in place of parentheses.
pub(super) fn parse_fields_in_braces(p: &mut Parser<'_>, owner: TextRange) {
    let _ = p.nested(Nest::Block, |p| {
        let m = p.start();
        p.bump(); // `{`
        parse_fields(p, SyntaxKind::R_BRACE, |p| {
            parse_param(p, ParamSite::Case, Some(owner));
        });
        p.expect_close();
        m.complete(p, SyntaxKind::PARAM_LIST);
    });
}

/// `( params )` of a lambda. Before it's known for one, its `(` could as well start a value, so a
/// `...` alone in it, in a file, is reported as one where a value goes.
pub(crate) fn parse_lambda_param_list(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::L_PAREN) {
        p.error_expected(Missing::Sign("("));
        return;
    }
    parse_params(p, |p| {
        if p.refused_placeholder_at(0) && !at_rest(p) {
            p.refuse_placeholder();
        } else {
            parse_param(p, ParamSite::Lambda, None);
        }
    });
}

/// The list at the `(`, each of its items read with `param`. Returns whether it's closed.
fn parse_params(p: &mut Parser<'_>, param: impl Fn(&mut Parser<'_>)) -> bool {
    let closed = p.nested(Nest::Paren, |p| {
        let m = p.start();
        p.bump(); // `(`
        let mut end = ListItemEnd::End;
        while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
            let at_body = p.at(SyntaxKind::L_BRACE) && !parts::at_param(p) && !at_type_in_braces(p);
            if at_body || p.at(SyntaxKind::FAT_ARROW) {
                break;
            }
            if p.at(SyntaxKind::COMMA) {
                p.skip_extra_commas();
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

/// Whether the braces at the cursor are a parameter's type, as TypeScript writes one: `{ id: string }
/// user`. A body has no name after it.
fn at_type_in_braces(p: &mut Parser<'_>) -> bool {
    type_at(p, 0, TypeNames::Foreign)
        .is_some_and(|ty| p.nth(ty.end) == SyntaxKind::NAME && !p.nth_break_before(ty.end))
}

/// One parameter of what's called `owner`: its type and name, then its value or, for a function's,
/// its own parameters (`void mark(boolean done)`).
fn parse_param(p: &mut Parser<'_>, site: ParamSite, owner: Option<TextRange>) {
    if at_rest(p) {
        let dots = p.start();
        p.bump_dots(Some(words::Place::Parameter));
        dots.complete(p, SyntaxKind::ERROR);
    } else if eat_rest_of_java(p) {
        return;
    }
    if site == ParamSite::Function && eat_self_param(p) {
        return;
    }
    let m = p.start();
    if parts::at_param(p) {
        let advice = site
            .of_markup()
            .and_then(|(word, _)| parameter_for_each(p, word, owner));
        parts::parse_param(p, advice);
        m.complete(p, SyntaxKind::ERROR);
        return;
    }
    let from = p.checkpoint();
    if let Some(attributes) = parse_attributes(p)
        && let Some(owner) = site.refuses_attributes()
        && !p.found_mistake_since(from)
    {
        p.error_at(
            S110 {
                of: owner,
                attribute: p.quote(attributes),
            },
            attributes,
        );
        if matches!(p.current(), SyntaxKind::COMMA | SyntaxKind::R_PAREN) {
            m.complete(p, SyntaxKind::PARAM); // `f(@owner)`: there's no more of it to read
            return;
        }
    }
    let place = match site.plain_pair() {
        Some(_) => Place::Alone,
        None => Place::WithDefault(Takes::AnyType),
    };
    let typed = if site.plain_pair() != Some(NoteId::ACaseField) && p.at(SyntaxKind::KW_MUT) {
        refuse_mut(p);
        None
    } else {
        parse_typed_name(p, place, true, site.item())
    };
    let at_more = matches!(p.current(), SyntaxKind::L_PAREN | SyntaxKind::EQ);
    match site.plain_pair() {
        Some(pair) if at_more => refuse_more_than_a_pair(p, pair, typed.as_ref()),
        _ => parse_param_end(p),
    }
    skip_string_left_open(p);
    // A parameter that took no token is none: its error stands at the token.
    m.complete_unless_empty(p, SyntaxKind::PARAM);
}

/// Whether JavaScript's `...` stands at the cursor in front of a parameter that gathers the rest. One with
/// nothing behind it stands for parameters left out.
fn at_rest(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::PLACEHOLDER)
        && !matches!(
            p.nth(1),
            SyntaxKind::COMMA | SyntaxKind::R_PAREN | SyntaxKind::EOF
        )
}

/// Takes Java's `string... rest`, where it stands at the cursor.
fn eat_rest_of_java(p: &mut Parser<'_>) -> bool {
    let at_one = type_at(p, 0, TypeNames::Any).is_some_and(|ty| {
        p.nth(ty.end) == SyntaxKind::PLACEHOLDER && p.nth(ty.end + 1) == SyntaxKind::NAME
    });
    if at_one {
        let param = p.start();
        let _ = parse_type_in_a_mistake(p);
        p.bump_dots(Some(words::Place::Parameter));
        parse_name_def(p);
        param.complete(p, SyntaxKind::ERROR);
    }
    at_one
}

/// Reports the `mut` before a parameter, which a function can't change. The type and the name after it
/// aren't read: the list skips them.
fn refuse_mut(p: &mut Parser<'_>) {
    let word = p.current_range();
    let with_blanks = TextRange::new(word.start(), p.nth_range(1).start());
    p.error_with_unsafe_fix(S020::MutInFrontOfAParameter {}, word, with_blanks, "");
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// What to write for the props taken apart at the cursor, in a `word` called `owner`. `None` where
/// they're the items of a list, or have no names to tell.
fn parameter_for_each(p: &mut Parser<'_>, word: &str, owner: Option<TextRange>) -> Option<Arg> {
    let Params { text, types_in } = parts::params_for_props(p)?;
    let name = owner.map_or("Card", |owner| &p.text()[owner]);
    let header = Arg::Text(format!("{word} {name}({text})").into());
    Some(match types_in {
        Some(ty) => Arg::Note(
            NoteId::WriteAParameterForEachWithTypesFrom,
            [header, Arg::Text(ty.into())].into(),
        ),
        None => Arg::Note(NoteId::WriteAParameterForEach, [header].into()),
    })
}

/// What may follow a parameter's name: its own parameters, or its value.
pub(super) fn parse_param_end(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::L_PAREN) {
        parse_param_list(p, ParamSite::Function, None);
    } else if p.eat(SyntaxKind::EQ) {
        expr::expect_expr_after(p, "=");
    }
}

/// Reads, in an error node, the default or the parameters written after a `pair` that takes
/// neither, at the cursor, and reports them unless they have a mistake of their own. The `:` of a
/// `:=` is part of the default. `typed` is the pair, if it has a name.
pub(super) fn refuse_more_than_a_pair(p: &mut Parser<'_>, pair: NoteId, typed: Option<&TypedName>) {
    let at_params = p.at(SyntaxKind::L_PAREN);
    let function = match typed {
        Some(typed) if at_params => Some(function_type(p, typed)),
        _ => None,
    };
    let operator = p.current_range();
    let colon = p
        .last_token_range()
        .filter(|&last| !at_params && &p.text()[last] == ":");
    let from = p.checkpoint();
    let err = p.start();
    parse_param_end(p);
    err.complete(p, SyntaxKind::ERROR);
    let Some(mut range) = p.span_since(from) else {
        return;
    };
    if p.found_mistake_since(from) {
        return;
    }
    if let Some(colon) = colon {
        p.make_part_of_error([colon.cover(operator)]);
        range = colon.cover(range);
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
    p.error_at(
        S109 {
            kind: pair,
            what,
            fix,
        },
        range,
    );
}

/// The pair that `typed`, with its own parameters at the cursor, is meant to be: `void
/// changed(number v)` is `(number) => void changed`.
fn function_type(p: &mut Parser<'_>, typed: &TypedName) -> String {
    let params = param_types(p).unwrap_or_else(|| "number".to_owned());
    let name = &p.text()[typed.name];
    format!("({params}) => {} {name}", typed.type_text(p))
}

/// The types in the parameter list at the cursor, `number, string` of `(number a, string b)`, or as
/// many as a message has room for, if it holds nothing else.
fn param_types(p: &mut Parser<'_>) -> Option<String> {
    let mut types = Vec::new();
    let mut n = 1;
    while p.nth(n) != SyntaxKind::R_PAREN && !fills_a_message(&types) {
        let ty = type_at(p, n, TypeNames::Foreign)?;
        types.push(ty.in_laros_leaving_any_out(p).text);
        n = ty.end + usize::from(p.nth(ty.end) == SyntaxKind::NAME);
        match p.nth(n) {
            SyntaxKind::COMMA => n += 1,
            SyntaxKind::R_PAREN => {}
            _ => return None,
        }
    }
    Some(list_to_write(&types, ", "))
}

/// The fix that removes the text in `range`.
pub(super) fn remove_it(p: &Parser<'_>, range: TextRange) -> Arg {
    Arg::Note(NoteId::RemoveIt, [p.quote(range)].into())
}
