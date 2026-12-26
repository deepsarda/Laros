//! A constant whose name can't be read as one, at a file's top level or in a `store`: the name is
//! the mistake, never the line.

use crate::SyntaxKind;
use crate::parser::decls::names::why_no_name;
use crate::parser::decls::strings::string_left_open_at;
use crate::parser::stmt::{self, ValueSite};
use crate::parser::{Marker, Parser};

/// Reads the constant with no name of a constant's at the cursor into `m`, with the name's one
/// error, and returns the node's kind. Gives `m` back when none stands there.
pub(super) fn parse_misnamed(
    p: &mut Parser<'_>,
    m: Marker,
    site: ValueSite,
) -> Result<SyntaxKind, Marker> {
    if !at_misnamed(p) {
        return Err(m);
    }
    let kind = stmt::parse_value_decl_inner(p, site);
    m.complete(p, kind);
    Ok(kind)
}

/// Whether a constant starts at the cursor whose name can't be read as one: a type, then on its
/// line `K`, `_`, `1a`, `élan` or a string left open, and the `=` of its value, or, after a type
/// only a declaration starts with, no `=` at all. Or such a type with no name before its `=`, or a
/// type with a `?` too many before a name.
fn at_misnamed(p: &mut Parser<'_>) -> bool {
    let of_language = matches!(
        p.current(),
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
    );
    let Some(after_type) = p.scan_type_lookahead(0) else {
        return false;
    };
    let mut name = after_type;
    while matches!(
        p.nth(name),
        SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION
    ) {
        name += 1;
    }
    let declares = of_language || p.nth(name + 1) == SyntaxKind::EQ;
    if !declares || (after_type..=name).any(|n| p.nth_break_before(n)) {
        return false;
    }
    matches!(p.nth(name), SyntaxKind::EQ | SyntaxKind::NAME)
        || why_no_name(p, name).is_some()
        || string_left_open_at(p, name)
}
