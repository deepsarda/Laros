//! The patterns of an arm. Laros writes `A | B` for several of them, and other languages `A, B` or
//! `case A: case B:` (Language specification → Patterns → Grammar). All of them are one arm's in the tree,
//! with one error for the arm.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::messages::S071;

use crate::SyntaxKind;
use crate::parser::expr::arms::is_in_pattern;
use crate::parser::expr::foreign_arms::word_at;
use crate::parser::expr::patterns::parse_pattern;
use crate::parser::{Marker, Parser};

/// Whether a pattern can start with a token of `kind`, straight after a `case` or a `,`. A `|` can't, nor a
/// `(`: `case | default => 1` and `case(1)` are Laros's own.
pub(super) const fn starts_pattern(kind: SyntaxKind) -> bool {
    match kind {
        SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN | SyntaxKind::BAD_STRING => {
            true
        }
        SyntaxKind::DOT | SyntaxKind::PIPE | SyntaxKind::L_PAREN => false,
        kind => is_in_pattern(kind),
    }
}

/// Reads the patterns that an arm of Laros starts with. Returns `false` when none can start at the cursor,
/// which has its error then.
pub(super) fn parse_patterns(p: &mut Parser<'_>) -> bool {
    let several = p.start();
    let has_pattern = parse_pattern(p);
    let mut commas = Vec::new();
    while has_pattern && at_another_pattern(p) {
        let comma = p.current_range();
        commas.push(p.with_blanks_behind(comma));
        skip_token(p);
        parse_pattern(p);
    }
    complete_several(p, several, commas.is_empty());
    if let Some(first) = commas.first() {
        let comma = TextRange::at(first.start(), TextSize::of(','));
        let bars = commas.into_iter().map(|comma| (comma, " | ".to_owned()));
        p.error_with_changes(S071::SeveralCases {}, comma, bars);
    }
    has_pattern
}

/// Reads the labels of the arm at the cursor, which starts with [`case` or `default`](word_at).
pub(super) fn read_labels(p: &mut Parser<'_>) {
    let several = p.start();
    let mut is_one = true;
    read_label(p);
    while at_another_pattern(p) || (p.at(SyntaxKind::COLON) && word_at(p, 1)) {
        skip_token(p);
        read_label(p);
        is_one = false;
    }
    complete_several(p, several, is_one);
}

/// Reads the pattern at the cursor, with the word it may start with.
fn read_label(p: &mut Parser<'_>) {
    if word_at(p, 0) {
        if p.at_contextual_kw("default") {
            let any = p.start();
            p.bump_remap(Some(SyntaxKind::UNDERSCORE));
            any.complete(p, SyntaxKind::WILDCARD_PAT);
            return;
        }
        skip_token(p);
    }
    parse_pattern(p);
}

/// Whether the `,` at the cursor, straight after a pattern, leads to another one of the same arm.
fn at_another_pattern(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COMMA) && starts_pattern(p.nth(1))
}

/// Ends the node of an arm's `several` patterns, or takes it back where there `is_one`, which is a node of
/// its own.
fn complete_several(p: &mut Parser<'_>, several: Marker, is_one: bool) {
    if is_one {
        several.abandon(p);
    } else {
        several.complete(p, SyntaxKind::OR_PAT);
    }
}

/// Takes the token at the cursor as an error node.
pub(super) fn skip_token(p: &mut Parser<'_>) {
    let skipped = p.start();
    p.bump();
    skipped.complete(p, SyntaxKind::ERROR);
}
