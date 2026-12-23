//! What a component written as in React takes, for the message that writes out its header in Laros:
//! its type parameters, and a parameter for each of its props.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::react::ReactComponent;
use crate::parser::parts::{Params, Prop, PropTypes, end_of_brackets, props_at, types_after};

/// The longest list of parameters a message copies as it's written, in bytes.
const LONGEST_LIST: usize = 80;

/// How a component's props are written in Laros.
#[derive(Debug)]
pub(super) struct Props {
    pub(super) params: Params,
    /// One that the body reads from a `props`, by its name, and that name.
    pub(super) read: Option<[String; 2]>,
}

impl Props {
    /// The ones that `text` has, with nothing left out.
    const fn written(text: String) -> Self {
        Self {
            params: Params {
                text,
                types_in: None,
            },
            read: None,
        }
    }
}

/// The props of `component`.
pub(super) fn props_of(p: &mut Parser<'_>, component: ReactComponent) -> Props {
    let list = component.function.params;
    if list.kind != SyntaxKind::L_PAREN {
        let types = of_constant(p, component);
        return props_read(p, component, list, &types);
    }
    let first = code_at(p, list.end);
    match first.kind {
        SyntaxKind::R_PAREN => Props::written(String::new()),
        SyntaxKind::L_BRACE => {
            let mut types = types_after(p, first.start);
            if types.is_empty() {
                types = of_constant(p, component);
            }
            let props = props_at(p, first.start, &types);
            Props {
                params: Params::of(&props, &types),
                read: None,
            }
        }
        SyntaxKind::NAME if is_untyped(p, first) => {
            let mut colon = code_at(p, first.end);
            if colon.kind == SyntaxKind::QUESTION {
                colon = code_at(p, colon.end);
            }
            let mut types = PropTypes::default();
            if colon.kind == SyntaxKind::COLON {
                types = PropTypes::at(p, colon.end);
            }
            if types.is_empty() {
                types = of_constant(p, component);
            }
            props_read(p, component, first, &types)
        }
        _ => Props::written(written_list(p, list)),
    }
}

/// The types of the props in the type of `component`'s constant, `React.FC<{ title: string }>`.
fn of_constant<'a>(p: &mut Parser<'a>, component: ReactComponent) -> PropTypes<'a> {
    match component.function.constant_type {
        Some(ty) => PropTypes::at(p, ty),
        None => PropTypes::default(),
    }
}

/// Where the parameters at `params` end, when they're names with no type before them: `props`,
/// `(props)` or `(props: Props)`.
pub(super) fn names_alone(p: &mut Parser<'_>, params: Ahead) -> Option<usize> {
    if params.kind != SyntaxKind::L_PAREN {
        return Some(params.end);
    }
    let first = code_at(p, params.end);
    if first.kind == SyntaxKind::NAME && is_untyped(p, first) {
        end_of_brackets(p, params.start)
    } else {
        None
    }
}

/// Whether the name `param` is a parameter's with no type before it.
fn is_untyped(p: &Parser<'_>, param: Ahead) -> bool {
    matches!(
        code_at(p, param.end).kind,
        SyntaxKind::R_PAREN
            | SyntaxKind::COMMA
            | SyntaxKind::COLON
            | SyntaxKind::QUESTION
            | SyntaxKind::EQ
    )
}

/// The parameters of the list that opens with `open`, as they're written, which is as in Laros: a
/// `...rest` among them isn't.
fn written_list(p: &mut Parser<'_>, open: Ahead) -> String {
    let end = end_of_brackets(p, open.start).unwrap_or(open.end);
    let written = p.text().get(open.end..end - ")".len()).unwrap_or_default();
    if written.len() > LONGEST_LIST || written.contains('\n') || written.contains("...") {
        return "…".to_owned();
    }
    written.trim().to_owned()
}

/// The props that `component` has in its parameter `param`, `props`: the fields that `types` has,
/// and the ones its body reads that may be another's, `props.title`.
fn props_read(
    p: &mut Parser<'_>,
    component: ReactComponent,
    param: Ahead,
    types: &PropTypes<'_>,
) -> Props {
    let name = &p.text()[param.start..param.end];
    let body = body_text(p, component.body);
    let read = fields_read(body, name);
    let mut names: Vec<&str> = types.names().collect();
    if names.is_empty() || types.named().is_some() {
        for field in &read {
            if !names.contains(field) {
                names.push(field);
            }
        }
    }
    let props: Vec<Prop<'_>> = names
        .iter()
        .map(|field| Prop::named(field, types))
        .collect();
    let mut params = Params::of(&props, types);
    if props.is_empty() {
        params.text.push('…');
        params.types_in = types.named().map(str::to_owned);
    }
    Props {
        params,
        read: read
            .first()
            .map(|field| [(*field).to_owned(), name.to_owned()]),
    }
}

/// The text of the body that starts with `first`: up to the line that's indented no further than the
/// one it starts on.
fn body_text<'a>(p: &Parser<'a>, first: Ahead) -> &'a str {
    let indent = p.line_indent_width(first.start);
    let body = &p.text()[first.start..];
    let mut end = 0;
    for (n, line) in body.split_inclusive('\n').enumerate() {
        let blank = line.len() - line.trim_start_matches([' ', '\t']).len();
        if n > 0 && blank <= indent && !line.trim().is_empty() {
            break;
        }
        end += line.len();
    }
    &body[..end]
}

/// The fields of the value called `name` that `code` reads, each once: `title` in `name.title`.
fn fields_read<'a>(code: &'a str, name: &str) -> Vec<&'a str> {
    /// How many are looked for: a message writes out fewer.
    const MOST: usize = 16;
    let in_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut fields = Vec::new();
    for (at, _) in code.match_indices(name) {
        let is_part = code[..at].ends_with(|c: char| in_name(c) || c == '.');
        let Some(rest) = code[at + name.len()..].strip_prefix('.') else {
            continue;
        };
        let field = &rest[..rest.find(|c| !in_name(c)).unwrap_or(rest.len())];
        if !is_part
            && field.starts_with(|c: char| c.is_ascii_lowercase())
            && !fields.contains(&field)
        {
            fields.push(field);
        }
        if fields.len() == MOST {
            break;
        }
    }
    fields
}
