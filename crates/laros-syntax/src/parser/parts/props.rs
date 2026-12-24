//! The parameters to write for a component's props that are taken apart, as React has them:
//! `{ title, size = 2 }: Props` is `string title, number size = 2` (Language specification →
//! Declarations → The order of parts).
//!
//! It's for a message, so nothing is reported. A type that isn't written is the one that the default
//! value shows, with a `…` for what it doesn't. One that [stands elsewhere](PropTypes) is a `…` too,
//! and the message says where.

use laros_diagnostics::MessageLine;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::UNTOLD;
use crate::parser::foreign::{in_upper_camel_case, list_to_write, value_in_laros};
use crate::parser::parts::ahead::{end_of_brackets, end_of_part};
use crate::parser::parts::prop_types::{PropType, PropTypes};
use crate::parser::parts::value_type::{TypeToWrite, ValueType, type_to_write};

/// The longest default value a message writes out, in bytes.
const LONGEST_DEFAULT: usize = 24;

/// One prop, as it's written.
#[derive(Debug, Clone)]
pub(in crate::parser) struct Prop<'a> {
    pub(in crate::parser) name: &'a str,
    ty: PropType,
    /// The bracket that takes it apart in turn, `{` or `[`.
    parts: Option<SyntaxKind>,
    default: Option<DefaultValue>,
}

/// The default value of a prop or a parameter.
#[derive(Debug, Clone)]
pub(in crate::parser) struct DefaultValue {
    pub(in crate::parser) ty: TypeToWrite,
    /// The ` = value` to write for it.
    pub(in crate::parser) text: String,
}

impl DefaultValue {
    /// `null`, however it's written.
    pub(in crate::parser) fn null() -> Self {
        Self {
            ty: TypeToWrite {
                text: ValueType::Null.text(),
                is_told: false,
            },
            text: " = null".to_owned(),
        }
    }

    /// Whether it's `null`, which the type then allows.
    pub(in crate::parser) fn is_null(&self) -> bool {
        self.text == " = null"
    }
}

impl<'a> Prop<'a> {
    /// The prop `name`, whose type is among `types`, if it's anywhere.
    pub(in crate::parser) fn named(name: &'a str, types: &PropTypes<'_>) -> Self {
        Self {
            name,
            ty: types.of(name, None),
            parts: None,
            default: None,
        }
    }

    /// The parameter to write for it, with a `…` for a type that stands elsewhere, and whether it
    /// has one.
    fn as_param(&self) -> (String, bool) {
        let name = self.name;
        let default = self.default.as_ref();
        let (ty, is_told) = match &self.ty {
            PropType::Written(ty) => (ty.clone(), true),
            // What stands between a component's tags, and an event it has.
            _ if name == "children" => return ("Markup children".to_owned(), false),
            _ if is_event(name) => return (format!("void {name}()"), false),
            PropType::Elsewhere => match default {
                Some(default) => (default.ty.text.clone(), default.ty.is_told),
                None => (UNTOLD.to_owned(), false),
            },
            PropType::NotWritten => (self.type_where_none_is_written(), true),
        };
        let default = default.map_or("", |default| default.text.as_str());
        (format!("{ty} {name}{default}"), !is_told)
    }

    /// The type to write where the program has none: the one that its default value shows, or, of a
    /// prop that's taken apart in turn, what its bracket does.
    fn type_where_none_is_written(&self) -> String {
        let of_default = self.default.as_ref().map(|default| &default.ty);
        match (of_default, self.parts) {
            (Some(ty), _) if ty.is_told => ty.text.clone(),
            (_, Some(SyntaxKind::L_BRACE)) => {
                in_upper_camel_case(self.name).unwrap_or_else(|| "Item".to_owned())
            }
            (_, Some(_)) => ValueType::List.text(),
            (Some(ty), None) => ty.text.clone(),
            (None, None) => "string".to_owned(),
        }
    }
}

/// Whether the prop `name` is called as React calls a function that runs on an event.
fn is_event(name: &str) -> bool {
    name.strip_prefix("on")
        .is_some_and(|event| event.starts_with(|c: char| c.is_ascii_uppercase()))
}

/// Props as a declaration's parameters.
#[derive(Debug)]
pub(in crate::parser) struct Params {
    /// `string title, number size = 2`.
    pub(in crate::parser) text: String,
    /// The type that has the ones left out there, by its name.
    pub(in crate::parser) types_in: Option<String>,
}

impl Params {
    /// The ones to write for `props`, whose types are `types`.
    pub(in crate::parser) fn of(props: &[Prop<'_>], types: &PropTypes<'_>) -> Self {
        let mut lacks_type = false;
        let mut params = Vec::new();
        for prop in props {
            let (param, lacks) = prop.as_param();
            params.push(param);
            lacks_type |= lacks;
        }
        Self {
            text: list_to_write(&params, ", "),
            types_in: types.named().filter(|_| lacks_type).map(str::to_owned),
        }
    }
}

/// The parameters to write for the props that the braces at the cursor take apart, if it has any with
/// a name.
pub(in crate::parser) fn params_for_props(p: &mut Parser<'_>) -> Option<Params> {
    if !p.at(SyntaxKind::L_BRACE) {
        return None;
    }
    let open = p.nth_offset(0);
    let types = types_after(p, open);
    let props = props_at(p, open, &types);
    (!props.is_empty()).then(|| Params::of(&props, &types))
}

/// The types that stand after the braces at byte `open`, which take props apart.
pub(in crate::parser) fn types_after<'a>(p: &mut Parser<'a>, open: usize) -> PropTypes<'a> {
    let colon = end_of_brackets(p, open).map(|end| code_at(p, end));
    match colon.filter(|after| after.kind == SyntaxKind::COLON) {
        Some(colon) => PropTypes::at(p, colon.end),
        None => PropTypes::default(),
    }
}

/// The props that the braces at byte `open` take apart, with their `types`, or as many of them as a
/// message has room for.
pub(in crate::parser) fn props_at<'a>(
    p: &mut Parser<'a>,
    open: usize,
    types: &PropTypes<'_>,
) -> Vec<Prop<'a>> {
    let mut props = Vec::new();
    let mut chars = 0;
    let mut at = code_at(p, open).end;
    while chars <= MessageLine::Fix.most_chars() {
        let part = code_at(p, at);
        at = match part.kind {
            SyntaxKind::COMMA | SyntaxKind::SEMI => part.end,
            _ if ends_list(part.kind) => break,
            _ => {
                let end = end_of_part(p, part.start);
                let prop = prop_at(p, part, end.last, types);
                chars += prop.as_ref().map_or(0, |prop| prop.name.chars().count());
                props.extend(prop);
                end.next.start
            }
        };
    }
    props
}

/// Whether a token of `kind` ends the brackets around it.
const fn ends_list(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::R_BRACE | SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::EOF
    )
}

/// The prop whose first token is `part`, and whose last ends at byte `end`. `None` for a
/// `...rest`, which stands for no prop of its own.
fn prop_at<'a>(
    p: &mut Parser<'a>,
    part: Ahead,
    end: usize,
    types: &PropTypes<'_>,
) -> Option<Prop<'a>> {
    let is_name = |p: &Parser<'_>, token: Ahead| {
        token.kind == SyntaxKind::NAME
            && p.text()[token.start..].starts_with(|c: char| c.is_ascii_lowercase())
    };
    let mut name = part;
    let mut parts = None;
    let mut after = code_at(p, part.end);
    if after.kind == SyntaxKind::COLON {
        // Its name in the body: `title: heading`. A caller has the one before it.
        let named = code_at(p, after.end);
        if !is_name(p, part) {
            name = named;
        }
        let opens = matches!(named.kind, SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET);
        parts = opens.then_some(named.kind);
        let named_end = if opens {
            end_of_brackets(p, named.start)?
        } else {
            named.end
        };
        after = code_at(p, named_end);
    }
    if !is_name(p, name) {
        return None;
    }
    let default = (after.kind == SyntaxKind::EQ).then(|| {
        let first = code_at(p, after.end);
        default_in(p, first, end)
    });
    let name = &p.text()[name.start..name.end];
    Some(Prop {
        name,
        ty: types.of(name, default.as_ref()),
        parts,
        default,
    })
}

/// The default value from the token `first` to byte `end`.
pub(in crate::parser) fn default_in(p: &mut Parser<'_>, first: Ahead, end: usize) -> DefaultValue {
    DefaultValue {
        ty: type_to_write(p, first),
        text: format!(" = {}", value_to_write(p, first, end)),
    }
}

/// The value from the token `first` to byte `end` as Laros writes it, or a `…`. What may not be right
/// in Laros stays out: only its own simplest values are copied.
pub(in crate::parser) fn value_to_write(p: &Parser<'_>, first: Ahead, end: usize) -> String {
    let written = p.text().get(first.start..end).unwrap_or_default();
    let is_simple = match first.kind {
        SyntaxKind::MINUS => {
            code_at(p, first.end).kind == SyntaxKind::NUMBER && !written.contains(' ')
        }
        SyntaxKind::L_BRACKET => written == "[]",
        SyntaxKind::NAME => {
            first.end == end && written.starts_with(|c: char| c.is_ascii_lowercase())
        }
        kind => first.end == end && kind.can_end_statement(),
    };
    (is_simple && written.len() <= LONGEST_DEFAULT && !written.contains('\n'))
        .then(|| value_in_laros(written))
        .flatten()
        .unwrap_or_else(|| UNTOLD.to_owned())
}
