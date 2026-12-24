//! A `ref`, which names an element of the markup, and a `mount`, which has a value from the browser.
//! Each is a type and a name after its word, and a `mount` goes on with a `=`.

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::parser::foreign::{Place, pair_at, parse_pair};
use crate::parser::stmt::decl::{parse_cleanup_clause, parse_stmt_value, report_no_value};
use crate::parser::stmt::junk::ends_line;
use crate::parser::{Parser, decls, expected_found, note};

/// The type before a name, for whoever reports what's wrong after both.
#[derive(Debug, Clone, Copy, Default)]
struct TypeBefore {
    range: Option<TextRange>,
    nullable: bool,
}

pub(super) fn parse_ref_decl(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `ref`
    parse_type_and_name(p);
    m.complete(p, SyntaxKind::REF_DECL);
}

pub(super) fn parse_mount_decl(p: &mut Parser<'_>) {
    let m = p.start();
    let from = p.checkpoint();
    p.bump(); // `mount`
    if let Some(ty) = parse_type_and_name(p) {
        if !p.at(SyntaxKind::EQ) && ends_line(p, 0) {
            // One with a mistake of its own has that error alone, as any value's.
            if !p.found_mistake_since(from) {
                report_no_value(p, from, "mount ", ty.range, ty.nullable);
            }
        } else if p.expect(SyntaxKind::EQ, "=") {
            parse_stmt_value(p, "=");
        }
        parse_cleanup_clause(p);
    }
    m.complete(p, SyntaxKind::MOUNT_DECL);
}

/// The type of a `ref` or a `mount`, and its name. The line may end between the two, and then so
/// does the declaration: it returns `None`, and the next line is a statement of its own (Language
/// specification → Lexical structure → Statements and line breaks).
fn parse_type_and_name(p: &mut Parser<'_>) -> Option<TypeBefore> {
    if let Some(pair) = pair_at(p, 0, Place::AfterWord)
        && !pair.is_in_order(p)
    {
        parse_pair(p, pair);
        return Some(TypeBefore::default());
    }
    let from = p.checkpoint();
    let ty = decls::parse_type_of_value(p, "");
    let range = p.span_since(from);
    if !p.statement_ends_at_line_break(false) {
        let nullable = ty.is_some_and(|ty| ty.node.kind(p) == SyntaxKind::NULLABLE_TYPE);
        decls::parse_name_def(p);
        return Some(TypeBefore { range, nullable });
    }
    if !p.found_mistake_since(from)
        && let Some(ty) = range
    {
        let missing = expected_found(note(NoteId::AName), note(NoteId::ALineBreak), false);
        p.error_at(Code::S020, TextRange::empty(ty.end()), missing);
    }
    None
}
