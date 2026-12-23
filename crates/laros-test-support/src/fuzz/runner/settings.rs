//! What a run does: its seed, its cases and its limits, and the environment variables that
//! change them.

use std::time::Duration;

use super::Fuzz;
use super::ending::TIME_LIMIT;
use crate::fuzz::rng::seed_of;

/// How long one case may run in a longer run than the normal one, instead of [`TIME_LIMIT`]. That goes on beside other work, and may have to
/// wait for a processor for long.
const TIME_LIMIT_IN_A_LONG_RUN: Duration = Duration::from_secs(300);

/// A case faster than this is never reported as slow, however fast the others are.
const SLOW_FLOOR: Duration = Duration::from_millis(400);

/// Whether `LAROS_FUZZ_CASES` asks for another run than the normal one: a test that goes through a
/// fixed list, a part of it in a normal run, then goes through all of it.
#[must_use]
pub fn is_long_run() -> bool {
    std::env::var("LAROS_FUZZ_CASES").is_ok()
}

impl Fuzz {
    /// The property test `name`, running `default_cases` cases unless the environment says
    /// otherwise.
    #[must_use]
    pub fn new(name: &'static str, default_cases: usize) -> Self {
        Self::from_vars(name, default_cases, |key| std::env::var(key).ok())
    }

    /// [`Self::new`], reading each variable through `var`.
    ///
    /// # Panics
    /// Panics if a variable holds something that isn't a number.
    pub(crate) fn from_vars(
        name: &'static str,
        default_cases: usize,
        var: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let number = |key: &str, value: &str| {
            let parsed = match value.strip_prefix("0x") {
                Some(hex) => u64::from_str_radix(hex, 16),
                None => value.parse(),
            };
            parsed.unwrap_or_else(|_| panic!("{key}={value} is not a number"))
        };
        let count = |key: &str, value: &str| {
            usize::try_from(number(key, value)).expect("a count of cases fits in memory")
        };
        let read = |key: &str| var(key).map(|value| value.trim().to_owned());

        let mut fuzz = Self::fixed(name, seed_of(name), default_cases);
        if let Some(seed) = read("LAROS_FUZZ_SEED") {
            fuzz.seed = number("LAROS_FUZZ_SEED", &seed);
            fuzz.is_other_seed = fuzz.seed != seed_of(name);
        }
        if let Some(cases) = read("LAROS_FUZZ_CASES") {
            fuzz.hang_limit = TIME_LIMIT_IN_A_LONG_RUN;
            fuzz.cases = match cases.strip_suffix('x') {
                Some(times) => default_cases * count("LAROS_FUZZ_CASES", times),
                None => count("LAROS_FUZZ_CASES", &cases),
            };
        }
        fuzz.only = read("LAROS_FUZZ_CASE").map(|case| count("LAROS_FUZZ_CASE", &case));
        fuzz
    }

    /// The property test `name`, with this seed and case count whatever the environment says:
    /// for the runner's own tests.
    #[must_use]
    pub const fn fixed(name: &'static str, seed: u64, cases: usize) -> Self {
        Self {
            name,
            seed,
            is_other_seed: false,
            cases,
            only: None,
            hang_limit: TIME_LIMIT,
            slow_floor: SLOW_FLOOR,
            shrinks: true,
        }
    }

    /// The same test, reporting its failing inputs whole: for a property that a part of an
    /// input breaks just by being a part, like "well-formed text has no error".
    #[must_use]
    pub const fn reporting_whole_inputs(mut self) -> Self {
        self.shrinks = false;
        self
    }

    /// The same test, reporting a case that runs past `hang_limit` as not terminating, and one
    /// slower than `slow_floor` (and much slower per byte than the median) as slow: for the
    /// runner's own tests, which can't wait as long as the defaults.
    #[cfg(test)]
    pub(crate) const fn with_limits(mut self, hang_limit: Duration, slow_floor: Duration) -> Self {
        self.hang_limit = hang_limit;
        self.slow_floor = slow_floor;
        self
    }
}
