//! A `ref`, which names an element of the markup, and a `mount`, which has a value from the browser.
//! Each is a type and a name after its word, and a `mount` goes on with a `=`.

use laros_base::TextRange;
use laros_diagnostics::messages::{S020, S151};

use crate::SyntaxKind;
use crate::parser::foreign::{Place, pair_at, parse_pair};
use crate::parser::stmt::decl::{parse_cleanup_clause, parse_stmt_value, report_no_value};
use crate::parser::stmt::junk::ends_line;
use crate::parser::{Parser, decls};

/// The type before a name, for whoever reports what's wrong after both.
#[derive(Debug, Clone, Copy, Default)]
struct TypeBefore {
    range: Option<TextRange>,
    nullable: bool,
}

/// A `ref`, or one with a `mut` in front of it at the cursor, which has its error.
pub(super) fn parse_ref_decl(p: &mut Parser<'_>) {
    let m = p.start();
    if p.at(SyntaxKind::KW_MUT) {
        let (changes, word) = (p.current_range(), p.nth_range(1));
        let err = p.start();
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
        let message = S151::Ref {
            word: p.quote(word),
        };
        let right = p.text()[word].to_owned();
        p.error_with_fix(message, changes.cover(word), right);
    }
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
    let ty = decls::parse_type_of_value(p);
    let range = p.span_since(from);
    if !p.statement_ends_at_line_break(false) {
        let nullable = ty.is_some_and(|ty| ty.kind(p) == SyntaxKind::NULLABLE_TYPE);
        decls::parse_name_of(p, "variable");
        return Some(TypeBefore { range, nullable });
    }
    if !p.found_mistake_since(from)
        && let Some(ty) = range
    {
        let gap = TextRange::empty(ty.end());
        p.error_at(S020::NameAfterAType { kind: "variable" }, gap);
    }
    None
}
