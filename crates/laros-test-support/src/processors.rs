//! How many threads a test may start of its own.

use std::env::{self, VarError};
use std::num::NonZeroUsize;

const VAR: &str = "LAROS_TEST_PROCESSORS";

/// How many of the `wanted` threads a test starts to share its work out: all of them, or
/// `LAROS_TEST_PROCESSORS` if that's fewer.
///
/// `--test-threads` only says how many tests run at once. The threads that a test starts itself come
/// on top, and one for each processor keeps every other program waiting, a build too. The number
/// says who does the work and nothing else: what a test checks, and the order it reports in, must
/// not depend on it.
///
/// # Panics
/// Panics if the variable holds anything but a whole number above zero.
#[must_use]
pub fn threads_to_start(wanted: usize) -> usize {
    most_threads(env::var(VAR)).map_or(wanted, |most| wanted.min(most))
}

/// The number that the variable holds, if it's set.
fn most_threads(var: Result<String, VarError>) -> Option<usize> {
    let value = match var {
        Ok(value) => value,
        Err(VarError::NotPresent) => return None,
        Err(VarError::NotUnicode(value)) => value.to_string_lossy().into_owned(),
    };
    let most: Option<NonZeroUsize> = value.trim().parse().ok();
    let most = most.unwrap_or_else(|| panic!("{VAR}={value} is not a whole number above zero"));
    Some(most.get())
}
