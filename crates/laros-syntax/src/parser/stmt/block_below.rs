//! Whether a block follows a word and its parentheses, as in `unless (a) {` and `whlie (a) {`. That
//! tells a statement's word from the name of a function that's called (Language specification →
//! Statements → Statements of other languages).
//!
//! C# and PHP write the block's `{` on the line below. **There the two lines may be correct code**: a
//! call of the program's own `unless`, and a map. So the `{` counts only where nothing else reads right:
//! the word starts its line, and what the braces hold is no map's and no record's. Empty ones may be a
//! map, so `unless(a)` above `{}` stays a call.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::expr::start_with_statement;
use crate::parser::parts::end_of_unit;
use crate::parser::stmt::misplaced::starts_value;
use crate::parser::stmt::parens::{close_of, next_after};
use crate::parser::tag_starts::TagStarts;

/// Whether `( … ) {` follows the word at lookahead token `word`: with the `{` on the `)`'s line, or on
/// one below, where nothing but a block can be meant.
pub(super) fn has_block(p: &mut Parser<'_>, word: usize) -> bool {
    let Some(after) = next_after(p, word + 1) else {
        return false;
    };
    after.kind == SyntaxKind::L_BRACE
        && (!after.break_before
            || (!p.nth_break_before(word + 1)
                && starts_its_line(p, word)
                && (holds_no_argument(p, word + 1) || is_block(p, after.start))))
}

/// Whether the word at lookahead token `word` starts its line, or stands behind the `@` that does.
fn starts_its_line(p: &mut Parser<'_>, word: usize) -> bool {
    let at = usize::from(p.nth_range(word).start());
    let line = p.line_starts[p.next_line(at).saturating_sub(1)];
    let before = p.text()[line..at].trim_start();
    matches!(before, "" | "@")
}

/// Whether what the parentheses at lookahead token `open` hold is no call's: two names stand side by
/// side in them, as in `(Todo t of todos)` and `(todos as t)`, or a `;` does.
fn holds_no_argument(p: &mut Parser<'_>, open: usize) -> bool {
    let Some((close, _)) = close_of(p, open) else {
        return false;
    };
    let inside = usize::from(p.nth_range(open).end());
    p.with_text_to(close.start, |p| {
        let mut tags = TagStarts::after(SyntaxKind::COMMA);
        let mut token = code_at(p, inside);
        let mut after_name = false;
        while token.kind != SyntaxKind::EOF {
            let is_name = token.kind == SyntaxKind::NAME;
            if (is_name && after_name) || token.kind == SyntaxKind::SEMI {
                return true;
            }
            after_name = is_name;
            let end = p.pass_unit(token, &mut tags);
            token = code_at(p, end);
        }
        false
    })
}

/// Whether the braces at byte `open` are a block's: they start with a statement, or with an arm.
fn is_block(p: &mut Parser<'_>, open: usize) -> bool {
    start_with_case(p, open) || start_with_pattern(p, open) || start_with_statement(p, open)
}

/// Whether the braces at byte `open` start with another language's `case 1:`. No key of a map has a name
/// and a value side by side.
fn start_with_case(p: &mut Parser<'_>, open: usize) -> bool {
    let first = code_at(p, open + 1);
    let second = code_at(p, first.end);
    first.kind == SyntaxKind::NAME
        && !second.break_before
        && (second.kind == SyntaxKind::STRING_CLOSE || starts_value(second.kind))
}

/// Whether the braces at byte `open` start with a pattern and its `=>`, which no map has.
pub(super) fn start_with_pattern(p: &mut Parser<'_>, open: usize) -> bool {
    /// In tokens, or pairs of brackets.
    const LONGEST_PATTERN: usize = 32;
    let mut token = code_at(p, open + 1);
    for read in 0..LONGEST_PATTERN {
        let ends = token.kind == SyntaxKind::COLON || token.kind.ends_value();
        if ends || (read > 0 && token.break_before) {
            return false;
        }
        if token.kind == SyntaxKind::FAT_ARROW {
            return read > 0;
        }
        let end = end_of_unit(p, token);
        token = code_at(p, end);
    }
    false
}
