//! `interface Shape { function number area() }`. One that lists what a value holds, as TypeScript's
//! does, is a record in Laros (Language specification → Declarations → Scope), and is read as one. What
//! stands first in its braces tells which it is.

use laros_diagnostics::{NoteId, messages::S175};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::attributes::after_attributes;
use crate::parser::decls::body::Body;
use crate::parser::decls::dispatch;
use crate::parser::decls::header::{Header, Lacks};
use crate::parser::decls::items::{parse_name_alone, parse_name_and_type_params};
use crate::parser::decls::typed_name::parse_typed_name;
use crate::parser::foreign::{Place, pair_at};
use crate::parser::stmt::ends_line;

/// What an interface holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Holds {
    Functions,
    Fields,
    /// Nothing of its own besides what it builds on, which most often has fields.
    Nothing,
}

pub(super) fn parse_interface_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let from = p.checkpoint();
    let holds = held_by_interface(p);
    let header = Header::start(p);
    if holds == Holds::Functions {
        parse_name_alone(p, NoteId::AnInterface);
        header.body(p, Body::Signatures, Lacks::Brace);
        return SyntaxKind::INTERFACE_DECL;
    }
    parse_name_and_type_params(p);
    header.body(p, Body::Fields, Lacks::Brace);
    if holds == Holds::Fields
        && let Some(whole) = p.span_since(from)
    {
        // It stands for all that's wrong with each field.
        p.repeat_errors_since(from);
        p.error_at(S175::Fields {}, whole);
    }
    SyntaxKind::RECORD_DECL
}

/// What the interface at the cursor holds, by the first thing in its braces.
fn held_by_interface(p: &mut Parser<'_>) -> Holds {
    let mut builds_on_another = false;
    let mut n = 1;
    while p.nth(n) != SyntaxKind::L_BRACE {
        let ends = matches!(
            p.nth(n),
            SyntaxKind::EOF | SyntaxKind::SEMI | SyntaxKind::R_BRACE
        );
        let is_below = (n > 1 || p.nth_break_before(n)) && dispatch::decl_word_at(p, n).is_some();
        if ends || is_below {
            return Holds::Functions;
        }
        builds_on_another |= matches!(p.nth_text(n), "extends" | "implements" | ":");
        n += 1;
    }
    if at_field(p, n + 1) {
        Holds::Fields
    } else if builds_on_another && p.nth(n + 1) == SyntaxKind::R_BRACE {
        Holds::Nothing
    } else {
        Holds::Functions
    }
}

/// Whether a field stands at lookahead token `n`, in Laros's order or in TypeScript's, with its
/// attributes.
fn at_field(p: &mut Parser<'_>, n: usize) -> bool {
    let end = after_attributes(p, n)
        .and_then(|start| pair_at(p, start, Place::Alone))
        .and_then(|pair| pair.end());
    end.is_some_and(|end| p.nth(end) == SyntaxKind::COMMA || ends_line(p, end))
}

/// Reads the field at the cursor, if one stands there, among the functions of an interface, and returns
/// whether one did. Unless one before it `said` so, it has the error for them all.
pub(super) fn parse_field_among_functions(p: &mut Parser<'_>, said: bool) -> bool {
    if !at_field(p, 0) {
        return false;
    }
    let from = p.checkpoint();
    let _ = parse_typed_name(p, Place::Alone, false, "field");
    p.repeat_errors_since(from);
    if let Some(field) = p.span_since(from).filter(|_| !said) {
        p.error_at(S175::WithFunctions {}, field);
    }
    p.eat(SyntaxKind::COMMA);
    true
}
