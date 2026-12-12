//! Smoke test verifying `datatest-stable` + `insta` harness integration works
//! under `INSTA_UPDATE=no` without lossy normalization or snapshot collisions.

use std::path::Path;

use laros_test_support::{
    assert_contiguous_coverage, assert_lossless_round_trip, assert_span_in_bounds,
    format_compiler_snapshot, snapshot_name_from_fixture,
};

const FIXTURE_ROOT: &str = "tests/fixtures";

fn run_fixture(path: &Path) -> datatest_stable::Result<()> {
    let raw = std::fs::read_to_string(path)?;

    // Split into line-preserving chunks and reconstruct to verify the harness
    // exercises lossless round-trip, span-bounds, and contiguous coverage checks
    // on raw fixture bytes (never stripping CRLF).
    let chunks: Vec<&str> = raw.split_inclusive('\n').collect();
    let reconstructed: String = chunks.concat();
    assert_lossless_round_trip(&raw, &reconstructed);
    assert_contiguous_coverage(&raw, chunks.iter().map(|c| c.len()));
    assert_span_in_bounds(&raw, 0, raw.len());

    let snapshot = format_compiler_snapshot(&raw, "PLACEHOLDER_HARNESS_OK", &[] as &[&str]);
    let snap_name = snapshot_name_from_fixture(Path::new(FIXTURE_ROOT), path);

    insta::with_settings!({
        snapshot_path => "snapshots",
        prepend_module_to_snapshot => false,
    }, {
        insta::assert_snapshot!(snap_name, snapshot);
    });

    Ok(())
}

datatest_stable::harness! {
    { test = run_fixture, root = FIXTURE_ROOT, pattern = r"^.*\.txt$" },
}
