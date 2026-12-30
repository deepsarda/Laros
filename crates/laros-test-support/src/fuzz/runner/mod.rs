//! Running a property over many generated inputs: each case on a fresh thread with a 1 MiB
//! stack, named after its seed and index, so even a stack overflow (which aborts the process
//! with no panic) names the case that caused it. A panic is caught and reported as a failure; the
//! distinct failures are minimized and printed with the seed, the case index and the exact input,
//! ready to paste into a regression test. A case that never finishes is reported in the same way, at
//! once, and ends the process ([`ending`]).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::rng::Rng;
use super::{Exercised, Failure, Input};
use crate::threads_to_start;

mod ending;
#[cfg(test)]
mod hanging;
mod memory;
mod report;
#[cfg(test)]
mod reproducing;
mod settings;
mod slow;
#[cfg(test)]
mod tests;
mod thread_of_case;

pub use ending::in_time;
use ending::in_time_of;
pub(crate) use ending::{TIME_LIMIT, end_the_process};
pub use settings::is_long_run;
pub(crate) use thread_of_case::on_case_thread;
pub use thread_of_case::{CASE_STACK, assert_passes};

/// Makes the input of the case at an index.
type Generate = dyn Fn(usize, &mut Rng) -> Input + Send + Sync;
type Check = dyn Fn(&Input) -> Result<Exercised, Failure> + Send + Sync;

/// A property test over generated inputs: its name, its seed and its case count.
///
/// The environment changes what runs:
///
/// | Variable | Does |
/// | --- | --- |
/// | `LAROS_FUZZ_SEED=0x2a` | Other inputs. The seed is a hash of the test's name otherwise, so every run makes the same ones |
/// | `LAROS_FUZZ_CASES=50000` | That many cases, in every test |
/// | `LAROS_FUZZ_CASES=20x` | 20 times each test's own number of cases: a longer run |
/// | `LAROS_FUZZ_CASE=17` | Case 17 alone, to reproduce a failure |
///
/// `LAROS_TEST_PROCESSORS=3` changes nothing of that: the same cases run, on at most 3 threads
/// instead of up to 8, so other programs wait less. It holds for each test that shares its work out
/// among threads, which `--test-threads` doesn't limit (see [`threads_to_start`]).
///
/// `LAROS_TEST_PROCESSORS=1` runs one case at a time. That helps when a stack overflow names no case:
/// then two overflowed at once, and the runtime mixed the lines that name them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fuzz {
    name: &'static str,
    seed: u64,
    /// Whether the environment asked for another seed than the test's own.
    is_other_seed: bool,
    cases: usize,
    only: Option<usize>,
    hang_limit: Duration,
    slow_floor: Duration,
    /// Whether a failing input is minimized for the report.
    shrinks: bool,
}

/// What a clean run did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub cases: usize,
    /// How many cases exercised each named part of the properties.
    pub exercised: BTreeMap<&'static str, usize>,
    pub elapsed: Duration,
    is_other_seed: bool,
}

impl Summary {
    /// How many cases exercised `what`.
    #[must_use]
    pub fn count(&self, what: &str) -> usize {
        self.exercised.get(what).copied().unwrap_or(0)
    }

    /// Asserts that at least one case in `one_in` exercised `what`, so a property wasn't
    /// checked on too few inputs to mean anything. A run of under 100 cases, like one case
    /// reproduced with `LAROS_FUZZ_CASE`, asserts nothing.
    ///
    /// The test's own seed gives the same count in every run. With another one, the count is up to
    /// chance, so it's too low only when it's zero, or further below the share than chance explains.
    ///
    /// # Panics
    /// Panics if too few cases exercised `what`.
    pub fn assert_share(&self, what: &str, one_in: usize) {
        let count = self.count(what);
        if self.cases < 100 || count * one_in >= self.cases {
            return;
        }
        assert!(
            self.is_other_seed && is_down_to_chance(count, self.cases, one_in),
            "only {count} of {} cases exercised `{what}`, fewer than one in {one_in}",
            self.cases
        );
    }
}

/// Whether `count` of `cases` is at most four standard deviations below one in `one_in`, and not
/// zero. That many below, a right share comes out once in some 30,000 runs.
const fn is_down_to_chance(count: usize, cases: usize, one_in: usize) -> bool {
    // Both sides of `short <= 4 * deviation` are squared and multiplied by `one_in` twice.
    let short = cases.saturating_sub(count * one_in);
    count > 0 && short * short <= 16 * cases * (one_in - 1)
}

/// One case's result.
struct Outcome {
    index: usize,
    len: usize,
    /// The processor time it used.
    used: Duration,
    result: Result<Exercised, Failure>,
}

impl Fuzz {
    /// Runs `check` on the input `generate` makes for each case, and panics with a report of
    /// every distinct failure, minimized, when any case fails. Otherwise returns what the run
    /// exercised, so the test can assert its properties weren't checked on too few inputs.
    pub fn run(
        &self,
        generate: impl Fn(&mut Rng) -> Input + Send + Sync + 'static,
        check: impl Fn(&Input) -> Result<Exercised, Failure> + Send + Sync + 'static,
    ) -> Summary {
        self.run_cases(Arc::new(move |_, rng| generate(rng)), Arc::new(check))
    }

    /// [`Self::run`] on a list: case 17 is `inputs[17]`, and each runs once. A seed or a number of
    /// cases from the environment changes nothing here, since nothing is left to chance.
    ///
    /// # Panics
    /// Panics as [`Self::run`] does, and if `inputs` is empty.
    pub fn run_each(
        mut self,
        inputs: Vec<Input>,
        check: impl Fn(&Input) -> Result<Exercised, Failure> + Send + Sync + 'static,
    ) -> Summary {
        assert!(!inputs.is_empty(), "`{}` has nothing to check", self.name);
        self.cases = inputs.len();
        // A list may be shorter than the sample that a slow case is compared with.
        let input = move |index: usize, _: &mut Rng| inputs[index % inputs.len()].clone();
        self.run_cases(Arc::new(input), Arc::new(check))
    }

    fn run_cases(&self, generate: Arc<Generate>, check: Arc<Check>) -> Summary {
        let start = Instant::now();
        let indices: Vec<usize> = match self.only {
            Some(index) => vec![index],
            None => (0..self.cases).collect(),
        };
        self.set_up(&indices, &generate);
        let outcomes = self.run_all(&indices, &generate, &check);

        let mut failures: Vec<(usize, Failure)> = Vec::new();
        let mut exercised = BTreeMap::new();
        for outcome in &outcomes {
            match &outcome.result {
                Ok(parts) => {
                    for part in parts {
                        *exercised.entry(*part).or_insert(0) += 1;
                    }
                }
                Err(failure) => failures.push((outcome.index, failure.clone())),
            }
        }
        failures.extend(self.slow_cases(&outcomes, &generate, &check));
        if !failures.is_empty() {
            panic!("{}", self.report(&failures, &generate, &check));
        }
        let summary = Summary {
            cases: outcomes.len(),
            exercised,
            elapsed: start.elapsed(),
            is_other_seed: self.is_other_seed,
        };
        let slowest = outcomes.iter().max_by_key(|o| o.used);
        println!(
            "property test `{}`: {} cases in {:.2?} (seed {:#x}), slowest case {:?} at {:.2?}; \
             {:?}",
            self.name,
            summary.cases,
            summary.elapsed,
            self.seed,
            slowest.map(|o| o.index),
            slowest.map(|o| o.used),
            summary.exercised
        );
        summary
    }

    /// Makes one input, so whatever `generate` reads in once is there before any case is timed. The
    /// [`corpus`](crate::fuzz::corpus) is some thousand files, which a cold disk takes long over.
    fn set_up(&self, indices: &[usize], generate: &Arc<Generate>) {
        const LIMIT: Duration = Duration::from_secs(600);
        if let Some(&first) = indices.first() {
            in_time_of(LIMIT, "the first input to generate", self.name, || {
                self.input(first, generate)
            });
        }
    }

    /// The outcome of each case of `indices`, in their order, run on up to 8 cores.
    fn run_all(
        &self,
        indices: &[usize],
        generate: &Arc<Generate>,
        check: &Arc<Check>,
    ) -> Vec<Outcome> {
        let next = Arc::new(AtomicUsize::new(0));
        let outcomes = Arc::new(Mutex::new(Vec::with_capacity(indices.len())));
        let indices: Arc<[usize]> = indices.into();
        let processors = thread::available_parallelism().map_or(4, usize::from);
        // A worker without a case would end at once, and could leave its larger stack to the thread of a case:
        // see [`CASE_STACK`].
        let workers = threads_to_start(processors.min(8)).min(indices.len());
        // A worker has the test's name, so what it reports says which test to run again.
        let test = thread::current().name().unwrap_or("main").to_owned();
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                let (next, outcomes, indices) = (next.clone(), outcomes.clone(), indices.clone());
                let (generate, check, this) = (generate.clone(), check.clone(), self.clone());
                let work = move || {
                    loop {
                        let at = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&index) = indices.get(at) else { break };
                        let outcome = this.run_case(index, &generate, &check);
                        outcomes.lock().expect("outcomes lock").push(outcome);
                    }
                };
                let worker = thread::Builder::new().name(test.clone());
                worker.spawn(work).expect("spawn a fuzz worker")
            })
            .collect();
        for handle in handles {
            handle.join().expect("a fuzz worker panicked");
        }
        let mut outcomes = std::mem::take(&mut *outcomes.lock().expect("outcomes lock"));
        outcomes.sort_by_key(|o: &Outcome| o.index);
        outcomes
    }

    /// Runs case `index` on its own 1 MiB thread. If it's given up on, it's reported and the process
    /// ends.
    fn run_case(&self, index: usize, generate: &Arc<Generate>, check: &Arc<Check>) -> Outcome {
        let name = format!("{} seed={:#x} case={index}", self.name, self.seed);
        let input = in_time_of(self.hang_limit, "the input to generate", &name, || {
            self.input(index, generate)
        });
        let len = input.len();
        let checked = check.clone();
        let ran = on_case_thread(&name, CASE_STACK, self.hang_limit, move || checked(&input));
        let (used, result) = ran.unwrap_or_else(|reason| {
            let hung = Failure::new("terminates", "never finished", reason);
            end_the_process(&self.report(&[(index, hung)], generate, check))
        });
        Outcome {
            index,
            len,
            used,
            result: result.and_then(|checked| checked),
        }
    }

    /// The input of case `index`: a pure function of the seed and the index.
    fn input(&self, index: usize, generate: &Arc<Generate>) -> Input {
        generate(index, &mut self.rng(index))
    }

    /// What the input of case `index` is drawn with.
    pub(crate) fn rng(&self, index: usize) -> Rng {
        Rng::for_case(self.seed, index)
    }
}
