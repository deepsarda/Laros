//! A constant whose name can't be read as one, at a file's top level or in a `store`: the name is
//! the mistake, never the line.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::decls::names::{report_uppercase_constant, why_no_name};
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
    let Some(wrong) = misnamed_at(p) else {
        return Err(m);
    };
    let kind = stmt::parse_value_decl_inner(p, site);
    if let Some(name) = wrong.uppercase {
        report_uppercase_constant(p, name);
    }
    m.complete(p, kind);
    Ok(kind)
}

/// A constant whose name is no constant's.
struct Misnamed {
    /// The name, when it starts with an uppercase letter: what stands there is read as a name, so
    /// that's still to be reported.
    uppercase: Option<TextRange>,
}

/// Whether a constant starts at the cursor whose name can't be read as one: a type, then on its
/// line `K`, `_`, `1a`, `élan` or a string left open, and the `=` of its value, or, after a type
/// only a declaration starts with, no `=` at all. Or such a type with no name before its `=`, or a
/// type with a `?` too many before a name.
fn misnamed_at(p: &mut Parser<'_>) -> Option<Misnamed> {
    let of_language = matches!(
        p.current(),
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
    );
    let after_type = p.scan_type_lookahead(0)?;
    let mut name = after_type;
    while matches!(
        p.nth(name),
        SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION
    ) {
        name += 1;
    }
    let declares = of_language || p.nth(name + 1) == SyntaxKind::EQ;
    if !declares || (after_type..=name).any(|n| p.nth_break_before(n)) {
        return None;
    }
    if p.nth(name) == SyntaxKind::EQ {
        return Some(Misnamed { uppercase: None });
    }
    if p.nth(name) == SyntaxKind::NAME {
        let uppercase = p
            .nth_text(name)
            .starts_with(|c: char| c.is_ascii_uppercase());
        return Some(Misnamed {
            uppercase: uppercase.then(|| p.nth_range(name)),
        });
    }
    (why_no_name(p, name).is_some() || string_left_open_at(p, name))
        .then_some(Misnamed { uppercase: None })
}
