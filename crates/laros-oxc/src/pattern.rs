//! What's wrong with the pattern of a `regex("…")` (Language specification → Modules → The pattern passed to regex).
//!
//! Oxc decides whether a pattern is wrong, and where. It names its mistakes only in sentences, so the kind comes from
//! the characters at that place.

use oxc_allocator::Allocator;
use oxc_regular_expression::ast::{BoundaryAssertion, BoundaryAssertionKind};
use oxc_regular_expression::visit::Visit;
use oxc_regular_expression::{LiteralParser, Options};

use crate::roomy::with_room_for;

/// A mistake in a pattern. The texts are as the pattern has them, so with one backslash where a string writes two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternMistake {
    /// A `[` or a `(` without the sign that closes it.
    NeverClosed { opens: char },
    /// A `)`, a `]` or a `}` that closes nothing.
    ClosesNothing { closes: char },
    /// A `*`, a `+` or a `?` behind nothing that can repeat.
    NothingToRepeat { sign: char },
    /// A `{` without the number of times that something repeats.
    BraceWithoutNumber,
    /// A backslash in front of a character that it means nothing with, like `\@`.
    MeansNothing { behind: char },
    /// A `-` next to a set, like `\w-.` in `[\w-.]`.
    RangeWithSet { set: String },
    /// A range whose first character comes behind its last one, like `9-0`.
    Backwards { first: String, last: String },
    /// Any other, with the pattern from there on.
    Other { rest: String },
}

/// The characters that a backslash means something with, but not without the right ones behind them, like `\u{1F600}`.
const NEEDS_MORE: &str = "ckpPux0123456789";

/// How much of the stack Oxc takes for one `(`, the only sign that nests, at most. In a debug build it was 17.5 kB.
const ROOM_PER_GROUP: usize = 32 * 1024;

/// The first mistake in `pattern`, which is JavaScript's in Unicode mode. `None` where there's none.
pub fn mistake_in_pattern(pattern: &str) -> Option<PatternMistake> {
    let groups = pattern.matches('(').count();
    let mistake = with_room_for(groups, ROOM_PER_GROUP, || {
        let allocator = Allocator::default();
        let parser = LiteralParser::new(&allocator, pattern, Some("u"), Options::default());
        match parser.parse() {
            Ok(read) => {
                let mut ahead = Ahead { first: None };
                ahead.visit_pattern(&read);
                ahead.first.map(|start| other_from(pattern, start))
            }
            Err(error) => {
                // Of two groups with the same name, the second is one too many.
                let Some(label) = error.labels.last() else {
                    return Some(other_from(pattern, 0));
                };
                let start = label.offset() as usize;
                Some(mistake_at(pattern, start, start + label.len() as usize))
            }
        }
    });
    mistake.flatten()
}

/// The first `\A`, `\z` or `\Z`. Oxc reads them as JavaScript may do one day, and no browser does yet.
struct Ahead {
    first: Option<usize>,
}

impl Visit<'_> for Ahead {
    fn visit_boundary_assertion(&mut self, found: &BoundaryAssertion) {
        if let BoundaryAssertionKind::StartBuffer
        | BoundaryAssertionKind::EndBuffer
        | BoundaryAssertionKind::EndBufferOptionalNewline = found.kind
        {
            self.first.get_or_insert(found.span.start as usize);
        }
    }
}

/// The mistake that Oxc found from `start` to `end`.
fn mistake_at(pattern: &str, start: usize, end: usize) -> PatternMistake {
    let (before, rest) = pattern.split_at(start);
    let (marked, behind) = pattern[start..].split_at(end - start);
    // Oxc's place is behind the `(?` of a group that JavaScript doesn't have. That of `\(?` is only a sign.
    if let Some(before) = before.strip_suffix("(?")
        && !is_escaped(before)
    {
        return other_from(pattern, before.len());
    }
    if !behind.is_empty()
        && let Some(set) = set_of_range(marked)
    {
        let set = set.to_owned();
        return PatternMistake::RangeWithSet { set };
    }
    let mut signs = rest.chars();
    match (signs.next(), signs.next()) {
        // The group ends early, at a sign that has no place in it: the `]` of `(a]b)`.
        (Some('('), _) if !behind.is_empty() && !marked.is_empty() => mistake_at(pattern, end, end),
        (Some(opens @ ('(' | '[')), _) => PatternMistake::NeverClosed { opens },
        (Some(closes @ (')' | ']' | '}')), _) => PatternMistake::ClosesNothing { closes },
        (Some(sign @ ('*' | '+' | '?')), _) => PatternMistake::NothingToRepeat { sign },
        (Some('{'), _) if marked.is_empty() => PatternMistake::BraceWithoutNumber,
        (Some('\\'), Some(behind)) if marked == "\\" && !NEEDS_MORE.contains(behind) => {
            PatternMistake::MeansNothing { behind }
        }
        // Oxc's place begins at the `-`.
        _ if let Some(last) = marked.strip_prefix('-') => {
            let mut before = before.chars();
            let sign = before.next_back().unwrap_or('-');
            let first = if is_escaped(before.as_str()) {
                format!("\\{sign}")
            } else {
                sign.to_string()
            };
            let last = last.to_owned();
            PatternMistake::Backwards { first, last }
        }
        _ => other_from(pattern, start),
    }
}

/// Whether the sign behind `before` has a backslash of its own. Two of them are a `\\` that the pattern looks for.
fn is_escaped(before: &str) -> bool {
    let backslashes = before.len() - before.trim_end_matches('\\').len();
    backslashes % 2 == 1
}

fn other_from(pattern: &str, start: usize) -> PatternMistake {
    let rest = pattern[start..].to_owned();
    PatternMistake::Other { rest }
}

/// The side of the range `marked` that stands for many characters: the `\w` of `\w-.` and of `+-\w`.
fn set_of_range(marked: &str) -> Option<&str> {
    let (first, last) = marked.split_once('-')?;
    let is_one = first.starts_with('\\') || first.chars().count() == 1;
    let is_set = |side: &&str| {
        let mut signs = side.chars();
        signs.next() == Some('\\') && signs.next().is_some_and(|sign| "dDsSwWpP".contains(sign))
    };
    is_one.then(|| [first, last].into_iter().find(is_set))?
}
