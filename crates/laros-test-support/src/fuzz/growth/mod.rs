//! How the time a piece of work takes grows with its input. Each [`Shape`] is a text with one
//! construct written many times, nested or in a row, and [`assert_linear`] times the work on a
//! long one and on one an eighth as long: linear work takes eight times as long on the first. A
//! parser that reads all the text before a token again, or that tries two readings of each
//! bracket inside the other, is fast on every short text and never ends on a long one. Random
//! texts are short, so only this finds it.
//!
//! What's compared is the ratio of the two times, never a time. A busy machine interrupts a long run
//! more often than a short one, so a text is only called slow after the two were timed in turns,
//! each about as long as the other.

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use super::Failure;
use super::runner::{TIME_LIMIT, end_the_process, on_case_thread};

mod shapes;

pub use shapes::shapes;

/// How many times larger the larger text is.
const GROWTH: usize = 8;
const GROWTH_U32: u32 = 8;

/// The most a text's [`Timing::ratio`] may be, for a construct in a row and for one that nests.
/// It's 1 for linear work, and [`GROWTH`] for quadratic work. A level of nesting costs up to
/// twice as much near the limit as near the top, where what's kept for the levels around it is
/// small, and the limit is what bounds that.
const MOST_IN_A_ROW: f64 = 2.0;
const MOST_NESTED: f64 = 3.0;

/// The nesting of the larger text of a shape that nests: under the language's limit of 1,000
/// levels, past which code is no longer read.
const LEVELS: usize = 960;

/// About how long the smaller text of a shape in a row is, in bytes.
const SMALL_BYTES: usize = 2_000;

/// A time is the mean of enough runs to take this long at least.
const SAMPLE: Duration = Duration::from_millis(20);

/// Runs that together take this long are interrupted as often as any longer ones.
const LONG_SAMPLE: Duration = Duration::from_millis(150);

/// The stack the work runs on: enough for the deepest nesting. On less, code that adds to its
/// stack as it goes deeper would take time on the larger text alone.
const STACK: usize = 64 << 20;

/// The most texts reported, the worst first, each timed again to be sure: to be sure of all of
/// them would take minutes when the work is slow on everything.
const REPORTED: usize = 8;

/// How many turns a text that grew too fast is timed again for, alone: until it's linear after all,
/// or there are this many, or they take this long, and always a few, since a turn that's
/// interrupted says little.
const MOST_TURNS: usize = 40;
const SURE_AFTER: Duration = Duration::from_secs(4);
const FEWEST_TURNS: usize = 5;

/// How long timing a text again may take. Its work has finished once, so only the turns are long.
const TIME_LIMIT_AGAIN: Duration = Duration::from_secs(300);

/// A text that repeats one construct: `before`, then `open` n times, `middle`, `close` n times,
/// then `after`. A `#` in `open` is the repetition's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    pub name: &'static str,
    /// How many of the language's nesting levels one repetition opens; 0 for a construct in a
    /// row.
    pub levels: usize,
    pub before: &'static str,
    pub open: &'static str,
    pub middle: &'static str,
    pub close: &'static str,
    pub after: &'static str,
}

impl Shape {
    /// The text with the construct written `count` times.
    #[must_use]
    pub fn text(&self, count: usize) -> String {
        let mut out = String::from(self.before);
        for i in 0..count {
            if self.open.contains('#') {
                out.push_str(&self.open.replace('#', &i.to_string()));
            } else {
                out.push_str(self.open);
            }
        }
        out.push_str(self.middle);
        out.push_str(&self.close.repeat(count));
        out.push_str(self.after);
        out
    }

    /// The counts of the smaller texts to time: for a shape that nests, one whose larger text
    /// stays under the limit and one whose larger text is long past it; for one in a row, a
    /// long one.
    fn counts(&self) -> Vec<usize> {
        let per_repetition = (self.text(200).len() - self.text(100).len()).div_ceil(100);
        let long = SMALL_BYTES.div_ceil(per_repetition.max(1));
        let nested = (LEVELS / GROWTH).checked_div(self.levels);
        nested.into_iter().chain([long]).collect()
    }
}

/// One shape at one pair of sizes, and what its work took.
#[derive(Debug, Clone)]
struct Timing {
    shape: Shape,
    count: usize,
    /// A run on the smaller text.
    small: Duration,
    /// A run on the larger one.
    large: Duration,
}

impl Timing {
    /// How many times longer the larger text took than linear work would have.
    fn ratio(&self) -> f64 {
        self.large.as_secs_f64() / (self.small * GROWTH_U32).as_secs_f64()
    }

    fn is_linear(&self) -> bool {
        let nests = self.shape.levels > 0;
        self.ratio() <= if nests { MOST_NESTED } else { MOST_IN_A_ROW }
    }
}

/// The smaller and the larger text of `shape`, the smaller with its construct `count` times.
fn texts(shape: Shape, count: usize) -> (String, String) {
    (shape.text(count), shape.text(count * GROWTH))
}

/// Runs `f`, which works on the texts of `shape`, on a thread of its own. If it takes longer than
/// `limit`, the process ends with a report of the shape.
fn on_its_own_thread<T: Send + 'static>(
    name: &str,
    (shape, count): (Shape, usize),
    limit: Duration,
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, Failure> {
    let label = format!("{name}: {} x{}", shape.name, count * GROWTH);
    match on_case_thread(&label, STACK, limit, f) {
        Ok((_, result)) => result,
        Err(reason) => end_the_process(&format!(
            "{name} was {reason}, on one text or on an eighth of it:{}",
            how_to_write(shape, count)
        )),
    }
}

/// Asserts that `work`, named `name`, takes time linear in the length of each text of `shapes`.
///
/// Every shape is timed once, several at a time, which is quick and crude. One that grew too
/// fast is timed again alone, in turns, and fails when it still does over all of them.
///
/// # Panics
/// Panics, naming each shape that grew too fast, how to write its text, and its times; or if
/// `work` panics. If it never finishes on a text, the process ends.
pub fn assert_linear(name: &'static str, shapes: &[Shape], work: fn(&str)) {
    assert_linear_within(TIME_LIMIT, name, shapes, work);
}

pub(super) fn assert_linear_within(
    limit: Duration,
    name: &'static str,
    shapes: &[Shape],
    work: fn(&str),
) {
    let texts: Vec<(Shape, usize)> = shapes
        .iter()
        .flat_map(|shape| shape.counts().into_iter().map(|count| (*shape, count)))
        .collect();
    let start = Instant::now();
    let mut suspects = Vec::new();
    let mut broken = Vec::new();
    for timed in time_all(limit, name, &texts, work) {
        match timed {
            Ok(timing) if timing.is_linear() => {}
            Ok(timing) => suspects.push(timing),
            Err(failure) => broken.push(failure),
        }
    }
    assert!(broken.is_empty(), "{name}: {broken:#?}");
    suspects.sort_by(|a, b| b.ratio().total_cmp(&a.ratio()));
    let mut grew = Vec::new();
    let mut timed_again = 0;
    for suspect in &suspects {
        if grew.len() == REPORTED {
            break;
        }
        timed_again += 1;
        let timing = time_again(name, suspect, work);
        if !timing.is_linear() {
            grew.push(timing);
        }
    }
    println!(
        "growth of `{name}`: {} texts of {} shapes, {timed_again} of them timed again, in {:.2?}",
        texts.len(),
        shapes.len(),
        start.elapsed()
    );
    let unconfirmed = suspects.len() - timed_again;
    assert!(grew.is_empty(), "{}", report(name, &grew, unconfirmed));
}

/// `crowded`'s two texts timed again alone, in turns, and what a run of each took over all of them.
fn time_again(name: &'static str, crowded: &Timing, work: fn(&str)) -> Timing {
    let timed = crowded.clone();
    let text = (crowded.shape, crowded.count);
    let timing = on_its_own_thread(name, text, TIME_LIMIT_AGAIN, move || {
        let (small, large) = texts(timed.shape, timed.count);
        let runs = Runs::of_work_that_takes(timed.small);
        let start = Instant::now();
        let (mut of_small, mut of_large) = (Vec::new(), Vec::new());
        loop {
            of_small.push(mean(work, &small, runs.of_small));
            of_large.push(mean(work, &large, runs.of_large));
            let timing = Timing {
                small: mean_but_the_slowest(&of_small),
                large: mean_but_the_slowest(&of_large),
                ..timed
            };
            let turns = of_small.len();
            let is_last = turns >= MOST_TURNS || start.elapsed() > SURE_AFTER;
            if turns >= FEWEST_TURNS && (timing.is_linear() || is_last) {
                return timing;
            }
        }
    });
    timing.expect("the work didn't panic the first time")
}

/// The mean of a few times without the slowest: a machine that stops everything for a while does so
/// in one of them.
fn mean_but_the_slowest(times: &[Duration]) -> Duration {
    let slowest = times.iter().max().copied().unwrap_or_default();
    let others = u32::try_from(times.len().saturating_sub(1)).unwrap_or(u32::MAX);
    (times.iter().sum::<Duration>() - slowest) / others.max(1)
}

/// Each text's timing, in order, a few texts at a time.
fn time_all(
    limit: Duration,
    name: &'static str,
    texts: &[(Shape, usize)],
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
                while let Some(&(shape, count)) = texts.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let timing = time(limit, name, (shape, count), work);
                    timings.lock().expect("timings lock").push(timing);
                }
            };
            let worker = thread::Builder::new().name(test.clone());
            worker.spawn_scoped(scope, work).expect("spawn a worker");
        }
    });
    let mut timings = timings.into_inner().expect("timings lock");
    // Threads finish in any order; the report has the shapes' own.
    timings.sort_by_key(|timing| {
        let timing: Option<&Timing> = timing.as_ref().ok();
        timing.and_then(|t| texts.iter().position(|text| *text == (t.shape, t.count)))
    });
    timings
}

/// How often each text is run for one time of it.
struct Runs {
    /// About as long as the runs of the large one, when the work is linear.
    of_small: u32,
    of_large: u32,
}

impl Runs {
    /// For a small text whose work takes `time`.
    fn of_work_that_takes(time: Duration) -> Self {
        let one = time.max(Duration::from_nanos(1)).as_nanos();
        let runs_in = |time: Duration| u32::try_from(time.as_nanos().div_ceil(one)).unwrap_or(1);
        let of_large = runs_in(SAMPLE).div_ceil(GROWTH_U32);
        Self {
            of_small: (of_large * GROWTH_U32).min(runs_in(LONG_SAMPLE)),
            of_large,
        }
    }
}

/// How long one of `runs` runs of `work` on `text` takes.
fn mean(work: fn(&str), text: &str, runs: u32) -> Duration {
    let start = Instant::now();
    for _ in 0..runs {
        work(text);
    }
    start.elapsed() / runs
}

/// How long the work takes on `shape` written `count` times, and on `shape` written [`GROWTH`]
/// times as many, each timed once. The small one is run for a third as long, which is quick. A
/// busy machine interrupts so short a run less often than the large one's, so some linear work
/// looks slow, and no slow work looks linear.
fn time(
    limit: Duration,
    name: &'static str,
    (shape, count): (Shape, usize),
    work: fn(&str),
) -> Result<Timing, Failure> {
    on_its_own_thread(name, (shape, count), limit, move || {
        let (small, large) = texts(shape, count);
        // The first run reads code and tables in, so it only says how many a time needs.
        let runs = Runs::of_work_that_takes(mean(work, &small, 1));
        let of_small = runs.of_small.div_ceil(3);
        // A run of the small text that's interrupted would hide that the large one is slow, so
        // it's timed on both sides of the large one, and the best counts.
        let before = mean(work, &small, of_small).min(mean(work, &small, of_small));
        let of_the_large = mean(work, &large, runs.of_large);
        let after = mean(work, &small, of_small);
        Timing {
            shape,
            count,
            small: before.min(after),
            large: of_the_large,
        }
    })
}

/// A shape's name, how often its construct stands in the larger text, and the text's parts.
fn how_to_write(shape: Shape, count: usize) -> String {
    format!(
        "\n- {}, {} times\n    {:?} + {:?} * n + {:?} + {:?} * n + {:?}",
        shape.name,
        count * GROWTH,
        shape.before,
        shape.open,
        shape.middle,
        shape.close,
        shape.after
    )
}

fn report(name: &str, grew: &[Timing], unconfirmed: usize) -> String {
    let mut out = format!(
        "{name} doesn't take time linear in its input on {} texts. The whole text took, beside \
         {GROWTH} times what an eighth of it does:",
        grew.len()
    );
    for timing in grew {
        let _ = write!(
            out,
            "{}\n    {:.1} times as long ({:.2?}, and {:.2?} for the eighth)",
            how_to_write(timing.shape, timing.count),
            timing.ratio(),
            timing.large,
            timing.small
        );
    }
    if unconfirmed > 0 {
        let _ = write!(
            out,
            "\nand up to {unconfirmed} more, which looked slow and weren't timed again"
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;
    use std::panic;
    use std::sync::OnceLock;

    use super::*;
    use crate::fuzz::Rng;

    const ROW: Shape = Shape {
        name: "names in a row",
        levels: 0,
        before: "<",
        open: "x# ",
        middle: "|",
        close: "",
        after: ">",
    };

    const NEST: Shape = Shape {
        name: "parentheses",
        levels: 1,
        before: "a",
        open: "(",
        middle: "1",
        close: ")",
        after: "\n",
    };

    #[test]
    fn a_shape_writes_its_construct_as_many_times_as_asked() {
        assert_eq!(ROW.text(3), "<x0 x1 x2 |>");
        assert_eq!(NEST.text(3), "a(((1)))\n");
        // Eight times 120 levels is under the limit of 1,000; eight times 1,000 is past it.
        assert_eq!(NEST.counts(), [120, 1_000]);
        assert_eq!(ROW.counts().len(), 1);
    }

    #[test]
    fn every_shape_has_a_name_of_its_own() {
        let shapes = shapes();
        for (at, shape) in shapes.iter().enumerate() {
            assert!(
                shapes[..at].iter().all(|other| other.name != shape.name),
                "two shapes are named {:?}",
                shape.name
            );
        }
    }

    #[test]
    fn work_that_reads_its_text_once_is_linear() {
        fn read_once(text: &str) {
            for ch in text.chars() {
                black_box(ch);
            }
        }
        assert_linear("read once", &[ROW, NEST], read_once);
    }

    #[test]
    fn a_pause_while_the_small_text_is_timed_hides_no_slow_work() {
        fn spin(time: Duration) {
            let start = Instant::now();
            while start.elapsed() < time {}
        }
        /// Quadratic work, whose second run, the first one timed, is interrupted for a second.
        fn paused_once(text: &str) {
            static RUNS: AtomicUsize = AtomicUsize::new(0);
            if RUNS.fetch_add(1, Ordering::Relaxed) == 1 {
                spin(Duration::from_secs(1));
            }
            let thousands = u32::try_from(text.len() / 1_000).expect("a short text");
            spin(Duration::from_micros(250) * thousands * thousands);
        }
        let payload = panic::catch_unwind(|| assert_linear("paused once", &[ROW], paused_once))
            .expect_err("quadratic work passed");
        let message = payload.downcast_ref::<String>().expect("a message");
        assert!(message.contains("- names in a row, "), "{message}");
    }

    /// A program that needs the same processor takes it for most of the time, a while at a time, so
    /// a short run often has it alone and a long one never does.
    #[test]
    fn linear_work_on_a_busy_machine_is_linear() {
        fn interrupted(text: &str) {
            static START: OnceLock<Instant> = OnceLock::new();
            let start = START.get_or_init(Instant::now);
            let mut left = text.len() / 20;
            while left > 0 {
                let slice = u64::try_from(start.elapsed().as_millis() / 7).expect("a short test");
                let is_free = Rng::new(slice).one_in(4);
                let from = Instant::now();
                while from.elapsed() < Duration::from_micros(10) {}
                left -= usize::from(is_free);
            }
        }
        assert_linear("interrupted", &[ROW; 4], interrupted);
    }

    #[test]
    fn work_that_reads_the_text_before_each_word_again_is_reported_with_its_shape() {
        fn read_again(text: &str) {
            for (at, _) in text.char_indices().step_by(16) {
                black_box(text[..at].chars().filter(|c| *c == '(').count());
            }
        }
        let payload = panic::catch_unwind(|| assert_linear("read again", &[ROW], read_again))
            .expect_err("quadratic work passed");
        let report = payload.downcast_ref::<String>().expect("a message");
        for part in [
            "read again doesn't take time linear in its input on 1 texts",
            "- names in a row, ",
            " times as long (",
            "\"<\" + \"x# \" * n + \"|\" + \"\" * n + \">\"",
        ] {
            assert!(report.contains(part), "{part:?} isn't in {report}");
        }
    }

    #[test]
    fn a_panic_of_the_work_is_reported_with_its_place() {
        let payload = panic::catch_unwind(|| assert_linear("panics", &[ROW], |_| panic!("boom")))
            .expect_err("a panic passed");
        let report = payload.downcast_ref::<String>().expect("a message");
        assert!(
            report.contains("boom") && report.contains("growth/mod.rs"),
            "{report}"
        );
    }
}
