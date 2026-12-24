//! The patterns of an arm, as Laros and other languages write several of them: `A | B` here, and
//! `case A, B:` or `case A: case B:` there, or only `A, B`, with Kotlin's `->` after them.
//!
//! **A `,` between two patterns stands for the `|`** (Language specification → Patterns → Grammar), so all
//! of them are one arm's in the tree, and the arm's one error writes them all: none may be lost.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::arms::is_in_pattern;
use crate::parser::expr::code_to_write::{LEFT_OUT, code_since};
use crate::parser::expr::foreign_arms::{ArmWord, is_sign, sign_stands_at, word_at};
use crate::parser::expr::patterns::parse_pattern;
use crate::parser::parts::end_of_unit;
use crate::parser::{Checkpoint, Marker, Parser};

/// Whether a pattern can start with a token of `kind`, straight after a `case`. A `|` can't, nor a
/// `(`: `case | default => 1` and `case(1)` are Laros's own.
pub(super) const fn starts_pattern(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NAME
            | SyntaxKind::UNDERSCORE
            | SyntaxKind::NUMBER
            | SyntaxKind::DURATION_LIT
            | SyntaxKind::SIZE_LIT
            | SyntaxKind::PERCENT_LIT
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::MULTILINE_STRING_OPEN
            | SyntaxKind::BAD_STRING
            | SyntaxKind::KW_NULL
            | SyntaxKind::KW_TRUE
            | SyntaxKind::KW_FALSE
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
    )
}

/// Whether the `,` at the cursor, straight after a pattern, leads to another one of the same arm: on its
/// line, or on the line below when that [goes on](goes_on_below) with the arm.
pub(super) fn at_another_pattern(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COMMA)
        && (starts_pattern(p.nth(1)) || p.nth(1) == SyntaxKind::MINUS)
        && (!p.nth_break_before(1) || goes_on_below(p))
}

/// Whether the line below the `,` at the cursor goes on with the patterns before it: it's patterns too,
/// up to an arrow, or up to a `,` at its end.
fn goes_on_below(p: &mut Parser<'_>) -> bool {
    let start = p.nth_offset(1);
    let mut at = start;
    let mut before = SyntaxKind::COMMA;
    loop {
        let token = code_at(p, at);
        if token.break_before && at != start {
            return before == SyntaxKind::COMMA;
        }
        at = match token.kind {
            SyntaxKind::FAT_ARROW => return true,
            _ if is_sign(p, token) => return true,
            SyntaxKind::COMMA => token.end,
            kind if is_in_pattern(kind) => end_of_unit(p, token),
            _ => return false,
        };
        before = token.kind;
    }
}

/// The patterns of an arm, as Laros writes them.
#[derive(Debug)]
pub(super) struct Labels {
    patterns: Vec<String>,
    /// One of them takes any value.
    take_any: bool,
    /// None has a mistake that Laros's form would have too.
    pub(super) are_right: bool,
}

impl Labels {
    /// The labels of the arm at the cursor, which starts with `word`: each of them, as one node.
    pub(super) fn read_from_word(p: &mut Parser<'_>, word: ArmWord) -> Self {
        let mut labels = Self::none();
        let several = p.start();
        labels.read(p, Some(word));
        let mut is_one = true;
        while let Some(next) = skip_to_next_label(p, word) {
            labels.read(p, next);
            is_one = false;
        }
        complete_several(p, several, is_one);
        labels
    }

    /// The patterns of the arm that began at `arm`, whose first is read, and which are to be `several` in
    /// one node. Gives the first `,` between them too.
    pub(super) fn read_after_first(
        p: &mut Parser<'_>,
        several: Marker,
        arm: Checkpoint,
    ) -> (Self, Option<TextRange>) {
        let mut labels = Self::none();
        labels.add(p, arm);
        let mut comma = None;
        while at_another_pattern(p) {
            comma.get_or_insert(p.current_range());
            skip_between(p);
            labels.read(p, None);
        }
        complete_several(p, several, comma.is_none());
        (labels, comma)
    }

    const fn none() -> Self {
        Self {
            patterns: Vec::new(),
            take_any: false,
            are_right: true,
        }
    }

    /// Reads the pattern at the cursor, behind the `word` it starts with.
    fn read(&mut self, p: &mut Parser<'_>, word: Option<ArmWord>) {
        if matches!(word, Some(ArmWord::Default | ArmWord::Else)) {
            let any = p.start();
            p.bump_remap(Some(SyntaxKind::UNDERSCORE));
            any.complete(p, SyntaxKind::WILDCARD_PAT);
            self.take_any = true;
            return;
        }
        if word.is_some() {
            let refused = p.start();
            p.bump();
            refused.complete(p, SyntaxKind::ERROR);
        }
        let before = p.checkpoint();
        parse_pattern(p);
        self.add(p, before);
    }

    /// Adds the pattern read since `before`.
    fn add(&mut self, p: &Parser<'_>, before: Checkpoint) {
        match code_since(p, before) {
            Some(code) => self.patterns.push(code),
            None => self.are_right = false,
        }
    }

    pub(super) fn in_laros(&self) -> String {
        if self.take_any {
            "_".to_owned()
        } else if self.are_right {
            self.patterns.join(" | ")
        } else {
            LEFT_OUT.to_owned()
        }
    }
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

/// Skips what stands between the pattern before the cursor and the next one of the same arm, which
/// starts with `first`: the `:` of `case 1: case 2:`, or the `,` of `case 1, 2:`. Gives the next
/// one's word, if it has one.
fn skip_to_next_label(p: &mut Parser<'_>, first: ArmWord) -> Option<Option<ArmWord>> {
    let next = word_at(p, 1).filter(|&word| word != ArmWord::Else);
    let goes_on = match p.current() {
        SyntaxKind::COLON => sign_stands_at(p, 0) && next.is_some(),
        SyntaxKind::COMMA => {
            let takes_several = matches!(first, ArmWord::Case | ArmWord::Is);
            takes_several && ((next.is_some() && !p.nth_break_before(1)) || at_another_pattern(p))
        }
        _ => false,
    };
    goes_on.then(|| {
        skip_between(p);
        next
    })
}

/// Skips the token between two patterns.
fn skip_between(p: &mut Parser<'_>) {
    let between = p.start();
    p.bump();
    between.complete(p, SyntaxKind::ERROR);
}
