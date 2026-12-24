//! A component written as in React: a function, or a lambda in a constant, that gives markup
//! (Language specification → Declarations → The order of parts).
//!
//! ```text
//! export default function Card({ title }) { return <p>@{title}</p> }
//! const Card: React.FC<Props> = ({ title }) => <p>@{title}</p>
//! ```
//!
//! It's one mistake, with one error over its header. **It's read as the component it is**, a
//! `COMPONENT_DECL` with its name, its parameters and its body, so a `<Card />` elsewhere finds it
//! and its markup is read as markup. The words that Laros doesn't have are error nodes in it.
//!
//! One written as a [class](class) has the same error.

mod class;
mod props;

pub(crate) use self::class::{class_at, parse_class};

use std::cell::OnceCell;

use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::params::{ParamSite, parse_param_list, parse_type_param_list};
use crate::parser::decls::parse_name_def;
use crate::parser::decls::react::props::Props;
use crate::parser::decls::script_function::{
    ScriptFunction, constant_function_at, declared_at, end_of_function, kept_function_at,
    parse_names_alone, skip_to, type_params_of,
};
use crate::parser::decls::words_before::words_before_kept_function;
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::{self, StmtList};
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Parser, note};

/// A component written as in React, read ahead of the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) struct ReactComponent {
    /// What it is in Laros: a component, a page or a layout.
    site: ParamSite,
    function: ScriptFunction,
    /// The first token of its body.
    body: Ahead,
}

/// The component written as in React that starts at the cursor, where an item of a file does.
/// `exported` is the file's.
pub(super) fn component_at<'a>(
    p: &mut Parser<'a>,
    exported: &DefaultExport<'a>,
) -> Option<ReactComponent> {
    let export = usize::from(p.at(SyntaxKind::KW_EXPORT));
    let default = export == 1 && p.nth_is_contextual_kw(1, "default");
    let word = export + usize::from(default);
    let word = word + words_before_kept_function(p, word);
    if !is_component_name(p, word + 1) {
        return None;
    }
    let function = match p.nth(word) {
        // One with its return type there, before its name, is a function of Laros's, whose name
        // starts with the wrong letter.
        SyntaxKind::KW_FUNCTION => {
            let name = p.nth_range(word + 1);
            declared_at(p, name)?
        }
        SyntaxKind::NAME => {
            constant_function_at(p, word).filter(|function| function.callback_end.is_none())?
        }
        _ => return None,
    };
    let body = function.body?;
    let in_file = site_of_file(p);
    if in_file.is_none() && !gives_markup(p, body) {
        return None;
    }
    let name = &p.text()[function.name];
    Some(ReactComponent {
        site: in_file
            .filter(|_| default || exported.is_name(p, name))
            .unwrap_or(ParamSite::Component),
        function,
        body,
    })
}

/// The name that a file's `export default Name` exports, which is looked for once, when it's asked
/// for first.
#[derive(Debug, Default)]
pub(crate) struct DefaultExport<'a>(OnceCell<Option<&'a str>>);

impl<'a> DefaultExport<'a> {
    fn is_name(&self, p: &mut Parser<'a>, name: &str) -> bool {
        *self.0.get_or_init(|| exported_by_default(p)) == Some(name)
    }
}

/// The name after the first `export default` at the file's top level that has one. The file is read
/// as code, past what its brackets and its elements hold.
fn exported_by_default<'a>(p: &mut Parser<'a>) -> Option<&'a str> {
    let text = p.text();
    let mut token = code_at(p, 0);
    let mut tags = TagStarts::default();
    while token.kind != SyntaxKind::EOF {
        if token.kind == SyntaxKind::KW_EXPORT {
            let default = code_at(p, token.end);
            let name = code_at(p, default.end);
            if &text[default.start..default.end] == "default" && name.kind == SyntaxKind::NAME {
                return Some(&text[name.start..name.end]);
            }
        }
        let (end, last) = if let Some(end) = p.end_of_element_in_code(token, &tags) {
            (end, SyntaxKind::SLASH_GT)
        } else if let Some(end) = end_of_brackets_at(p, token) {
            tags.pass(token.kind);
            (end, SyntaxKind::R_PAREN)
        } else {
            (token.end, token.kind)
        };
        tags.pass(last);
        token = code_at(p, end);
    }
    None
}

/// Where the brackets end that `token` opens, if it opens some and they close.
fn end_of_brackets_at(p: &mut Parser<'_>, token: Ahead) -> Option<usize> {
    let opens = matches!(
        token.kind,
        SyntaxKind::L_BRACE | SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET
    );
    opens.then(|| end_of_brackets(p, token.start)).flatten()
}

/// What a file whose name says so declares: a page, a layout or components.
pub(super) fn site_of_file(p: &Parser<'_>) -> Option<ParamSite> {
    let name = p.file().file_name().to_ascii_lowercase();
    match name.as_str() {
        "page.lr" | "not-found.lr" | "forbidden.lr" => Some(ParamSite::Page),
        "layout.lr" => Some(ParamSite::Layout),
        _ => name
            .ends_with(".component.lr")
            .then_some(ParamSite::Component),
    }
}

/// Whether lookahead token `n` is a name as a component has.
fn is_component_name(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME && p.nth_text(n).starts_with(|c: char| c.is_ascii_uppercase())
}

/// Whether the body that starts with `first` has markup in it. A function in it has its own.
///
/// The body is read as code up to there. One that's never closed ends where another component may
/// start, so no text is read for more than one of them.
fn gives_markup(p: &mut Parser<'_>, first: Ahead) -> bool {
    let in_braces = first.kind == SyntaxKind::L_BRACE;
    let indent = p.line_indent_width(first.start);
    let (mut token, mut before) = (first, SyntaxKind::FAT_ARROW);
    let mut tags = TagStarts::after(before);
    // The brackets open there.
    let mut open = Vec::new();
    loop {
        match token.kind {
            SyntaxKind::EOF => return false,
            SyntaxKind::LT if tags.starts_with(p, token) => return true,
            SyntaxKind::L_BRACE | SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => {
                open.push(token.kind);
            }
            SyntaxKind::R_BRACE | SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET => {
                if open.pop().is_none() || (open.is_empty() && in_braces) {
                    return false;
                }
            }
            _ if open.is_empty()
                && (token.kind == SyntaxKind::SEMI || token.starts_another(before)) =>
            {
                return false;
            }
            // Only braces hold a declaration, so the body on the line before this one is broken.
            _ if !token.break_before
                && open.last() != Some(&SyntaxKind::L_BRACE)
                && declares_component(p, token)
                && keeps_function(p, token) =>
            {
                return false;
            }
            _ if token.break_before
                && p.line_indent_width(token.start) <= indent
                && starts_another_item(p, token) =>
            {
                return false;
            }
            SyntaxKind::KW_FUNCTION => {
                let Some(end) = end_of_function(p, token) else {
                    return false;
                };
                (token, before) = (code_at(p, end), SyntaxKind::R_BRACE);
                tags.pass(before);
                continue;
            }
            _ => {}
        }
        before = token.kind;
        tags.pass(before);
        token = code_at(p, token.end);
    }
}

/// Whether `token` starts a line as a file's next item does, a component written as in React among
/// them, and no statement of one's body.
fn starts_another_item(p: &Parser<'_>, token: Ahead) -> bool {
    match token.kind {
        SyntaxKind::KW_IMPORT | SyntaxKind::KW_EXPORT | SyntaxKind::KW_FUNCTION => true,
        SyntaxKind::NAME => {
            declares_component(p, token)
                || (&p.text()[token.start..token.end] == "async"
                    && code_at(p, token.end).kind == SyntaxKind::KW_FUNCTION)
        }
        _ => false,
    }
}

/// Whether `token` is the word of a constant called as a component is, `const Card`.
fn declares_component(p: &Parser<'_>, token: Ahead) -> bool {
    matches!(&p.text()[token.start..token.end], "const" | "let" | "var") && {
        let next = code_at(p, token.end);
        p.text()[next.start..].starts_with(|c: char| c.is_ascii_uppercase())
    }
}

/// Whether the constant whose word is `token` keeps a function: `const Card = ({ title }) => …`.
fn keeps_function(p: &mut Parser<'_>, token: Ahead) -> bool {
    let name = code_at(p, token.end);
    name.kind == SyntaxKind::NAME
        && kept_function_at(p, range_usize(name.start, name.end)).is_some()
}

/// Reads the `component` at the cursor into the node open around it, and returns that node's kind.
pub(super) fn parse_component(p: &mut Parser<'_>, component: ReactComponent) -> SyntaxKind {
    let ReactComponent {
        site,
        function,
        body,
    } = component;
    let ScriptFunction { name, params, .. } = function;
    let args = message(p, component);
    let header = p.checkpoint();
    let ctx = p.ctx().quiet();
    p.with_ctx(ctx, |p| {
        p.eat(SyntaxKind::KW_EXPORT);
        skip_to(p, name.start().into());
        parse_name_def(p);
        if let Some(open) = function.type_params {
            skip_to(p, open.start);
            let _ = parse_type_param_list(p);
        }
        skip_to(p, params.start);
        match props::names_alone(p, params) {
            Some(end) => parse_names_alone(p, end),
            None => {
                parse_param_list(p, site, None);
            }
        }
        skip_to(p, body.start);
    });
    if let Some(header) = p.span_since(header) {
        p.error_over(Code::S179, header, args);
    }
    if p.at(SyntaxKind::L_BRACE) {
        stmt::parse_react_body(p);
    } else {
        let block = p.start();
        stmt::parse_stmt(p, StmtList::UiBody);
        block.complete_unless_empty(p, SyntaxKind::BLOCK);
    }
    match site {
        ParamSite::Page => SyntaxKind::PAGE_DECL,
        ParamSite::Layout => SyntaxKind::LAYOUT_DECL,
        _ => SyntaxKind::COMPONENT_DECL,
    }
}

/// What the error for `component` says.
fn message(p: &mut Parser<'_>, component: ReactComponent) -> [Arg; 5] {
    let name = component.function.name;
    let props = props::props_of(p, component);
    let types = type_params_of(p, &component.function).names();
    let header = Header {
        site: component.site,
        is_exported: p.at(SyntaxKind::KW_EXPORT),
        name: &p.text()[name],
        types: &types,
    };
    header.message(p.quote(name), props)
}

/// The header of a component, to be written in Laros.
#[derive(Debug)]
struct Header<'a> {
    site: ParamSite,
    is_exported: bool,
    name: &'a str,
    /// Its type parameters, `<T>`, or nothing.
    types: &'a str,
}

impl Header<'_> {
    /// What the error says for a component with it and these `props`, which is `called` so.
    fn message(&self, called: Arg, props: Props) -> [Arg; 5] {
        let export = if self.is_exported { "export " } else { "" };
        let of_markup = self.site.of_markup();
        let (word, what) = of_markup.unwrap_or(("component", NoteId::AComponent));
        let params = props.params;
        let (name, types) = (self.name, self.types);
        // Each layout places its page (Language specification → Markup → Slots, rule 6).
        let list = if self.site == ParamSite::Layout && params.text.is_empty() {
            "Markup children"
        } else {
            &params.text
        };
        let header = format!("{export}{word} {name}{types}({list})");
        let types_in = match params.types_in {
            Some(ty) => Arg::Note(NoteId::EachTypeFrom, [Arg::Text(ty.into())].into()),
            None => Arg::Text("".into()),
        };
        let read = match props.read {
            Some(read) => Arg::Note(
                NoteId::AndThePropAlone,
                read.map(|text| Arg::Text(text.into())).into(),
            ),
            None => Arg::Text("".into()),
        };
        [called, note(what), Arg::Text(header.into()), types_in, read]
    }
}
