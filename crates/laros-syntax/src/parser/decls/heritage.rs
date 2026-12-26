//! What another language has a type build on: `extends Base`, `implements Shape`, or, as in C#, Kotlin
//! and Swift, `: Base`, and the bounds behind that, `where T : class`.
//!
//! Nothing builds on another type in Laros (Language specification → Types → Interfaces), and only a
//! function has bounds. So all of it is one error, and the rest of the declaration is read as ever.

use laros_base::TextRange;
use laros_diagnostics::messages::S198;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::decls::script_function::{after_type_params, bump_to};

/// Whether a line, or what's left of one, starts with some of it at the cursor.
fn at_heritage(p: &mut Parser<'_>) -> bool {
    let is_sign = p.at(SyntaxKind::COLON) && !p.nth_break_before(1);
    let is_word =
        p.at(SyntaxKind::NAME) && matches!(p.current_text(), "extends" | "implements" | "where");
    (is_sign || is_word) && p.nth(1) == SyntaxKind::NAME
}

/// Takes all of it at the cursor, on this line and those below, up to the `end` behind it, into the
/// node open around it, an error node.
pub(crate) fn skip_heritage(p: &mut Parser<'_>, end: SyntaxKind) {
    while at_heritage(p) {
        p.bump();
        while !(p.at(end) || at_end_of_types(p)) {
            p.skip_construct();
        }
    }
}

/// Whether the types behind an `extends` or the like end at the cursor, or a clause of a component's
/// starts. A `,` or a sign like it goes on on the next line.
fn at_end_of_types(p: &mut Parser<'_>) -> bool {
    let goes_on = p
        .last_token_range()
        .is_some_and(|last| matches!(&p.text()[last], "," | "&" | "+" | ":" | "where"));
    let is_clause = matches!(p.current_text(), "requires" | "uses" | "reports");
    ((p.current_break_before() || is_clause) && !goes_on)
        || matches!(
            p.current(),
            SyntaxKind::L_BRACE | SyntaxKind::R_BRACE | SyntaxKind::SEMI | SyntaxKind::EOF
        )
        || p.at_enclosing_close_bracket()
}

/// Refuses it at the cursor, up to the `end` behind it, and returns whether some stood there.
pub(super) fn refuse_heritage(p: &mut Parser<'_>, end: SyntaxKind) -> bool {
    if !at_heritage(p) {
        return false;
    }
    if p.at_contextual_kw("where") {
        refuse_limit(p, end);
        return true;
    }
    let is_said = p.said_at_cursor();
    let from = p.checkpoint();
    let err = p.start();
    skip_heritage(p, end);
    err.complete(p, SyntaxKind::ERROR);
    if let Some(written) = p.span_since(from).filter(|_| !is_said) {
        p.error_at(S198::Extends {}, written);
    }
    true
}

/// Refuses the `where T is Comparable` at the cursor, up to the `end` behind it: only a function has one.
fn refuse_limit(p: &mut Parser<'_>, end: SyntaxKind) {
    let before = p.last_token_range().map(TextRange::end);
    let name = p.nth_range(1);
    let from = p.checkpoint();
    let err = p.start();
    skip_heritage(p, end);
    err.complete(p, SyntaxKind::ERROR);
    if let (Some(before), Some(written)) = (before, p.span_since(from)) {
        let message = S198::LimitElsewhere {
            name: p.quote(name),
        };
        let taken_out = TextRange::new(before, written.end());
        p.error_with_wider_fix(message, written, taken_out, "");
    }
}

/// Takes the type parameters at the cursor, after a declaration's name, and what stands after them
/// into the node open around it, an error node.
pub(crate) fn bump_types_after_name(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::LT) && !p.current_break_before() {
        let start = p.nth_offset(0);
        let open = code_at(p, start);
        let end = after_type_params(p, open).map_or(start, |next| next.start);
        bump_to(p, end);
    }
    skip_heritage(p, SyntaxKind::L_BRACE);
}
