//! The strings a declaration is written with: a path, a test's name, a name Laros can't spell. And
//! the one left open where none can stand.

use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::{Parser, expr, note};

/// Whether a string on one line starts at lookahead token `n`.
pub(super) fn at_string(p: &mut Parser<'_>, n: usize) -> bool {
    matches!(p.nth(n), SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING)
}

/// A string of plain text, which is read before any code runs: `what` it is, and the `part` of it
/// to write out. A `${ }` in it is one error, at its first, whatever stands in it. In a string left
/// open, that one's error is the string's (Language specification → Modules → Imports, rules 2 and
/// 6; Language specification → Declarations → Other declarations, rule 8).
pub(super) fn parse_plain_string(p: &mut Parser<'_>, what: NoteId, part: NoteId) {
    let before = p.checkpoint();
    let (first_hole, said) = if string_left_open_at(p, 0) {
        let (_, hole) = expr::parse_string(p);
        (hole, p.found_mistake_since(before))
    } else {
        let ((_, hole), swallowed) = p.quietly(expr::parse_string);
        p.report_unless_said(swallowed, hole.is_some());
        (hole, false)
    };
    if let Some(hole) = first_hole
        && !said
    {
        p.error_over(Code::S160, hole, [note(what), note(part)]);
    }
}

/// Whether a string starts at lookahead token `n`, a tagged one too, that isn't closed on its line.
pub(in crate::parser) fn string_left_open_at(p: &mut Parser<'_>, n: usize) -> bool {
    let quote = n + usize::from(p.nth(n) == SyntaxKind::TAGGED_STRING_NAME);
    at_string(p, quote) && {
        let quote = usize::from(p.nth_range(quote).start());
        code_at(p, quote).kind == SyntaxKind::STRING_OPEN
    }
}

/// Reads the string left open at the cursor, if there's one, where no string can stand, as an
/// error node with the string's own error, and returns whether there was. What was to stand there
/// may be in its text, as the rest of the line is, so its error is the one (Compiler → 10. The
/// front end → The parser → Recovery, rule 3).
pub(super) fn skip_string_left_open(p: &mut Parser<'_>) -> bool {
    let left_open = string_left_open_at(p, 0);
    if left_open {
        let err = p.start();
        p.eat(SyntaxKind::TAGGED_STRING_NAME);
        expr::parse_string_expr(p);
        err.complete(p, SyntaxKind::ERROR);
    }
    left_open
}
