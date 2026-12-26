//! Deterministic property testing for the compiler: generated and mutated Laros text, a runner
//! that checks a property on each input on a thread with a 1 MiB stack, and a report of each
//! distinct failure, minimized, with its seed, its case index and its exact input.
//!
//! No external crate makes the inputs: a seeded [`Rng`] does, so a failure reproduces exactly from
//! the seed and the case index the report prints.
//!
//! - [`generate`] writes Laros text from the spec's grammar, in every lexer mode: smooth, and
//!   then well formed, or roughened with spice, dropped closers and cuts.
//! - [`mutate()`] edits real text: the spec's examples and the snapshots' sources
//!   ([`corpus`]).
//! - [`test_texts`] are the strings of the compiler's own tests: each mistake that somebody thought
//!   of, also those of other languages, and the places that a test puts them in.
//! - [`Fuzz`] runs a check over many cases; [`assert_passes`] runs it on one fixed input;
//!   [`in_time`] is for a test's own list of texts. Work that never finishes ends the process in
//!   all three, after its report: it might take all of the machine's memory.
//! - [`growth`] times work on each construct written many times over: random texts are too
//!   short to show that a compiler's time isn't linear in its input.
//!
//! A normal run is short, for every change. `LAROS_FUZZ_CASES=20x` runs twenty times as many
//! cases of each test, and `LAROS_FUZZ_SEED=1` other cases than the usual ones (see [`Fuzz`]).

#[cfg(test)]
mod busy;
mod corpus;
pub mod generate;
pub mod growth;
mod minimize;
mod mutate;
mod processor_time;
mod rng;
mod runner;
mod smooth_words;
mod test_texts;
#[cfg(test)]
mod tests;
mod words;

pub use corpus::{Example, Origin, corpus, snapshot_sources, spec_examples};
pub use mutate::{mutate, mutation_count, tokens};
pub use processor_time::use_up;
pub use rng::{Rng, seed_of};
pub use runner::{CASE_STACK, Fuzz, Summary, assert_passes, in_time, is_long_run};
pub use test_texts::{PLACE, TestTexts, test_texts};

/// One input of a property test: one or more texts, each with a label, which is a file's
/// path, or the parser entry the text goes through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    pub files: Vec<(String, String)>,
}

impl Input {
    /// One text, labeled `label`.
    #[must_use]
    pub fn one(label: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            files: vec![(label.into(), text.into())],
        }
    }

    /// The total length of its texts, in bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.files.iter().map(|(_, text)| text.len()).sum()
    }

    /// Whether every text is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The input as Rust source, each text escaped, ready to paste into a regression test.
    #[must_use]
    pub fn to_rust(&self) -> String {
        let files: Vec<String> = self
            .files
            .iter()
            .map(|(label, text)| format!("({label:?}, {text:?})"))
            .collect();
        format!("&[{}]", files.join(", "))
    }
}

/// A property an input broke.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The property, by name: "no panic", "lossless", "deterministic"...
    pub property: &'static str,
    /// What broke, the same for every input that breaks the property the same way: where a
    /// panic was raised, or a diagnostic's code and what's wrong with its range. Inputs are
    /// grouped by it, and minimizing keeps it.
    pub signature: String,
    /// The details: the panic's message, the ranges, the two lists that differ.
    pub detail: String,
}

impl Failure {
    /// A failure of `property`.
    #[must_use]
    pub fn new(
        property: &'static str,
        signature: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            property,
            signature: signature.into(),
            detail: detail.into(),
        }
    }

    /// Whether `other` breaks the same property the same way.
    #[must_use]
    pub fn same_as(&self, other: &Self) -> bool {
        self.property == other.property && self.signature == other.signature
    }
}

/// The named parts of the properties one check exercised, counted over a run (see
/// [`Summary::count`]), so a test can assert a property wasn't checked on too few inputs.
pub type Exercised = Vec<&'static str>;
