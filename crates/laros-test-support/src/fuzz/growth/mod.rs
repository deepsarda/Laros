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
use crate::threads_to_start;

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

/// Past this [`Timing::ratio`], a text looks slow, and is timed [again](Timing::again). The ratio is 1 for
/// linear work, and [`GROWTH`] for quadratic work.
const LOOKS_SLOW: f64 = 1.5;

/// The most it may be when the text is timed again. Linear work doesn't reach this. The larger text and its
/// tree may not fit in the processor's caches where the smaller one's do, and code that calls itself for each
/// word of a row, like `raise raise …`, fills over 100 MB of stack. On one of GitHub's machines, that alone
/// brought the ratio to 1.8.
///
/// Slow work doesn't get past it either, since the text is [longer](LONGER_AGAIN) by then. Say that a small
/// part of the work is quadratic, and brings the ratio to 1.5 at first. On a text eight times as long, that
/// part is eight times as large beside the rest, and brings it to 3.7. On one four times as long, it's 2.6.
const MOST: f64 = 2.5;

/// The most it may be, both times, where the larger text nests deeper than the smaller one. A level costs up to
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

/// The same for a text that's timed [again](Timing::again).
const SURE_AGAIN_AFTER: Duration = Duration::from_secs(5);

/// How many times longer the texts are that a shape is timed [again](Timing::again) on, unless it would nest
/// deeper on them. They're only four times as long where the larger one took over [`LONG`] at first, since that
/// text alone would add minutes to the test.
///
/// A look ahead with a bound, like "a `{` is followed for 1,000 bytes", costs more for each byte
/// while less text than that is left, so work with one looks a little slow on short texts. It looks
/// less so on longer ones, and slow work looks slower still.
const LONGER_AGAIN: usize = 8;
const LONGER_AGAIN_IF_LONG: usize = 4;

/// Where the smaller text alone takes this long, slow work would take minutes on the larger one. So
/// it's looked for on twice the smaller one first, where it takes four times as long.
const LONG: Duration = Duration::from_millis(100);

/// Past so many times the smaller text's time, the work on twice that text is slow.
const MOST_FOR_TWICE: u32 = 3;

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
    /// Whether it's the text's second timing, which settles whether the work is linear on it.
    is_second: bool,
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
            is_second: false,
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

    /// The timing of a text that looked slow, taken again after all the others. A short run is
    /// often undisturbed and a long one seldom is, so linear work may look slow in [`of`](Self::of).
    /// Here a turn's runs on the smaller text read as much as its run on the larger one, just before
    /// it, so both are disturbed about alike. The turn with the middle ratio counts.
    fn again(shape: &Text, count: usize, work: fn(&str)) -> Self {
        let (small, large) = (shape.text(count), shape.text(count * GROWTH));
        let start = used_by_this_thread();
        let mut turns = Vec::with_capacity(MOST_TURNS);
        while turns.len() < FEWEST_TURNS
            || turns.len() < MOST_TURNS && used_by_this_thread() - start <= SURE_AGAIN_AFTER
        {
            turns.push(Self {
                shape: shape.clone(),
                count,
                small: mean(work, &small, GROWTH_U32),
                large: mean(work, &large, 1),
                is_second: true,
            });
        }
        turns.sort_by(|a, b| a.ratio().total_cmp(&b.ratio()));
        turns.swap_remove(turns.len() / 2)
    }

    /// How many times longer the larger text took than linear work would have.
    fn ratio(&self) -> f64 {
        self.large.as_secs_f64() / (self.small * GROWTH_U32).as_secs_f64()
    }

    /// The most [`ratio`](Self::ratio) may be.
    fn most(&self) -> f64 {
        if self.shape.gets_deeper(self.count) {
            MOST_WHILE_DEEPER
        } else if self.is_second {
            MOST
        } else {
            LOOKS_SLOW
        }
    }

    fn is_linear(&self) -> bool {
        self.ratio() <= self.most()
    }

    /// Whether a first timing isn't linear, and so little over that other programs may be why. Past
    /// twice the most, only slow work is.
    fn may_be_disturbed(&self) -> bool {
        !self.is_second && !self.is_linear() && self.ratio() <= 2.0 * self.most()
    }
}

/// Asserts that `work`, named `name`, takes time linear in the length of each text of `shapes`.
///
/// # Panics
/// Panics, naming each shape that grew too fast, how to write its text, and its times; and each that
/// `work` panicked on, with what it said. If it never finishes on a text, the process ends.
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
    let mut texts: Vec<(&Text, usize)> = shapes
        .iter()
        .flat_map(|shape| shape.counts().into_iter().map(move |count| (shape, count)))
        .collect();
    let start = Instant::now();
    let mut grew = Vec::new();
    let mut broken = Vec::new();
    let mut most = 0.0_f64;
    let mut timings = time_all(limit, name, &texts, work);
    time_again(limit, name, &mut texts, &mut timings, work);
    for (&(shape, count), timed) in texts.iter().zip(timings) {
        match timed {
            Ok(timing) => {
                most = most.max(timing.ratio());
                if !timing.is_linear() {
                    grew.push(timing);
                }
            }
            Err(failure) => broken.push((shape.how_to_write(count), failure)),
        }
    }
    println!(
        "growth of `{name}`: {} texts of {} shapes in {:.2?}, at most {most:.2} times as long",
        texts.len(),
        shapes.len(),
        start.elapsed()
    );
    grew.sort_by(|a, b| b.ratio().total_cmp(&a.ratio()));
    let (in_doubt, slow): (Vec<_>, Vec<_>) = grew.into_iter().partition(Timing::may_be_disturbed);
    let mut found = Vec::new();
    if !broken.is_empty() {
        found.push(report_of_broken(name, &broken));
    }
    if !slow.is_empty() {
        found.push(report(name, &slow, &in_doubt));
    }
    assert!(
        broken.is_empty() && slow.is_empty() && in_doubt.is_empty(),
        "{}",
        found.join("\n\n")
    );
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
    let half = thread::available_parallelism().map_or(2, |cores| cores.get() / 2);
    let workers = threads_to_start(half.clamp(1, 6));
    // A worker has the test's name, which says what a text that takes long belongs to.
    let test = thread::current().name().unwrap_or("main").to_owned();
    thread::scope(|scope| {
        for _ in 0..workers {
            let work = || {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&text) = texts.get(at) else { break };
                    let timing = time(limit, name, text, work, Timing::of);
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

/// Times once more, one after the other, the texts that other programs may have made look slow, or a
/// look ahead with a bound: on texts [longer](LONGER_AGAIN) than before, unless they'd nest deeper.
///
/// It ends at the first one that's slow again, and doesn't start when another text has failed
/// already: the test fails then, whatever the rest take. So work that got slow on hundreds of texts
/// costs one more timing, not hundreds. A text that isn't timed again stays in doubt, and the report
/// says so.
fn time_again(
    limit: Duration,
    name: &'static str,
    texts: &mut [(&Text, usize)],
    timings: &mut [Result<Timing, Failure>],
    work: fn(&str),
) {
    let has_failed = |timed: &Result<Timing, Failure>| match timed {
        Ok(timing) => !timing.is_linear() && !timing.may_be_disturbed(),
        Err(_) => true,
    };
    if timings.iter().any(has_failed) {
        return;
    }
    // The work has finished on each text before, so it does again, but its turns take longer.
    let limit = limit * 5;
    for (text, timed) in texts.iter_mut().zip(timings) {
        if let Ok(timing) = timed
            && timing.may_be_disturbed()
        {
            if !text.0.gets_deeper(text.1) {
                let is_long = timing.large > LONG;
                text.1 *= if is_long {
                    LONGER_AGAIN_IF_LONG
                } else {
                    LONGER_AGAIN
                };
            }
            *timed = time(limit, name, *text, work, Timing::again);
            if !timed.as_ref().is_ok_and(Timing::is_linear) {
                return;
            }
        }
    }
}

/// The timing of `shape` written `count` times, and [`GROWTH`] times as many, on a thread of its
/// own, taken by `timing_of`. If that takes longer than `limit`, the process ends with a report of
/// the shape.
fn time(
    limit: Duration,
    name: &'static str,
    (shape, count): (&Text, usize),
    work: fn(&str),
    timing_of: fn(&Text, usize, fn(&str)) -> Timing,
) -> Result<Timing, Failure> {
    let timed = shape.clone();
    let label = format!("{name}: {} x{}", shape.name, count * GROWTH);
    let ran = on_case_thread(&label, STACK, limit, move || {
        // The first run reads code and tables in too.
        let once = mean(work, &timed.text(count), 1);
        let is_slow = once > LONG && mean(work, &timed.text(count * 2), 1) > once * MOST_FOR_TWICE;
        let shorter = is_slow.then(|| timing_of(&timed, count / GROWTH, work));
        match shorter {
            Some(timing) if !timing.is_linear() => timing,
            _ => timing_of(&timed, count, work),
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

/// What the test says about the texts that the work panicked on, each given by how to write it. The rest
/// are timed all the same.
fn report_of_broken(name: &str, broken: &[(String, Failure)]) -> String {
    let mut out = format!(
        "{name} broke on {} texts, or on an eighth of each:",
        broken.len()
    );
    for (text, failure) in broken.iter().take(REPORTED) {
        let _ = write!(
            out,
            "{text}\n    property `{}` broken: {}: {}",
            failure.property, failure.signature, failure.detail
        );
    }
    if broken.len() > REPORTED {
        let _ = write!(out, "\nand {} more", broken.len() - REPORTED);
    }
    out
}

/// What the test fails with: the texts whose work is `slow`, and those left `in_doubt`, which a
/// reader shouldn't look into first.
fn report(name: &str, slow: &[Timing], in_doubt: &[Timing]) -> String {
    let mut out = format!(
        "{name} doesn't take time linear in its input on {} texts. The whole text took, beside \
         {GROWTH} times what an eighth of it does:",
        slow.len()
    );
    for timing in slow.iter().take(REPORTED) {
        let _ = write!(
            out,
            "{}\n    {:.1} times as long{} ({:.2?}, and {:.2?} for the eighth)",
            timing.shape.how_to_write(timing.count),
            timing.ratio(),
            if timing.is_second {
                " when timed again"
            } else {
                ""
            },
            timing.large,
            timing.small
        );
    }
    if slow.len() > REPORTED {
        let _ = write!(out, "\nand {} more", slow.len() - REPORTED);
    }
    if in_doubt.is_empty() {
        return out;
    }
    let _ = write!(
        out,
        "\n{} more texts looked slow, but by so little that other programs may be why. They weren't \
         timed again, since the test fails without them:",
        in_doubt.len()
    );
    for timing in in_doubt.iter().take(REPORTED) {
        let (shape, times) = (&timing.shape.name, timing.count * GROWTH);
        let _ = write!(
            out,
            "\n- {shape}, {times} times: {:.1} times as long",
            timing.ratio()
        );
    }
    if in_doubt.len() > REPORTED {
        let _ = write!(out, "\nand {} more", in_doubt.len() - REPORTED);
    }
    out
}
