//! How the time a piece of work takes grows with its input. Each [`Text`] is a text with one
//! construct written many times, nested or in a row, and [`assert_linear`] times the work on a
//! long one and on one an eighth as long: linear work takes eight times as long on the first. A
//! parser that reads all the text before a token again, or that tries two readings of each
//! bracket inside the other, is fast on every short text and never ends on a long one. Random
//! texts are short, so only this finds it.
//!
//! What's compared is the ratio of the two times, never a time. They're the thread's own processor
//! time, so a busy machine, which interrupts a long run more often than a short one, changes little.

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use super::Failure;
use super::processor_time::used_by_this_thread;
use super::runner::{TIME_LIMIT, end_the_process, on_case_thread};

mod pairs;
mod shapes;
#[cfg(test)]
mod tests;
mod text;

pub use pairs::pairs;
pub use shapes::shapes;
#[cfg(test)]
pub(super) use tests::names_in_a_row;
pub use text::{Shape, Text};

/// How many times larger the larger text is.
const GROWTH: usize = 8;
const GROWTH_U32: u32 = 8;

/// The most a text's [`Timing::ratio`] may be. It's 1 for linear work, and [`GROWTH`] for quadratic
/// work.
const MOST: f64 = 1.5;

/// The most it may be where the larger text nests deeper than the smaller one. A level costs up to
/// twice as much near the limit as near the top, where what's kept for the levels around it is
/// small, and the limit is what bounds that.
const MOST_WHILE_DEEPER: f64 = 3.0;

/// How deep a text nests that's as deep as a text can be: just under the language's limit of 1,000
/// levels, past which code is no longer read.
const LEVELS: usize = 960;

/// How deep one nests that's past the limit.
const PAST_THE_LIMIT: usize = 1_040;

/// About how long the smaller text of a shape in a row is, in bytes.
const SMALL_BYTES: usize = 2_000;

/// Both texts are timed in turns, each time over as many runs as take about this long. The least of
/// a text's times counts: what other programs do to the processor's caches, and to the other half
/// of its core, only adds to one.
const SAMPLE: Duration = Duration::from_millis(5);

/// How many turns there are at least. Then the timing ends once it's linear, and is sure that it
/// isn't after the most turns, or once they've taken this long.
const FEWEST_TURNS: usize = 2;
const MOST_TURNS: usize = 15;
const SURE_AFTER: Duration = Duration::from_secs(1);

/// Where the smaller text alone takes this long, slow work would take minutes on the larger one. So
/// it's looked for between the smaller one and an eighth of that first.
const LONG: Duration = Duration::from_millis(100);

/// The stack the work runs on: enough for the deepest nesting. On less, code that adds to its
/// stack as it goes deeper would take time on the larger text alone.
const STACK: usize = 64 << 20;

/// The most texts reported, the worst first.
const REPORTED: usize = 8;

/// One shape at one pair of sizes, and what its work took.
#[derive(Debug, Clone)]
struct Timing {
    shape: Text,
    count: usize,
    /// The time of a run on the smaller text.
    small: Duration,
    /// The time of one on the larger.
    large: Duration,
}

impl Timing {
    fn of(shape: &Text, count: usize, work: fn(&str)) -> Self {
        let (small, large) = (shape.text(count), shape.text(count * GROWTH));
        let first = mean(work, &small, 1).max(Duration::from_nanos(1));
        let of_small = u32::try_from(SAMPLE.as_nanos() / first.as_nanos()).unwrap_or(1);
        let of_large = of_small.div_ceil(GROWTH_U32).max(1);
        let start = used_by_this_thread();
        let mut timing = Self {
            shape: shape.clone(),
            count,
            small: Duration::MAX,
            large: Duration::MAX,
        };
        for turn in 1..=MOST_TURNS {
            timing.small = timing.small.min(mean(work, &small, of_small.max(1)));
            timing.large = timing.large.min(mean(work, &large, of_large));
            let is_sure = timing.is_linear() || used_by_this_thread() - start > SURE_AFTER;
            if turn >= FEWEST_TURNS && is_sure {
                break;
            }
        }
        timing
    }

    /// How many times longer the larger text took than linear work would have.
    fn ratio(&self) -> f64 {
        self.large.as_secs_f64() / (self.small * GROWTH_U32).as_secs_f64()
    }

    fn is_linear(&self) -> bool {
        let levels = self.shape.levels * self.count;
        let gets_deeper = 0 < levels && levels < LEVELS;
        self.ratio() <= if gets_deeper { MOST_WHILE_DEEPER } else { MOST }
    }
}

/// Asserts that `work`, named `name`, takes time linear in the length of each text of `shapes`.
///
/// # Panics
/// Panics, naming each shape that grew too fast, how to write its text, and its times; or if
/// `work` panics. If it never finishes on a text, the process ends.
pub fn assert_linear<'a, T>(name: &'static str, shapes: &'a [T], work: fn(&str))
where
    Text: From<&'a T>,
{
    let shapes: Vec<Text> = shapes.iter().map(Text::from).collect();
    assert_linear_within(TIME_LIMIT, name, &shapes, work);
}

pub(super) fn assert_linear_within(
    limit: Duration,
    name: &'static str,
    shapes: &[Text],
    work: fn(&str),
) {
    let texts: Vec<(&Text, usize)> = shapes
        .iter()
        .flat_map(|shape| shape.counts().into_iter().map(move |count| (shape, count)))
        .collect();
    let start = Instant::now();
    let mut grew = Vec::new();
    let mut broken = Vec::new();
    let mut most = 0.0_f64;
    for timed in time_all(limit, name, &texts, work) {
        match timed {
            Ok(timing) => {
                most = most.max(timing.ratio());
                if !timing.is_linear() {
                    grew.push(timing);
                }
            }
            Err(failure) => broken.push(failure),
        }
    }
    println!(
        "growth of `{name}`: {} texts of {} shapes in {:.2?}, at most {most:.2} times as long",
        texts.len(),
        shapes.len(),
        start.elapsed()
    );
    assert!(broken.is_empty(), "{name}: {broken:#?}");
    grew.sort_by(|a, b| b.ratio().total_cmp(&a.ratio()));
    assert!(grew.is_empty(), "{}", report(name, &grew));
}

/// Each text's timing, in order, a few texts at a time.
fn time_all(
    limit: Duration,
    name: &'static str,
    texts: &[(&Text, usize)],
    work: fn(&str),
) -> Vec<Result<Timing, Failure>> {
    let next = AtomicUsize::new(0);
    let timings = Mutex::new(Vec::with_capacity(texts.len()));
    let workers = thread::available_parallelism()
        .map_or(2, |cores| cores.get() / 2)
        .clamp(1, 6);
    // A worker has the test's name, which says what a text that takes long belongs to.
    let test = thread::current().name().unwrap_or("main").to_owned();
    thread::scope(|scope| {
        for _ in 0..workers {
            let work = || {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&text) = texts.get(at) else { break };
                    let timing = time(limit, name, text, work);
                    timings.lock().expect("timings lock").push((at, timing));
                }
            };
            let worker = thread::Builder::new().name(test.clone());
            worker.spawn_scoped(scope, work).expect("spawn a worker");
        }
    });
    let mut timings = timings.into_inner().expect("timings lock");
    // Threads finish in any order; the report has the shapes' own.
    timings.sort_by_key(|(at, _)| *at);
    timings.into_iter().map(|(_, timing)| timing).collect()
}

/// The timing of `shape` written `count` times, and [`GROWTH`] times as many, on a thread of its
/// own. If that takes longer than `limit`, the process ends with a report of the shape.
fn time(
    limit: Duration,
    name: &'static str,
    (shape, count): (&Text, usize),
    work: fn(&str),
) -> Result<Timing, Failure> {
    let timed = shape.clone();
    let label = format!("{name}: {} x{}", shape.name, count * GROWTH);
    let ran = on_case_thread(&label, STACK, limit, move || {
        // The first run reads code and tables in too.
        let once = mean(work, &timed.text(count), 1);
        let shorter = (once > LONG).then(|| Timing::of(&timed, count / GROWTH, work));
        match shorter {
            Some(timing) if !timing.is_linear() => timing,
            _ => Timing::of(&timed, count, work),
        }
    });
    match ran {
        Ok((_, result)) => result,
        Err(reason) => end_the_process(&format!(
            "{name} was {reason}, on one text or on an eighth of it:{}",
            shape.how_to_write(count)
        )),
    }
}

/// The processor time that one of `runs` runs of `work` on `text` uses.
fn mean(work: fn(&str), text: &str, runs: u32) -> Duration {
    let start = used_by_this_thread();
    for _ in 0..runs {
        work(text);
    }
    (used_by_this_thread() - start) / runs
}

fn report(name: &str, grew: &[Timing]) -> String {
    let mut out = format!(
        "{name} doesn't take time linear in its input on {} texts. The whole text took, beside \
         {GROWTH} times what an eighth of it does:",
        grew.len()
    );
    for timing in grew.iter().take(REPORTED) {
        let _ = write!(
            out,
            "{}\n    {:.1} times as long ({:.2?}, and {:.2?} for the eighth)",
            timing.shape.how_to_write(timing.count),
            timing.ratio(),
            timing.large,
            timing.small
        );
    }
    if grew.len() > REPORTED {
        let _ = write!(out, "\nand {} more", grew.len() - REPORTED);
    }
    out
}
