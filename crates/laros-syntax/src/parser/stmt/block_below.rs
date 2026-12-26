//! Whether a block follows a word and its parentheses, as in `switch (a) {` and `whlie (a) {`. That
//! tells a statement's word from the name of a function that's called (Language specification →
//! Statements → Statements of other languages).
//!
//! C# and PHP write the block's `{` on the line below. **There the two lines may be correct code**: a
//! call of the program's own `switch`, and a map. So the `{` counts only where nothing else reads right:
//! the word starts its line, the file has nothing by its name, and what the braces hold is no map's and
//! no record's. Empty ones may be a map, so `switch(a)` above `{}` stays a call.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::expr::{is_name_of_file, start_with_statement};
use crate::parser::parts::end_of_unit;
use crate::parser::stmt::misplaced::starts_value;
use crate::parser::stmt::parens::{TokensAhead, close_of, next_after};

/// Whether `( … ) {` follows the word at lookahead token `word`: with the `{` on the `)`'s line, or on
/// one below, where nothing but a block can be meant.
pub(super) fn has_block(p: &mut Parser<'_>, word: usize) -> bool {
    let Some(after) = next_after(p, word + 1) else {
        return false;
    };
    after.kind == SyntaxKind::L_BRACE
        && (!after.break_before
            || (!p.nth_break_before(word + 1)
                && is_no_name_on_its_line(p, word)
                && (holds_no_argument(p, word + 1) || is_block(p, after.start))))
}

/// Whether the word at lookahead token `word` stands alone above a block, as `else` does in C#.
pub(super) fn is_alone_above_block(p: &mut Parser<'_>, word: usize) -> bool {
    let next = word + 1;
    if p.nth(next) != SyntaxKind::L_BRACE || !p.nth_break_before(next) {
        return false;
    }
    let open = usize::from(p.nth_range(next).start());
    is_no_name_on_its_line(p, word) && is_block(p, open)
}

/// Whether the word at lookahead token `word` starts its line, or stands behind the `@` that does, and
/// is no name that the file declares or imports.
fn is_no_name_on_its_line(p: &mut Parser<'_>, word: usize) -> bool {
    let at = usize::from(p.nth_range(word).start());
    let line = p.line_starts[p.next_line(at).saturating_sub(1)];
    let before = p.text()[line..at].trim_start();
    let name = p.nth_text(word);
    matches!(before, "" | "@") && !is_name_of_file(p, name)
}

/// Whether what the parentheses at lookahead token `open` hold is no call's: two names stand side by
/// side in them, as in `(Todo t of todos)` and `(todos as t)`, or a `;` does.
pub(super) fn holds_no_argument(p: &mut Parser<'_>, open: usize) -> bool {
    let Some((close, _)) = close_of(p, open) else {
        return false;
    };
    let mut tokens = TokensAhead::from(open + 1);
    let mut depth = 0_usize;
    let mut after_name = false;
    loop {
        let token = tokens.next(p);
        if token.start >= close.start {
            return false;
        }
        let is_name = token.kind == SyntaxKind::NAME && depth == 0;
        let is_separator = token.kind == SyntaxKind::SEMI && depth == 0;
        if (is_name && after_name) || is_separator {
            return true;
        }
        after_name = is_name;
        match token.kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => depth += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
    }
}

/// Whether the braces at byte `open` are a block's: they start with a statement, or with an arm.
fn is_block(p: &mut Parser<'_>, open: usize) -> bool {
    start_with_case(p, open) || start_with_pattern(p, open) || start_with_statement(p, open)
}

/// Whether the braces after the word at the cursor and its parentheses start with an arm, Laros's or
/// another language's.
pub(super) fn is_before_arms(p: &mut Parser<'_>) -> bool {
    next_after(p, 1)
        .is_some_and(|open| start_with_case(p, open.start) || start_with_pattern(p, open.start))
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
        let ends = matches!(
            token.kind,
            SyntaxKind::COLON
                | SyntaxKind::COMMA
                | SyntaxKind::SEMI
                | SyntaxKind::R_PAREN
                | SyntaxKind::R_BRACKET
                | SyntaxKind::R_BRACE
                | SyntaxKind::EOF
        );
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
