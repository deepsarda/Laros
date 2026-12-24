//! `interface Shape { function number area() }`, and one that lists what a value holds, as
//! TypeScript's does: that's a record in Laros (Language specification → Declarations → Scope).

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::body::Body;
use crate::parser::decls::end_of_type_params;
use crate::parser::decls::header::{Header, Lacks};
use crate::parser::decls::items::{self, parse_name_alone, parse_name_to_write};
use crate::parser::decls::typed_name::parse_typed_name;
use crate::parser::foreign::{
    Place, fills_a_message, pair_at, quote_line, record_example, tokens_range, written_in,
};
use crate::parser::stmt::{close_of_parens, ends_line};

pub(super) fn parse_interface_decl(p: &mut Parser<'_>) -> SyntaxKind {
    if let Some(fields) = only_fields_at(p) {
        return parse_as_record(p, &fields);
    }
    let header = Header::start(p);
    let name = parse_name_alone(p, NoteId::AnInterface);
    header.body(p, Body::Signatures(name), Lacks::Brace);
    SyntaxKind::INTERFACE_DECL
}

/// A field in an interface, told ahead by lookahead tokens.
struct Field {
    range: TextRange,
    /// The field as Laros writes it.
    written: String,
    /// Whether its type has to be declared first.
    declares: bool,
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

/// The fields of the interface at the cursor, when it holds nothing else.
fn only_fields_at(p: &mut Parser<'_>) -> Option<Vec<Field>> {
    // A bound may have fields too, as in `<T extends { id: string }>`.
    let types_end = if p.nth(2) == SyntaxKind::LT {
        let open = p.nth_offset(2);
        end_of_type_params(p, open).unwrap_or(open)
    } else {
        0
    };
    let mut n = 1;
    while p.nth(n) != SyntaxKind::L_BRACE || p.nth_offset(n) < types_end {
        if p.nth_break_before(n) || p.nth(n) == SyntaxKind::EOF {
            return None;
        }
        n += 1;
    }
    n += 1;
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
    (!fields.is_empty()).then_some(fields)
}

fn after_separators(p: &mut Parser<'_>, mut n: usize) -> usize {
    while matches!(p.nth(n), SyntaxKind::COMMA | SyntaxKind::SEMI) {
        n += 1;
    }
    n
}

/// Reads the interface at the cursor, which holds only `fields`, as the record it's meant to be, with
/// one error over it. So its name and its fields are declared, and what uses them gives nothing more.
fn parse_as_record(p: &mut Parser<'_>, fields: &[Field]) -> SyntaxKind {
    let from = p.checkpoint();
    let header = Header::start(p);
    // The error for the fields writes the name with its type parameters, without their bounds.
    let is_named = p.at(SyntaxKind::NAME);
    let ctx = if is_named { p.ctx().quiet() } else { p.ctx() };
    let name = p.with_ctx(ctx, parse_name_to_write);
    header.body(p, Body::FieldsOfInterface, Lacks::Brace);
    // A name that's missing is the one error.
    if let (Some(name), Some(whole), [first, ..]) = (name, p.span_since(from), fields) {
        let written: Vec<_> = fields.iter().map(|field| field.written.clone()).collect();
        let example = record_example(&name, &written);
        report_field(p, whole, first, written_in(NoteId::WriteType, example));
    }
    SyntaxKind::RECORD_DECL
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
        // The interface keeps its name.
        let name = interface.map_or("", |name| &p.text()[name]);
        let example = record_example(&format!("{name}Data"), &fields_from_here(p));
        let fix = written_in(NoteId::MoveFieldsIntoARecord, example);
        report_field(p, field.range, &field, fix);
    }
    let ctx = p.ctx().quiet();
    let _ = p.with_ctx(ctx, |p| parse_typed_name(p, false));
    p.eat(SyntaxKind::COMMA);
    true
}

/// The fields from the cursor to the interface's end as Laros writes them, or as many of them as a
/// message has room for.
fn fields_from_here(p: &mut Parser<'_>) -> Vec<String> {
    let mut fields = Vec::new();
    let mut n = 0;
    while !fills_a_message(&fields) && !matches!(p.nth(n), SyntaxKind::R_BRACE | SyntaxKind::EOF) {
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

/// The lookahead index after the item at token `n`, which is no field: it goes to its line's end, and
/// through the brackets opened on it.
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
        if depth == 0 && (p.nth(n) == SyntaxKind::COMMA || ends_line(p, n)) {
            return n;
        }
    }
}
