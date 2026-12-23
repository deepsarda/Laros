//! The parameters to write for a component's props that are taken apart, as React has them:
//! `{ title, size = 2 }: Props` is `string title, number size = 2` (Language specification →
//! Declarations → The order of parts).
//!
//! It's for a message, so a type that isn't written is the likeliest one, and nothing is reported.
//! One that [stands elsewhere](PropTypes) is a `…`, and the message says where.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::{guess_type, in_upper_camel_case, type_of_value_at, value_in_laros};
use crate::parser::parts::ahead::{end_of_brackets, end_of_part};
use crate::parser::parts::prop_types::{PropType, PropTypes};

/// The most parameters a message writes out: a `…` stands for more.
const MOST_PROPS: usize = 6;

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
    /// Its type, where its first token tells it.
    pub(in crate::parser) told: Option<&'static str>,
    /// The likeliest one.
    guess: &'static str,
    /// The ` = value` to write for it.
    pub(in crate::parser) text: String,
}

impl<'a> Prop<'a> {
    /// The prop `name`, whose type is among `types`, if it's anywhere.
    pub(in crate::parser) fn named(name: &'a str, types: &PropTypes<'_>) -> Self {
        Self {
            name,
            ty: types.of(name, false),
            parts: None,
            default: None,
        }
    }

    /// The parameter to write for it, with a `…` for a type that stands elsewhere, and whether it
    /// has one.
    fn as_param(&self) -> (String, bool) {
        let name = self.name;
        let default = self.default.as_ref();
        let ty = match &self.ty {
            PropType::Written(ty) => Some(ty.clone()),
            // What stands between a component's tags, and an event it has.
            _ if name == "children" => return ("Markup children".to_owned(), false),
            _ if is_event(name) => return (format!("void {name}()"), false),
            PropType::Elsewhere => default.and_then(|default| default.told).map(str::to_owned),
            PropType::NotWritten => Some(self.likeliest_type()),
        };
        let lacks_type = ty.is_none();
        let ty = ty.as_deref().unwrap_or("…");
        let default = default.map_or("", |default| default.text.as_str());
        (format!("{ty} {name}{default}"), lacks_type)
    }

    /// The type to write where the program has none.
    fn likeliest_type(&self) -> String {
        match (self.parts, &self.default) {
            (Some(SyntaxKind::L_BRACE), _) => {
                in_upper_camel_case(self.name).unwrap_or_else(|| "Item".to_owned())
            }
            (Some(_), _) => "List<string>".to_owned(),
            (None, Some(default)) => default.guess.to_owned(),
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
        for prop in props.iter().take(MOST_PROPS) {
            let (param, lacks) = prop.as_param();
            params.push(param);
            lacks_type |= lacks;
        }
        if props.len() > MOST_PROPS {
            params.push("…".to_owned());
        }
        Self {
            text: params.join(", "),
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

/// The props that the braces at byte `open` take apart, with their `types`: as many as a message
/// writes out, and one more.
pub(in crate::parser) fn props_at<'a>(
    p: &mut Parser<'a>,
    open: usize,
    types: &PropTypes<'_>,
) -> Vec<Prop<'a>> {
    let mut props = Vec::new();
    let mut at = code_at(p, open).end;
    while props.len() <= MOST_PROPS {
        let part = code_at(p, at);
        at = match part.kind {
            SyntaxKind::COMMA | SyntaxKind::SEMI => part.end,
            _ if ends_list(part.kind) => break,
            _ => {
                let end = end_of_part(p, part.start);
                props.extend(prop_at(p, part, end.last, types));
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
        ty: types.of(name, default.is_some()),
        parts,
        default,
    })
}

/// The default value from the token `first` to byte `end`.
pub(in crate::parser) fn default_in(p: &Parser<'_>, first: Ahead, end: usize) -> DefaultValue {
    let written = p.text().get(first.start..end).unwrap_or_default();
    // Its first line is read on its own: the cursor's lookahead doesn't read a string before it as
    // one.
    let line = written.lines().next().unwrap_or_default();
    let mut alone = Parser::new(p.file(), line, false, None);
    // What may not be right in Laros stays out: only its own simplest values are copied.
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
    let value = (is_simple && written.len() <= LONGEST_DEFAULT && !written.contains('\n'))
        .then(|| value_in_laros(written))
        .flatten();
    DefaultValue {
        told: type_of_value_at(&mut alone, 0),
        guess: guess_type(&mut alone, 0),
        text: format!(" = {}", value.as_deref().unwrap_or("…")),
    }
}
