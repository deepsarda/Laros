//! Generated text: files of every shape, the snippets the parser's test entries take, and flat
//! soup, each as rough as its case draws.

use laros_test_support::fuzz::generate::{Roughness, Shape, Snippet, snippet, source};
use laros_test_support::fuzz::{Fuzz, Input, Rng};

use crate::check_input;
use crate::invariants::ENTRIES;

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 5_000;

/// The parser entry each kind of snippet goes through.
pub(crate) const SNIPPETS: [(&str, Snippet); 4] = [
    ("body", Snippet::Body),
    ("content", Snippet::Content),
    ("config", Snippet::Config),
    ("match arms", Snippet::MatchArms),
];

fn generated(rng: &mut Rng) -> Input {
    let roughness = Roughness::random(rng);
    if rng.below(10) < 7 {
        let shape = *rng.pick(&Shape::ALL);
        return Input::one("file", source(rng, shape, roughness));
    }
    let (entry, kind) = *rng.pick(&SNIPPETS);
    Input::one(entry, snippet(rng, kind, roughness))
}

#[test]
fn generated_text_of_every_mode_parses_losslessly_with_every_range_in_bounds() {
    let summary = Fuzz::new("generated syntax", CASES).run(generated, check_input);
    for entry in ENTRIES {
        summary.assert_share(entry, 30);
    }
}
