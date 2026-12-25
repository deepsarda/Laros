//! A record whose fields stand in parentheses, as Java, C# and Kotlin write one:
//! `record Point(int x, int y)`. Its one error writes the fields in braces, and each keeps its
//! name. A class of theirs may have them too: `data class Point(val x: Int)`.

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S020};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::decls::body::Body;
use crate::parser::decls::header::skip_words_before;
use crate::parser::decls::heritage::end_of_heritage;
use crate::parser::decls::parse_name_def;
use crate::parser::decls::script_function::{
    FieldInParens, UNTOLD, after_type_params, end_of_bounds, fields_at, skip_to,
};
use crate::parser::foreign::{quote_line, record_example, written_in};
use crate::parser::parts::{end_of_brackets, end_of_unit};
use crate::parser::{Parser, quoted, token};

/// Reads the fields in the parentheses at the cursor, after the `name` of a record, and what
/// follows them, and returns whether they stand there. Parentheses left open are another mistake.
pub(super) fn parse_fields_in_parens(p: &mut Parser<'_>, name: Option<&str>) -> bool {
    let Some(name) = name else {
        return false;
    };
    if !p.at(SyntaxKind::L_PAREN) || p.current_break_before() {
        return false;
    }
    let start = p.nth_offset(0);
    let open = code_at(p, start);
    let Some(close) = end_of_brackets(p, open.start) else {
        return false;
    };
    let fields = fields_at(p, open);
    let from = p.checkpoint();
    skip_to(p, open.end);
    for field in &fields {
        parse_field(p, field);
    }
    skip_to(p, close);
    let parens = p.span_since(from);
    let after = p.nth_offset(0);
    let over_lines = end_of_heritage(p, after).filter(|&end| p.text()[after..end].contains('\n'));
    if let Some(end) = over_lines {
        skip_to(p, end);
    } else if at_other_types(p) {
        let _ = skip_words_before(p, SyntaxKind::L_BRACE, "{", true);
    }
    // After the arguments of what it's made from, `: Base(x)`, or with nothing before them.
    let after = p.nth_offset(0);
    if let Some(end) = end_of_bounds(p, after) {
        skip_to(p, end);
    }
    let mut written: Vec<_> = fields.into_iter().map(|field| field.text).collect();
    let in_braces = p.at(SyntaxKind::L_BRACE);
    if in_braces && p.nth(1) != SyntaxKind::R_BRACE {
        written.push(UNTOLD.to_owned());
    }
    if let Some(parens) = parens {
        let record = if written.is_empty() {
            format!("record {name} {{ }}")
        } else {
            record_example(name, &written)
        };
        let found = quoted(quote_line(p, parens));
        let fix = written_in(NoteId::WriteType, record);
        p.error_over(
            S020 {
                expected: token("{"),
                found,
                fix,
            },
            parens,
        );
    }
    if in_braces {
        Body::Fields.in_braces(p);
    }
    true
}

/// The fields that a class has in parentheses after its name, as Kotlin and C# write them, and
/// whether a block with more in it follows them.
#[derive(Debug)]
pub(crate) struct FieldsOfClass {
    /// Each as Laros writes it.
    pub(crate) written: Vec<String>,
    pub(crate) has_body: bool,
}

/// The fields in the parentheses after the `name` of a class. `None` where none stand there: the
/// ones after Python's `class Admin(User):` name the classes it starts from, and those of Rust's
/// `struct Id(u64)` have types alone.
pub(crate) fn fields_after(p: &mut Parser<'_>, name: TextRange) -> Option<FieldsOfClass> {
    let open = after_type_params(p, name).1;
    if open.kind != SyntaxKind::L_PAREN || open.break_before {
        return None;
    }
    let mut at = end_of_brackets(p, open.start)?;
    let mut next = code_at(p, at);
    if next.kind == SyntaxKind::COLON && code_at(p, next.end).break_before {
        return None;
    }
    let fields = fields_at(p, open);
    if fields.is_empty() || fields.iter().any(|field| field.is_one_word) {
        return None;
    }
    // What it's made from may stand before its block, `: Base(x)`, and so may its bounds, each on a
    // line of its own too.
    while !matches!(
        next.kind,
        SyntaxKind::L_BRACE | SyntaxKind::EOF | SyntaxKind::SEMI
    ) {
        at = match end_of_heritage(p, next.start) {
            Some(end) => end,
            None if next.break_before => break,
            None => end_of_unit(p, next),
        };
        next = code_at(p, at);
    }
    let has_body =
        next.kind == SyntaxKind::L_BRACE && code_at(p, next.end).kind != SyntaxKind::R_BRACE;
    Some(FieldsOfClass {
        written: fields.into_iter().map(|field| field.text).collect(),
        has_body,
    })
}

/// Reads `field` and the `,` after it. Its type and its value are part of the error over the
/// parentheses, whatever they are.
fn parse_field(p: &mut Parser<'_>, field: &FieldInParens) {
    if let Some(name) = field.name {
        let node = p.start();
        skip_to(p, name);
        if p.at(SyntaxKind::NAME) {
            parse_name_def(p);
        }
        skip_to(p, field.end);
        node.complete_unless_empty(p, SyntaxKind::FIELD_DECL);
    }
    let comma = code_at(p, field.end);
    let next = if comma.kind == SyntaxKind::COMMA {
        comma.end
    } else {
        field.end
    };
    skip_to(p, next);
}

/// Whether the types that a record is made from stand at the cursor, as other languages write them:
/// `: Base(x)`, `implements Shape`. They're part of the same mistake.
fn at_other_types(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COLON) || p.at_contextual_kw("implements") || p.at_contextual_kw("extends")
}
