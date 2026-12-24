//! `interface Shape { function number area() }`, and one that lists what a value holds, as
//! TypeScript's does: that's a record in Laros (Language specification → Declarations → Scope).
//! One that extends another has what's in that one written in it too, since nothing inherits.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::decls::body::Body;
use crate::parser::decls::dispatch;
use crate::parser::decls::end_of_type_params;
use crate::parser::decls::header::{Header, Lacks};
use crate::parser::decls::heritage::{self, Bases, Heritage};
use crate::parser::decls::items::{self, parse_name_alone, parse_name_to_write};
use crate::parser::decls::script_function::after_type_params;
use crate::parser::decls::typed_name::parse_typed_name;
use crate::parser::foreign::{
    Place, fills_a_message, pair_at, quote_line, record_example, tokens_range, written_in,
};
use crate::parser::stmt::{close_of_parens, ends_line};
use crate::parser::{Checkpoint, Parser};

pub(super) fn parse_interface_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let interface = InterfaceAhead::at(p, 0);
    let from = p.checkpoint();
    interface.parse(p, from, None)
}

/// Reads the interface after an `export default` at the cursor, if one stands there whose own error
/// tells how it's exported: one that extends another, or that's a record. After an `export` alone,
/// any other one is right.
pub(super) fn parse_exported_by_default(p: &mut Parser<'_>) -> Option<SyntaxKind> {
    let is_one = p.at(SyntaxKind::KW_EXPORT)
        && p.nth_is_contextual_kw(1, "default")
        && p.nth_is_contextual_kw(2, "interface")
        && p.nth(3) == SyntaxKind::NAME;
    if !is_one {
        return None;
    }
    let interface = InterfaceAhead::at(p, 2);
    if interface.extended.is_none() && matches!(interface.holds, Holds::Functions { .. }) {
        return None;
    }
    let from = p.checkpoint();
    let words = tokens_range(p, 0, 2);
    p.bump();
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
    Some(interface.parse(p, from, Some(words)))
}

/// An interface, read ahead of the cursor.
struct InterfaceAhead {
    extended: Option<Heritage>,
    holds: Holds,
}

/// What an interface holds.
enum Holds {
    /// Only fields, as TypeScript's do.
    Fields(Vec<Field>),
    /// Nothing of its own besides what it extends.
    Nothing,
    /// Functions, and fields too where it extends something and `has_fields`.
    Functions { has_fields: bool },
}

impl InterfaceAhead {
    /// The one whose `interface` is lookahead token `word`.
    fn at(p: &mut Parser<'_>, word: usize) -> Self {
        let extended = extended_at(p, word + 1);
        let mut has_fields = false;
        if let Some(open) = body_at(p, word + 1, extended.as_ref()) {
            let fields = fields_from(p, open + 1).filter(|fields| !fields.is_empty());
            if let Some(fields) = fields {
                let holds = Holds::Fields(fields);
                return Self { extended, holds };
            }
            if extended.is_some() && p.nth(open + 1) == SyntaxKind::R_BRACE {
                let holds = Holds::Nothing;
                return Self { extended, holds };
            }
            has_fields = extended.is_some() && !fields_among(p, open + 1).is_empty();
        }
        let holds = Holds::Functions { has_fields };
        Self { extended, holds }
    }

    /// Reads it at the cursor into the node open around it, which started at `from`. An `export
    /// default` before it, at `default`, is a part of its error.
    fn parse(self, p: &mut Parser<'_>, from: Checkpoint, default: Option<TextRange>) -> SyntaxKind {
        let extended = self.extended.as_ref();
        match self.holds {
            Holds::Fields(fields) => {
                parse_as_record(p, &fields, extended, from, default);
                SyntaxKind::RECORD_DECL
            }
            Holds::Nothing => {
                parse_without_items(p, extended, default);
                SyntaxKind::RECORD_DECL
            }
            Holds::Functions { has_fields } => {
                parse_with_functions(p, extended, has_fields, default);
                SyntaxKind::INTERFACE_DECL
            }
        }
    }
}

/// What the advice for an interface writes before it, whose `export default` stands at `default`.
const fn export_before(default: Option<TextRange>) -> &'static str {
    if default.is_some() { "export " } else { "" }
}

/// Reads the interface at the cursor, which holds functions. Where it `has_fields` too, what it
/// `extended` may have some.
fn parse_with_functions(
    p: &mut Parser<'_>,
    extended: Option<&Heritage>,
    has_fields: bool,
    default: Option<TextRange>,
) {
    let header = Header::start(p);
    let name = parse_name_alone(p, NoteId::AnInterface);
    if let (Some(extended), Some(name)) = (extended, name) {
        let (export, name) = (export_before(default), &p.text()[name]);
        let fix = if has_fields {
            let record = record_beside(name);
            extended.bases.record_or_interface(p, export, &record, name)
        } else {
            extended.bases.interface(p, export, name)
        };
        refuse_extended(p, extended, default, fix);
    }
    header.body(p, Body::Signatures(name), Lacks::Brace);
}

/// Takes what an interface `extended` at the cursor, with one error whose advice is `fix`: at the
/// `export default` before the interface, whose advice it is too, or else there.
fn refuse_extended(p: &mut Parser<'_>, extended: &Heritage, default: Option<TextRange>, fix: Arg) {
    if let Some(default) = default {
        p.error_at(Code::S156, default, [p.quote(default), fix]);
        extended.skip(p);
    } else {
        extended.refuse(p, fix);
    }
}

/// What the interface extends whose name is lookahead token `name`.
fn extended_at(p: &mut Parser<'_>, name: usize) -> Option<Heritage> {
    if p.nth(name) != SyntaxKind::NAME {
        return None;
    }
    let name = p.nth_range(name);
    let next = after_type_params(p, name).1;
    Heritage::before_body(p, next.start, heritage::OF_INTERFACE)
}

/// The `{` of the interface whose name is lookahead token `name`, by its own. With nothing that it
/// extends, it stands on the line where its name or its type parameters end.
fn body_at(p: &mut Parser<'_>, name: usize, extended: Option<&Heritage>) -> Option<usize> {
    let from = match extended {
        Some(extended) => extended.next.start,
        // A bound may have fields too, as in `<T extends { id: string }>`.
        None if p.nth(name + 1) == SyntaxKind::LT => {
            let open = p.nth_offset(name + 1);
            end_of_type_params(p, open).unwrap_or(open)
        }
        None => 0,
    };
    let mut n = name;
    while p.nth(n) != SyntaxKind::L_BRACE || p.nth_offset(n) < from {
        let ends = extended.is_none() && p.nth_break_before(n) && p.nth_offset(n) >= from;
        if ends || p.nth(n) == SyntaxKind::EOF {
            return None;
        }
        n += 1;
    }
    Some(n)
}

/// A field in an interface, told ahead by lookahead tokens.
pub(super) struct Field {
    range: TextRange,
    /// The field as Laros writes it.
    pub(super) written: String,
    /// Whether its type has to be declared first.
    pub(super) declares: bool,
    end: usize,
}

/// The field at lookahead token `n`, in Laros's order or in TypeScript's, with its attributes, when
/// its item ends after it.
fn field_at(p: &mut Parser<'_>, n: usize) -> Option<Field> {
    let mut start = n;
    while p.nth(start) == SyntaxKind::AT && p.nth(start + 1) == SyntaxKind::NAME {
        start += 2;
        if p.nth(start) == SyntaxKind::L_PAREN && !p.nth_break_before(start) {
            start = close_of_parens(p, start)? + 1;
        }
    }
    let pair = pair_at(p, start, Place::Alone)?;
    let ty = pair.type_leaving_any_out(p)?;
    let end = pair.end()?;
    if p.nth(end) != SyntaxKind::COMMA && !ends_line(p, end) {
        return None;
    }
    let name = p.nth_text(pair.name);
    Some(Field {
        range: tokens_range(p, start, end),
        written: format!("{} {name}", ty.text),
        declares: ty.needs_declaration(),
        end,
    })
}

/// The fields from lookahead token `n` to the `}` around them, when nothing else stands there.
pub(super) fn fields_from(p: &mut Parser<'_>, mut n: usize) -> Option<Vec<Field>> {
    let mut fields = Vec::new();
    loop {
        n = after_separators(p, n);
        if matches!(p.nth(n), SyntaxKind::R_BRACE | SyntaxKind::EOF) {
            break;
        }
        let field = field_at(p, n)?;
        n = field.end;
        fields.push(field);
    }
    Some(fields)
}

fn after_separators(p: &mut Parser<'_>, mut n: usize) -> usize {
    while matches!(p.nth(n), SyntaxKind::COMMA | SyntaxKind::SEMI) {
        n += 1;
    }
    n
}

/// Reads the interface at the cursor, which holds only `fields`, as the record it's meant to be, with
/// one error over it. So its name and its fields are declared, and what uses them gives nothing more.
/// The types that it `extended` have the rest of its fields. The error starts at `from`.
fn parse_as_record(
    p: &mut Parser<'_>,
    fields: &[Field],
    extended: Option<&Heritage>,
    from: Checkpoint,
    default: Option<TextRange>,
) {
    let header = Header::start(p);
    let name = parse_name_of_record(p);
    if let Some(extended) = extended {
        extended.skip(p);
    }
    header.body(p, Body::FieldsOfInterface, Lacks::Brace);
    // A name that's missing is the one error.
    if let (Some(name), Some(whole), [first, ..]) = (name, p.span_since(from), fields) {
        let written = fields.iter().map(|field| field.written.clone()).collect();
        let no_more = Bases::default();
        let more = extended.map_or(&no_more, |extended| &extended.bases);
        let fix = more.record(p, export_before(default), &name, written);
        report_field(p, whole, first, fix);
    }
}

/// Reads the interface at the cursor, which holds only what the types it `extended` have. In
/// TypeScript that's most often fields, so it's read as a record, but only those types tell.
fn parse_without_items(
    p: &mut Parser<'_>,
    extended: Option<&Heritage>,
    default: Option<TextRange>,
) {
    let header = Header::start(p);
    let name = p.current_range();
    let head = parse_name_of_record(p);
    if let (Some(extended), Some(head)) = (extended, head) {
        let (export, name) = (export_before(default), &p.text()[name]);
        let fix = extended.bases.record_or_interface(p, export, &head, name);
        refuse_extended(p, extended, default, fix);
    }
    header.body(p, Body::FieldsOfInterface, Lacks::Brace);
}

/// The name of an interface that's read as a record, with its type parameters. The interface's error
/// writes them without their bounds, so these have none of their own.
fn parse_name_of_record(p: &mut Parser<'_>) -> Option<String> {
    let is_named = p.at(SyntaxKind::NAME);
    let ctx = if is_named { p.ctx().quiet() } else { p.ctx() };
    p.with_ctx(ctx, parse_name_to_write)
}

fn report_field(p: &mut Parser<'_>, range: TextRange, field: &Field, fix: Arg) {
    let field = quote_line(p, field.range);
    p.error_at(Code::S175, range, [field, fix]);
}

/// A field of an interface that's read as a record. How it's written is part of the error over the
/// interface, and only a type that has to be declared first has its own.
pub(super) fn parse_field(p: &mut Parser<'_>) {
    let declares = field_at(p, 0).is_some_and(|field| field.declares);
    let ctx = if declares { p.ctx() } else { p.ctx().quiet() };
    p.with_ctx(ctx, items::parse_field);
}

/// Reads the field at the cursor, if one stands there, among the functions of the interface called
/// `interface`, and returns whether one did. Unless one before it `said` so, it has the error for
/// them all, and it stands for how each is written.
pub(super) fn parse_field_among_functions(
    p: &mut Parser<'_>,
    interface: Option<TextRange>,
    said: bool,
) -> bool {
    let Some(field) = field_at(p, 0) else {
        return false;
    };
    if !said {
        let name = interface.map_or("", |name| &p.text()[name]);
        let example = record_example(&record_beside(name), &fields_among(p, 0));
        let fix = written_in(NoteId::MoveFieldsIntoARecord, example);
        report_field(p, field.range, &field, fix);
    }
    let ctx = p.ctx().quiet();
    let _ = p.with_ctx(ctx, |p| parse_typed_name(p, Place::Alone, false));
    p.eat(SyntaxKind::COMMA);
    true
}

/// The name of the record for the fields of the interface called `name`, which has functions too
/// and keeps its name.
fn record_beside(name: &str) -> String {
    format!("{name}Data")
}

/// The fields from lookahead token `n` to the interface's end as Laros writes them, or as many of
/// them as a message has room for. One that's never closed ends where another declaration starts.
fn fields_among(p: &mut Parser<'_>, mut n: usize) -> Vec<String> {
    let mut fields = Vec::new();
    while !fills_a_message(&fields)
        && !matches!(p.nth(n), SyntaxKind::R_BRACE | SyntaxKind::EOF)
        && !declares_another(p, n)
    {
        n = match field_at(p, n) {
            Some(field) => {
                fields.push(field.written);
                field.end
            }
            None => item_end(p, n),
        };
        n = after_separators(p, n);
    }
    fields
}

/// Whether another declaration starts at lookahead token `n`, with its word and its name.
fn declares_another(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n + 1) == SyntaxKind::NAME && dispatch::decl_word_at(p, n).is_some()
}

/// The lookahead index after the item at token `n`, which is no field: it goes to its line's end, and
/// through the brackets opened on it. Ones that are never closed end where another declaration starts.
fn item_end(p: &mut Parser<'_>, mut n: usize) -> usize {
    let mut depth = 0usize;
    loop {
        match p.nth(n) {
            SyntaxKind::EOF => return n,
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => depth += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
        n += 1;
        let is_after = depth == 0 && (p.nth(n) == SyntaxKind::COMMA || ends_line(p, n));
        if is_after || declares_another(p, n) {
            return n;
        }
    }
}
