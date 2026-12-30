//! Pairs of constructs. One that's read once however often it's written may be read again for each
//! one of another kind: the blank lines above a sum, once for each `+`. So each construct is
//! written with each other, all of one and then all of the other, or in turns. Blank lines, spaces
//! and comments come before each construct too, since they may stand in every place.

use std::collections::HashSet;

use super::shapes::{constructs, row};
use super::text::{Part, Shape, Text};
use crate::fuzz::{Fuzz, Rng, is_long_run};

/// What stands between tokens and means nothing.
const TRIVIA: [Shape; 5] = [
    row("blank lines", ["", "\n", ""]),
    row("spaces", ["", " ", ""]),
    row("spaces at a line's start", ["\n", " ", ""]),
    row("comments", ["", "<!-- a -->", ""]),
    row("comments on lines", ["", "<!-- a -->\n", ""]),
];

/// The pairs that took longer than linear time before, and `count` drawn at random, or every one
/// there is in a long run.
#[must_use]
pub fn pairs(count: usize) -> Vec<Text> {
    let constructs: Vec<&Shape> = constructs().collect();
    if is_long_run() {
        return every_pair(&constructs);
    }
    let mut rng = Fuzz::new("pairs of shapes", count).rng(0);
    let mut pairs = slow_before(&constructs);
    pairs.extend(drawn(&constructs, count, &mut rng));
    pairs
}

fn slow_before(constructs: &[&Shape]) -> Vec<Text> {
    let named = |name| {
        let mut all = TRIVIA.iter().chain(constructs.iter().copied());
        all.find(|shape| shape.name == name).expect("a construct")
    };
    let closers = named("closers of other brackets");
    vec![
        then(closers, named("unclosed string holes"), closers),
        trivia_before(named("spaces"), named("unclosed quoted attribute holes")),
        trivia_before(named("blank lines"), named("clauses")),
    ]
}

/// Half of them are trivia before a construct: no other text stands in so many places.
pub(super) fn drawn(constructs: &[&Shape], count: usize, rng: &mut Rng) -> Vec<Text> {
    let mut seen = HashSet::new();
    std::iter::repeat_with(|| {
        let (first, second) = (rng.pick(constructs), rng.pick(constructs));
        match rng.below(6) {
            0 => then(first, second, first),
            1 => then(first, second, second),
            2 => in_turns(first, second),
            _ => trivia_before(rng.pick(&TRIVIA), second),
        }
    })
    .filter(|pair| seen.insert(pair.parts.clone()))
    .take(count)
    .collect()
}

pub(super) fn every_pair(constructs: &[&Shape]) -> Vec<Text> {
    let mut seen = HashSet::new();
    let mut pairs = Vec::new();
    for second in constructs {
        pairs.extend(TRIVIA.map(|trivia| trivia_before(&trivia, second)));
        for first in constructs {
            pairs.extend([
                then(first, second, first),
                then(first, second, second),
                in_turns(first, second),
            ]);
        }
    }
    pairs.retain(|pair| seen.insert(pair.parts.clone()));
    pairs
}

/// All of `first` around all of `second`, where `place` has its own.
fn then(first: &Shape, second: &Shape, place: &Shape) -> Text {
    Text::new(
        format!("{}, then {}", first.name, second.name),
        &[first.levels, second.levels],
        [
            Part::Once(place.before),
            Part::Repeated(first.open.to_owned()),
            Part::Repeated(second.open.to_owned()),
            Part::Once(second.middle),
            Part::Repeated(second.close.to_owned()),
            Part::Once(first.middle),
            Part::Repeated(first.close.to_owned()),
            Part::Once(place.after),
        ],
    )
}

/// All of `trivia` and then all of `construct`, in its own place.
fn trivia_before(trivia: &Shape, construct: &Shape) -> Text {
    Text::new(
        format!("{} before {}", trivia.name, construct.name),
        &[construct.levels],
        [
            Part::Once(construct.before),
            Part::Once(trivia.before),
            Part::Repeated(trivia.open.to_owned()),
            Part::Repeated(construct.open.to_owned()),
            Part::Once(construct.middle),
            Part::Repeated(construct.close.to_owned()),
            Part::Once(construct.after),
        ],
    )
}

/// The two in turns, each inside the one before, where `first` has its own.
fn in_turns(first: &Shape, second: &Shape) -> Text {
    Text::new(
        format!("{} and {} in turns", first.name, second.name),
        &[first.levels, second.levels],
        [
            Part::Once(first.before),
            Part::Repeated(format!("{}{}", first.open, second.open)),
            Part::Once(second.middle),
            Part::Repeated(format!("{}{}", second.close, first.close)),
            Part::Once(first.after),
        ],
    )
}
