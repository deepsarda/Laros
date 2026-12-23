//! Mutated real text: the spec's examples and the snapshots' sources, alone or, for examples
//! that name their files, with the examples after them, each at the path it names.

use laros_test_support::fuzz::Fuzz;

use crate::check_project;
use crate::projects::{mutated_example, mutated_example_group};

/// Cases per run, each sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides
/// them.
const SINGLE_EXAMPLE_CASES: usize = 1_200;
const EXAMPLE_GROUP_CASES: usize = 400;

#[test]
fn a_mutated_spec_example_or_snapshot_source_passes_every_stage_deterministically() {
    let summary =
        Fuzz::new("mutated examples", SINGLE_EXAMPLE_CASES).run(mutated_example, check_project);
    summary.assert_share("diagnostics placed and printed", 2);
    summary.assert_share("a comment appended to a clean file", 20);
}

#[test]
fn mutated_spec_examples_at_the_paths_they_name_pass_every_stage_together_deterministically() {
    let summary = Fuzz::new("mutated example groups", EXAMPLE_GROUP_CASES)
        .run(mutated_example_group, check_project);
    summary.assert_share("several files", 2);
    summary.assert_share("a comment appended to a clean file", 20);
}
