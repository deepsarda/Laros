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

mod props;

use std::cell::OnceCell;

use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at, is_tag_after_lt};
use crate::parser::decls::params::{ParamSite, parse_param_list, parse_type_param_list};
use crate::parser::decls::parse_name_def;
use crate::parser::decls::script_function::{
    ScriptFunction, constant_function_at, declared_at, end_of_function, parse_names_alone, skip_to,
    type_params_of,
};
use crate::parser::stmt::{self, StmtList};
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
    let is_async = p.nth_is_contextual_kw(word, "async");
    let word = word + usize::from(is_async);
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
        SyntaxKind::NAME if !is_async => {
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
    let is_routes_own = default || exported.is_name(p, name);
    Some(ReactComponent {
        site: in_file
            .filter(|_| is_routes_own)
            .unwrap_or(ParamSite::Component),
        function,
        body,
    })
}

/// The name that a file's `export default Name` exports, which is looked for once, when it's asked
/// for first.
#[derive(Debug, Default)]
pub(super) struct DefaultExport<'a>(OnceCell<Option<&'a str>>);

impl<'a> DefaultExport<'a> {
    fn is_name(&self, p: &Parser<'a>, name: &str) -> bool {
        let exported = self.0.get_or_init(|| {
            let (_, after) = p.text().split_once("export default ")?;
            let end = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
            Some(&after[..end.unwrap_or(after.len())])
        });
        *exported == Some(name)
    }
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
    let mut depth = 0usize;
    loop {
        match token.kind {
            SyntaxKind::EOF => return false,
            // A `<` compares only after a value on its line.
            SyntaxKind::LT
                if (token.break_before
                    || before == SyntaxKind::KW_RETURN
                    || !before.can_end_statement())
                    && is_tag_after_lt(p, token.end) =>
            {
                return true;
            }
            SyntaxKind::L_BRACE | SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => depth += 1,
            SyntaxKind::R_BRACE | SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET => {
                if depth == 0 || (depth == 1 && in_braces) {
                    return false;
                }
                depth -= 1;
            }
            _ if depth == 0 && (token.kind == SyntaxKind::SEMI || token.starts_another(before)) => {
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
                continue;
            }
            _ => {}
        }
        before = token.kind;
        token = code_at(p, token.end);
    }
}

/// Whether `token` starts a line as a file's next item does, a component written as in React among
/// them, and no statement of one's body.
fn starts_another_item(p: &Parser<'_>, token: Ahead) -> bool {
    match token.kind {
        SyntaxKind::KW_IMPORT | SyntaxKind::KW_EXPORT | SyntaxKind::KW_FUNCTION => true,
        SyntaxKind::NAME => {
            matches!(
                &p.text()[token.start..token.end],
                "const" | "let" | "var" | "async"
            ) && {
                let next = code_at(p, token.end);
                next.kind == SyntaxKind::KW_FUNCTION
                    || p.text()[next.start..].starts_with(|c: char| c.is_ascii_uppercase())
            }
        }
        _ => false,
    }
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
            parse_type_param_list(p);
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
    let types = type_params_of(p, &component.function);
    let export = if p.at(SyntaxKind::KW_EXPORT) {
        "export "
    } else {
        ""
    };
    let of_markup = component.site.of_markup();
    let (word, what) = of_markup.unwrap_or(("component", NoteId::AComponent));
    let params = props.params;
    let header = format!("{export}{word} {}{types}({})", &p.text()[name], params.text);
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
    let header = Arg::Text(header.into());
    [p.quote(name), note(what), header, types_in, read]
}
