//! Generated projects: one file of each kind, and several files that import each other.

use laros_test_support::fuzz::Fuzz;

use crate::check_project;
use crate::code_in_places::code_in_places;
use crate::projects::{file_from_broken_bytes, several_files, single_file};

/// Cases per run, each sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides
/// them.
const SINGLE_FILE_CASES: usize = 1_200;
const SEVERAL_FILE_CASES: usize = 400;
const BROKEN_BYTES_CASES: usize = 300;
const CODE_IN_PLACES_CASES: usize = 300;

#[test]
fn a_generated_file_of_every_kind_passes_every_stage_deterministically() {
    let summary = Fuzz::new("generated files", SINGLE_FILE_CASES).run(single_file, check_project);
    summary.assert_share("diagnostics placed and printed", 2);
    summary.assert_share("no diagnostics", 100);
    summary.assert_share("an error found over the whole app", 30);
    summary.assert_share("a comment appended to a clean file", 20);
}

#[test]
fn generated_projects_of_files_importing_each_other_pass_every_stage_deterministically() {
    let summary =
        Fuzz::new("generated projects", SEVERAL_FILE_CASES).run(several_files, check_project);
    summary.assert_share("several files", 1);
    summary.assert_share("a comment appended to a clean file", 10);
}

#[test]
fn a_generated_file_read_from_bytes_that_arent_utf8_passes_every_stage_deterministically() {
    let summary = Fuzz::new("generated files from broken bytes", BROKEN_BYTES_CASES)
        .run(file_from_broken_bytes, check_project);
    summary.assert_share("a file read from bytes that aren't UTF-8", 1);
    summary.assert_share("S001 for a Laros file read from bad bytes", 2);
}

#[test]
fn code_that_does_what_its_place_forbids_passes_every_stage_deterministically() {
    let summary =
        Fuzz::new("code in places", CODE_IN_PLACES_CASES).run(code_in_places, check_project);
    summary.assert_share("an error of the graph", 3);
    summary.assert_share("a comment appended to a clean file", 1);
}
