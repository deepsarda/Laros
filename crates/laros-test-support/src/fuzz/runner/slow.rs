//! The cases much slower per byte than the rest of their run.
//!
//! This finds an input that's slow by a large factor, whatever its shape. It says little about
//! growth, since most inputs are short: [`crate::fuzz::growth`] measures that on inputs made
//! for it.

use std::sync::Arc;

use super::{Check, Fuzz, Generate, Outcome};
use crate::fuzz::Failure;

/// How many times slower per byte than the median case a slow one is.
const FACTOR: f64 = 40.0;

/// A run of fewer cases than this has no median worth comparing with, so it's compared with
/// that of this many cases of its seed, run for their times alone.
const SAMPLE: usize = 200;

/// The most slow cases measured again.
const REMEASURED: usize = 5;

/// What a case costs per byte of its input, a short input counted as longer than it is: every
/// case does some work that doesn't depend on it.
fn cost(outcome: &Outcome) -> f64 {
    outcome.elapsed.as_secs_f64() / (outcome.len as f64 + 256.0)
}

fn median_cost(outcomes: &[Outcome]) -> Option<f64> {
    let mut costs: Vec<f64> = outcomes
        .iter()
        .filter(|o| o.result.is_ok())
        .map(cost)
        .collect();
    costs.sort_by(f64::total_cmp);
    costs.get(costs.len() / 2).copied()
}

impl Fuzz {
    /// The cases much slower per byte than the median, still that slow when measured alone.
    pub(super) fn slow_cases(
        &self,
        outcomes: &[Outcome],
        generate: &Arc<Generate>,
        check: &Arc<Check>,
    ) -> Vec<(usize, Failure)> {
        let mut candidates: Vec<&Outcome> = outcomes
            .iter()
            .filter(|o| o.result.is_ok() && o.elapsed > self.slow_floor)
            .collect();
        if candidates.is_empty() {
            return Vec::new();
        }
        // A case reproduced on its own is judged at half the factor: the sample's median isn't
        // the whole run's, and a case just past the factor there must fail here too.
        let (median, factor) = if outcomes.len() >= SAMPLE {
            (median_cost(outcomes), FACTOR)
        } else {
            let sample: Vec<usize> = (0..SAMPLE).collect();
            (
                median_cost(&self.run_all(&sample, generate, check)),
                FACTOR / 2.0,
            )
        };
        let Some(median) = median else {
            return Vec::new();
        };
        candidates.retain(|o| cost(o) > factor * median);
        candidates
            .into_iter()
            .take(REMEASURED)
            .filter_map(|outcome| {
                let best = (0..3)
                    .map(|_| self.run_case(outcome.index, generate, check))
                    .min_by_key(|o| o.elapsed)
                    .expect("three runs");
                let slow = best.elapsed > self.slow_floor && cost(&best) > factor * median;
                slow.then(|| {
                    let failure = Failure::new(
                        "takes time linear in its input",
                        "much slower per byte than the median case",
                        format!(
                            "{:?} on {} bytes, {:.0} times the median case's time per byte",
                            best.elapsed,
                            best.len,
                            cost(&best) / median
                        ),
                    );
                    (outcome.index, failure)
                })
            })
            .collect()
    }
}
