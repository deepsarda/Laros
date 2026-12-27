//! The strings a declaration is written with: a path, a test's name, a name Laros can't spell. And
//! the one left open where none can stand.

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::{Parser, expr};

/// Whether a string on one line starts at lookahead token `n`.
pub(super) fn at_string(p: &mut Parser<'_>, n: usize) -> bool {
    matches!(p.nth(n), SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING)
}

/// Whether a path stands at the cursor, on the line of what's before it. The `from` of `from"./a"` touches it,
/// so the lexer reads the two as a tagged string.
pub(super) fn at_path_on_line(p: &mut Parser<'_>) -> bool {
    !p.current_break_before() && (at_string(p, 0) || p.at(SyntaxKind::TAGGED_STRING_NAME))
}

/// Whether a string starts at lookahead token `n`, a tagged one too, that isn't closed on its line.
pub(super) fn string_left_open_at(p: &mut Parser<'_>, n: usize) -> bool {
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
pub(in crate::parser) fn skip_string_left_open(p: &mut Parser<'_>) -> bool {
    let left_open = string_left_open_at(p, 0);
    if left_open {
        let from = p.checkpoint();
        let err = p.start();
        p.eat(SyntaxKind::TAGGED_STRING_NAME);
        expr::parse_string_expr(p);
        err.complete(p, SyntaxKind::ERROR);
        // The look ahead reads an element in a hole as code, where a `/*` hides the quote.
        if !p.found_mistake_since(from)
            && let Some(string) = p.span_since(from)
        {
            p.error_leftover(string);
        }
    }
    left_open
}
