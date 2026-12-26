//! The `->` of C++ and PHP before a member's name, `user->name`, and PHP's `?->`. Laros reads a member with
//! a `.` or a `?.` (Language specification → Lexical structure → Operators and punctuation), so it's read as
//! that one. Each has its row in the table of words.
//!
//! **The same two characters are the arrow of a lambda** in Java and Kotlin. One that touches a name on each
//! side reads a member, and any other is a lambda's: `x -> x * 2`.
//!
//! PHP and C++ call the object of a method `this`. What that is in Laros depends on where it stands: `self`
//! in an `impl`, and elsewhere nothing, since a value has its own name. The name's own error says which
//! (`F008`), so the one here is of the arrow alone.

use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::expr::postfix::parse_member_name;
use crate::parser::{CompletedMarker, Parser};

/// Whether an arrow at the cursor reads a member of the value before it, and touches both: `user->name`.
pub(super) fn at_arrow_member(p: &mut Parser<'_>) -> bool {
    let arrow = usize::from(p.at(SyntaxKind::QUESTION));
    p.nth(arrow) == SyntaxKind::MINUS
        && (arrow == 0 || p.nth_is_contiguous_with_prev(arrow))
        && p.nth(arrow + 1) == SyntaxKind::GT
        && p.nth_is_contiguous_with_prev(arrow + 1)
        && !p.blank_before_current()
        && touches_member_name(p, arrow + 2)
}

/// Whether a member's name stands at lookahead token `n`, straight behind the arrow before it.
pub(super) fn touches_member_name(p: &mut Parser<'_>, n: usize) -> bool {
    let kind = p.nth(n);
    let is_name = matches!(kind, SyntaxKind::NAME | SyntaxKind::TAGGED_STRING_NAME)
        || kind.is_reserved_keyword();
    is_name && p.nth_is_contiguous_with_prev(n)
}

/// Reads the [arrow](at_arrow_member) at the cursor, behind `value`, and the member's name.
pub(super) fn parse_arrow_member(p: &mut Parser<'_>, value: CompletedMarker) -> CompletedMarker {
    let member = value.precede(p);
    let before = p.checkpoint();
    let (kind, word) = if p.at(SyntaxKind::QUESTION) {
        (SyntaxKind::QUESTION_DOT, "?->")
    } else {
        (SyntaxKind::DOT, "->")
    };
    p.bump_joined(kind, word.len()); // each of its characters is a token
    if let Some(arrow) = p.span_since(before) {
        p.error_of_word(word, Place::Between, arrow);
    }
    parse_member_name(p);
    member.complete(p, SyntaxKind::FIELD_EXPR)
}
