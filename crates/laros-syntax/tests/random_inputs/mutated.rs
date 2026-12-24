//! Mutations of real text: the spec's Laros examples and the sources of the workspace's
//! snapshots, edited a few times each (tokens or characters deleted, inserted, duplicated or
//! swapped, lines moved, line breaks changed, the text cut short), and one in ten left whole.
//! Each goes through the parser entry its original is written for, as the doc-example tests
//! choose it, so a `match`'s arms reach the parser of arms, and a `config` block's entries
//! theirs.

use std::collections::HashSet;
use std::sync::OnceLock;

use laros_docs::{Entry, choose_entry};
use laros_test_support::fuzz::{
    Exercised, Failure, Fuzz, Input, Rng, corpus, mutate, mutation_count,
};

use crate::check_input;
use crate::invariants::ENTRIES;

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 5_000;

pub(crate) const fn label(entry: Entry) -> &'static str {
    match entry {
        Entry::File => "file",
        Entry::Body => "body",
        Entry::Content => "content",
        Entry::ConfigEntries => "config",
        Entry::MatchArms => "match arms",
    }
}

/// The entry of a mutated text: half the time any of the five, so the rare ones are common
/// enough, else the drawn example's.
fn mutated(rng: &mut Rng) -> Input {
    let wanted = rng.one_in(2).then(|| *rng.pick(&ENTRIES));
    loop {
        let example = rng.pick(corpus());
        let entry = label(choose_entry(&example.text));
        if wanted.is_none_or(|wanted| wanted == entry) {
            let count = mutation_count(rng);
            return Input::one(entry, mutate(rng, &example.text, count));
        }
    }
}

fn check_mutated(input: &Input) -> Result<Exercised, Failure> {
    static ORIGINALS: OnceLock<HashSet<&'static str>> = OnceLock::new();
    let originals = ORIGINALS.get_or_init(|| corpus().iter().map(|e| e.text.as_str()).collect());
    let mut exercised = check_input(input)?;
    for (_, text) in &input.files {
        let is_original = originals.contains(text.as_str());
        exercised.push(if is_original { "whole" } else { "edited" });
    }
    Ok(exercised)
}

#[test]
fn mutated_spec_examples_and_snapshot_sources_parse_losslessly_with_every_range_in_bounds() {
    let summary = Fuzz::new("mutated syntax", CASES).run(mutated, check_mutated);
    for entry in ENTRIES {
        summary.assert_share(entry, 15);
    }
    summary.assert_share("edited", 2);
    summary.assert_share("whole", 20);
}
