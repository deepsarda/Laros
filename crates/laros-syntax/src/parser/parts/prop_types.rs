//! The types that TypeScript writes for a component's props, `{ title: string }` or `Props`, for a
//! message that writes the parameters they are.
//!
//! A type by name is looked up in the file, once for all the components in it. **What isn't found
//! is never guessed**: the message names the type instead, and the reader takes the props' own from
//! there.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::UNTOLD;
use crate::parser::expr::OwnNames;
use crate::parser::foreign::{Form, LarosType, TypeAt, in_upper_camel_case, type_at};
use crate::parser::parts::ahead::{end_of_brackets, end_of_field, end_of_unit};
use crate::parser::parts::props::DefaultValue;
use crate::parser::parts::type_end::end_of_type;
use crate::parser::type_scan::TypeNames;

/// How many fields of a type are read for the props'.
const MOST_FIELDS: usize = 64;

/// The types whose arguments have the props, or that say nothing of them.
const WRAPPERS: &[&str] = &[
    "ComponentProps",
    "ComponentType",
    "FC",
    "FunctionComponent",
    "NextPage",
    "Omit",
    "Partial",
    "Pick",
    "PropsWithChildren",
    "PropsWithRef",
    "Readonly",
    "Record",
    "Required",
    "VFC",
];

/// What's known of a prop's type.
#[derive(Debug, Clone)]
pub(super) enum PropType {
    /// It's this one, in Laros.
    Written(String),
    /// It's written, where it can't be told from here.
    Elsewhere,
    NotWritten,
}

/// What TypeScript writes for the props of one component.
#[derive(Debug, Default)]
pub(in crate::parser) struct PropTypes<'a> {
    fields: Vec<Rc<[Field]>>,
    /// The name of the type that has the props whose fields aren't here.
    named: Option<&'a str>,
}

impl<'a> PropTypes<'a> {
    /// The ones that the type at byte `at` has: `{ title: string }`, `Props` or `React.FC<Props>`.
    pub(in crate::parser) fn at(p: &mut Parser<'a>, mut at: usize) -> Self {
        let mut types = Self::default();
        let end = end_of_type(p, at);
        while at < end.last {
            let token = code_at(p, at);
            at = token.end;
            if token.kind == SyntaxKind::L_BRACE {
                types.fields.push(fields_at(p, token.start).into());
                at = end_of_brackets(p, token.start).unwrap_or(end.last);
            } else if token.kind == SyntaxKind::NAME {
                at = end_of_path(p, token);
                let name = &p.text()[token.start..at];
                types.add_named(p, name);
            }
        }
        types
    }

    /// Adds the fields of the type called `name`.
    fn add_named(&mut self, p: &mut Parser<'a>, name: &'a str) {
        let own = name.strip_prefix("React.").unwrap_or(name);
        if name.starts_with("JSX.") || WRAPPERS.contains(&own) {
            return;
        }
        let fields = declared_fields(p, name);
        if fields.is_some() || own.starts_with(|c: char| c.is_ascii_uppercase()) {
            self.named.get_or_insert(name);
        }
        self.fields.extend(fields);
    }

    /// Whether it says nothing of any prop.
    pub(in crate::parser) fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.named.is_none()
    }

    pub(in crate::parser) const fn named(&self) -> Option<&'a str> {
        self.named
    }

    /// The names of the fields written out.
    pub(in crate::parser) fn names(&self) -> impl Iterator<Item = &str> {
        self.fields
            .iter()
            .flat_map(|fields| fields.iter())
            .map(|field| &*field.name)
    }

    /// The type of the prop `name`. One with a `default` is `null` where that is, and never for the
    /// lack of a value.
    pub(super) fn of(&self, name: &str, default: Option<&DefaultValue>) -> PropType {
        let mut fields = self.fields.iter().flat_map(|fields| fields.iter());
        match fields.find(|field| &*field.name == name) {
            Some(field) => match &field.ty {
                Some((_, or_null)) if default.map_or(field.optional, DefaultValue::is_null) => {
                    PropType::Written(or_null.clone())
                }
                Some((ty, _)) => PropType::Written(ty.clone()),
                None => PropType::Elsewhere,
            },
            None if self.named.is_some() => PropType::Elsewhere,
            None => PropType::NotWritten,
        }
    }
}

/// The end of the path that starts with the name `first`, like `React.FC`.
fn end_of_path(p: &Parser<'_>, first: Ahead) -> usize {
    let mut end = first.end;
    loop {
        let dot = code_at(p, end);
        let name = code_at(p, dot.end);
        if dot.kind != SyntaxKind::DOT || name.kind != SyntaxKind::NAME {
            return end;
        }
        end = name.end;
    }
}

/// The types that the file declares at the start of a line, `interface Props { … }`,
/// `type Props = { … }` or `record Props { … }`, by name, and the ones with no fields here.
#[derive(Debug, Default)]
pub(super) struct DeclaredTypes(Option<BTreeMap<Box<str>, DeclaredType>>);

#[derive(Debug)]
enum DeclaredType {
    /// One not read yet, by where its name ends.
    At(usize),
    Read(Rc<[Field]>),
    /// One that has no fields, `union Color = …`, or one that's imported.
    WithoutFields,
}

impl DeclaredTypes {
    /// The type called `name` in the file `text`, which is looked through once.
    fn get(&mut self, text: &str, name: &str) -> Option<&mut DeclaredType> {
        let types = self.0.get_or_insert_with(|| declared_in_file(text));
        types.get_mut(name)
    }
}

const fn is_in_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The types that the file `text` declares or imports, by name.
fn declared_in_file(text: &str) -> BTreeMap<Box<str>, DeclaredType> {
    let mut types = BTreeMap::new();
    let mut start = 0;
    let mut in_import = false;
    for line in text.split_inclusive('\n') {
        let imports = line.starts_with("import ");
        if let Some((name, end)) = declared_in(line) {
            let declared = DeclaredType::At(start + end);
            types.entry(name.into()).or_insert(declared);
            in_import = false;
        } else if let Some(name) = declared_without_fields(line) {
            types
                .entry(name.into())
                .or_insert(DeclaredType::WithoutFields);
            in_import = false;
        } else if imports || in_import {
            let names = line.split(|c| !is_in_name(c));
            for name in names.filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase())) {
                types
                    .entry(name.into())
                    .or_insert(DeclaredType::WithoutFields);
            }
            // Its names may go on below, up to the `}`.
            in_import = (in_import || line.contains('{')) && !line.contains('}');
        }
        start += line.len();
    }
    types
}

/// The name of the type with no fields that `line` starts to declare.
fn declared_without_fields(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("export ").unwrap_or(line);
    let words = ["union ", "newtype ", "enum ", "class "];
    let named = words.iter().find_map(|word| rest.strip_prefix(word))?;
    named.split(|c| !is_in_name(c)).next()
}

/// Whether the name in `range` is a type's that the file declares or imports.
pub(in crate::parser) fn is_type_of_file(p: &mut Parser<'_>, range: TextRange) -> bool {
    let text = p.text();
    p.bracket_scans.types.get(text, &text[range]).is_some()
}

/// The name of the type that `line` starts to declare, and where the name ends.
fn declared_in(line: &str) -> Option<(&str, usize)> {
    let mut rest = line;
    for word in ["export ", "declare "] {
        rest = rest.strip_prefix(word).unwrap_or(rest);
    }
    let words = ["interface ", "type ", "record "];
    let named = words.iter().find_map(|word| rest.strip_prefix(word))?;
    let end = named.find(|c| !is_in_name(c)).unwrap_or(named.len());
    (end > 0).then(|| (&named[..end], line.len() - named.len() + end))
}

/// The fields of the type called `name`, if the file declares one. There are none where it's
/// another type's name.
fn declared_fields(p: &mut Parser<'_>, name: &str) -> Option<Rc<[Field]>> {
    let text = p.text();
    let after_name = match p.bracket_scans.types.get(text, name)? {
        DeclaredType::Read(fields) => return Some(Rc::clone(fields)),
        DeclaredType::WithoutFields => return None,
        DeclaredType::At(end) => *end,
    };
    let fields: Rc<[Field]> = p
        .with_whole_text(|p| fields_after_name(p, after_name))
        .into();
    if let Some(declared) = p.bracket_scans.types.get(text, name) {
        *declared = DeclaredType::Read(Rc::clone(&fields));
    }
    Some(fields)
}

/// The fields that a type's declaration has after its name, which ends at byte `after_name`.
fn fields_after_name(p: &mut Parser<'_>, after_name: usize) -> Vec<Field> {
    let mut type_params = BTreeSet::new();
    let Some(open) = open_of_declared(p, after_name, &mut type_params) else {
        return Vec::new();
    };
    let mut fields = fields_at(p, open);
    for field in &mut fields {
        field.ty.take_if(|(ty, _)| names_one_of(ty, &type_params));
    }
    fields
}

/// Whether the type `ty` names one of `type_params`, which stand for nothing outside their
/// declaration.
fn names_one_of(ty: &str, type_params: &BTreeSet<&str>) -> bool {
    ty.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|word| type_params.contains(word))
}

/// The `{` of the fields that a type's declaration has after its name, which ends at byte `at`. Its
/// type parameters, which go into `type_params`, and what it `extends` stand before it.
fn open_of_declared<'a>(
    p: &mut Parser<'a>,
    mut at: usize,
    type_params: &mut BTreeSet<&'a str>,
) -> Option<usize> {
    let mut angles = 0usize;
    let mut before = SyntaxKind::NAME;
    loop {
        let token = code_at(p, at);
        at = token.end;
        let starts_param = matches!(before, SyntaxKind::LT | SyntaxKind::COMMA) && angles == 1;
        if starts_param && token.kind == SyntaxKind::NAME {
            type_params.insert(&p.text()[token.start..token.end]);
        }
        before = token.kind;
        match token.kind {
            // A type parameter's bound may have fields too.
            SyntaxKind::L_BRACE if angles > 0 => at = end_of_brackets(p, token.start)?,
            SyntaxKind::L_BRACE => return Some(token.start),
            _ if token.break_before => return None,
            SyntaxKind::LT => angles += 1,
            SyntaxKind::GT => angles = angles.checked_sub(1)?,
            // From here on it's the type itself, `Readonly<{ … }>` among them.
            SyntaxKind::EQ if angles == 0 => return first_brace(p, at),
            SyntaxKind::NAME | SyntaxKind::DOT | SyntaxKind::COMMA | SyntaxKind::EQ => {}
            kind if kind.is_reserved_keyword() => {}
            _ => return None,
        }
    }
}

/// The first `{` of the type at byte `at`, where names alone stand before it.
fn first_brace(p: &Parser<'_>, mut at: usize) -> Option<usize> {
    loop {
        let token = code_at(p, at);
        match token.kind {
            SyntaxKind::L_BRACE => return Some(token.start),
            SyntaxKind::NAME | SyntaxKind::DOT | SyntaxKind::LT => {}
            _ if &p.text()[token.start..token.end] == "&" => {}
            _ => return None,
        }
        at = token.end;
    }
}

/// A type in Laros, and the same type when `null` is allowed too. `None` when it can't be told.
pub(in crate::parser) type FieldType = Option<(String, String)>;

/// A field of the type that a component's props have.
#[derive(Debug)]
struct Field {
    name: Box<str>,
    ty: FieldType,
    /// Whether a `?` follows its name.
    optional: bool,
}

/// The fields of the type in the braces at byte `open`, `{ title: string; size?: number }`, or, as
/// Laros writes them, `{ string title; number? size }`.
fn fields_at(p: &mut Parser<'_>, open: usize) -> Vec<Field> {
    let mut fields = Vec::new();
    let mut at = code_at(p, open).end;
    while fields.len() < MOST_FIELDS {
        let first = code_at(p, at);
        at = match first.kind {
            SyntaxKind::COMMA | SyntaxKind::SEMI => first.end,
            SyntaxKind::R_BRACE | SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::EOF => {
                break;
            }
            _ => {
                let (field, end) = typescript_field(p, first)
                    .or_else(|| laros_field(p, first))
                    .unzip();
                fields.extend(field);
                let end = end.unwrap_or_else(|| end_of_unit(p, first));
                end_of_field(p, end)
            }
        };
    }
    fields
}

/// The field `title?: string` that starts with `first`, and where what's read of it ends.
fn typescript_field(p: &mut Parser<'_>, first: Ahead) -> Option<(Field, usize)> {
    let (mut name, mut colon) = (first, code_at(p, first.end));
    if colon.kind == SyntaxKind::NAME {
        (name, colon) = (colon, code_at(p, colon.end)); // after a `readonly`
    }
    let optional = colon.kind == SyntaxKind::QUESTION;
    if optional {
        colon = code_at(p, colon.end);
    }
    if name.kind != SyntaxKind::NAME || colon.kind != SyntaxKind::COLON {
        return None;
    }
    let start = code_at(p, colon.end).start;
    let end = end_of_type(p, start);
    let is_read = end.next.break_before
        || matches!(
            end.next.kind,
            SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::R_BRACE | SyntaxKind::EOF
        );
    let name = &p.text()[name.start..name.end];
    let field = Field {
        name: name.into(),
        ty: is_read
            .then(|| type_of_field(p, &p.text()[start..end.last], name))
            .flatten(),
        optional,
    };
    Some((field, if is_read { end.last } else { start }))
}

/// The field `string title` that starts with `first`, and where its name ends.
fn laros_field(p: &mut Parser<'_>, first: Ahead) -> Option<(Field, usize)> {
    let end = end_of_type(p, first.start);
    if end.next.kind != SyntaxKind::NAME || end.next.break_before {
        return None;
    }
    let name = &p.text()[end.next.start..end.next.end];
    let field = Field {
        name: name.into(),
        ty: type_of_field(p, &p.text()[first.start..end.last], name),
        optional: false,
    };
    Some((field, end.next.end))
}

/// The type `written` for the field or the parameter `name`, as [`Field::ty`] has it.
pub(in crate::parser) fn type_of_field<'a>(
    p: &Parser<'a>,
    written: &'a str,
    name: &str,
) -> FieldType {
    let laros = type_alone(p, written, TypeAt::in_laros).filter(LarosType::is_told)?;
    // A record gets a name. A union has the type of its values, if that's one, and is left out
    // otherwise.
    let called = match &laros.declares {
        Some(declared) if declared.code == Code::S172 => in_upper_camel_case(name)?,
        Some(declared) => declared.values.unwrap_or(UNTOLD).to_owned(),
        None => String::new(), // nothing to name
    };
    let or_null = laros.clone().allowing_null();
    Some((laros.text_naming(&called), or_null.text_naming(&called)))
}

/// The type `written` when a type of any value is in it, with a `…` for that one, as [`Field::ty`]
/// has it: `List<…>` for `any[]`. `None` for any other type.
pub(in crate::parser) fn type_with_any_left_out<'a>(p: &Parser<'a>, written: &'a str) -> FieldType {
    let laros = type_alone(p, written, TypeAt::in_laros_leaving_any_out)
        .filter(LarosType::is_told_by_value)?;
    let or_null = laros.clone().allowing_null();
    Some((laros.text, or_null.text))
}

/// The type that all of `written` is, as `in_laros` writes it. It's read on its own, since it may
/// stand anywhere in the file, before the cursor too.
pub(super) fn type_alone(
    p: &Parser<'_>,
    written: &str,
    in_laros: fn(TypeAt, &mut Parser<'_>) -> LarosType,
) -> Option<LarosType> {
    let mut alone = Parser::new(p.file(), written, false, None);
    alone.own_names = OwnNames::known_to(p);
    let ty = type_at(&mut alone, 0, TypeNames::Foreign).filter(|ty| ty.form != Form::Void)?;
    (alone.nth(ty.end) == SyntaxKind::EOF).then(|| in_laros(ty, &mut alone))
}
