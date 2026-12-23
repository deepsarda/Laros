//! Work that never finishes. A thread can't be stopped from outside, and one in a loop that adds
//! nodes takes all of the machine's memory within a minute or two. So work that's given up on
//! **ends the process**, as soon as its report is printed, and the program's other tests are cut
//! off with it.
//!
//! One thread watches all work, and gives up on it for one of two reasons. The program takes far
//! more memory than its tests ever need: that's found within a second or two, however slow the
//! machine is. Or the work runs past a limit that no real work comes near: on a busy machine, a
//! thread may wait for seconds before it runs at all.

use std::io::{self, Write as _};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, Once, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::memory::{memory_limit, memory_taken};
use super::report::command_for;
use super::settings::is_long_run;
use super::thread_of_case::is_on_a_case_thread;
use crate::fuzz::Input;

/// How long one piece of work may run.
pub(crate) const TIME_LIMIT: Duration = Duration::from_secs(60);

/// Work that takes longer than this may be taking memory. Asking the system for that is slow, so
/// it isn't asked while all work is quick.
const MAY_TAKE_MEMORY_AFTER: Duration = Duration::from_millis(250);

/// How long work may take before it's named, at once. When the process is stopped from outside,
/// that's all that says what it was doing. A loop that adds nodes takes gigabytes in a second, so
/// a long run, whose memory is limited, names its work early.
fn named_after() -> Duration {
    Duration::from_millis(if is_long_run() { 100 } else { 2_000 })
}

/// Prints `report` and ends the process, as failed.
pub(crate) fn end_the_process(report: &str) -> ! {
    static ENDING: Mutex<()> = Mutex::new(());
    // Never unlocked: when two threads end the process, one report is printed whole.
    let _first = ENDING.lock();
    print_at_once(&format!(
        "\n{report}\nThe whole test program ends here, and its other tests are cut off: a thread that \
         never finishes can't be stopped, and may go on taking memory."
    ));
    process::exit(101)
}

/// Prints a line past the test harness, which keeps what a test prints until the test ends.
fn print_at_once(line: &str) {
    // With nowhere to print, there's nothing left to say it to.
    let _ = io::stderr().write_all(format!("{line}\n").as_bytes());
}

/// Runs `f`, which works on `text`, on this thread. If it's given up on, the process ends with a
/// report that names the text: for a test that goes through a fixed list. A case of a
/// [`Fuzz`](super::Fuzz) is watched itself, so its texts aren't.
pub fn in_time<T>(label: &str, text: &str, f: impl FnOnce() -> T) -> T {
    in_time_of(TIME_LIMIT, label, text, f)
}

pub(super) fn in_time_of<T>(limit: Duration, label: &str, text: &str, f: impl FnOnce() -> T) -> T {
    if is_on_a_case_thread() {
        return f();
    }
    let input = Input::one(label, text);
    let test = thread::current().name().map(str::to_owned);
    let report = {
        let input = input.clone();
        move |reason: String| {
            let (input, reproduce) = (input.to_rust(), command_for(test.as_deref()));
            end_the_process(&format!(
                "{reason}, on this text:\n      {input}\n   reproduce: {reproduce}"
            ))
        }
    };
    let _watched = Watched::new(limit, Box::new(move || input.to_rust()), Box::new(report));
    f()
}

/// Work that's being done now.
struct Work {
    id: u64,
    name: Box<dyn Fn() -> String + Send>,
    /// The name of the thread that asked for it, which is the test's.
    test: String,
    since: Instant,
    limit: Duration,
    is_named: bool,
    /// Called with the reason, once at most.
    give_up: Option<Box<dyn FnOnce(String) + Send>>,
}

impl Work {
    fn full_name(&self) -> String {
        format!("{}, in {}", (self.name)(), self.test)
    }

    fn name_it(&mut self) {
        if !self.is_named {
            let (elapsed, name) = (self.since.elapsed(), self.full_name());
            print_at_once(&format!("still running after {elapsed:.1?}: {name}"));
            self.is_named = true;
        }
    }
}

static WORK: Mutex<Vec<Work>> = Mutex::new(Vec::new());

fn all_work() -> MutexGuard<'static, Vec<Work>> {
    // A list of plain values: a panic leaves it whole.
    WORK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Work that's on the list until this is dropped.
pub(super) struct Watched(u64);

impl Watched {
    pub(super) fn new(
        limit: Duration,
        name: Box<dyn Fn() -> String + Send>,
        give_up: Box<dyn FnOnce(String) + Send>,
    ) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        static WATCHER: Once = Once::new();
        WATCHER.call_once(|| {
            thread::spawn(watch);
        });
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        all_work().push(Work {
            id,
            name,
            test: thread::current().name().unwrap_or("main").to_owned(),
            since: Instant::now(),
            limit,
            is_named: false,
            give_up: Some(give_up),
        });
        Self(id)
    }
}

impl Drop for Watched {
    fn drop(&mut self) {
        let mut all = all_work();
        let Some(at) = all.iter().position(|work| work.id == self.0) else {
            return;
        };
        let done = all.swap_remove(at);
        drop(all);
        if done.is_named {
            let (elapsed, name) = (done.since.elapsed(), done.full_name());
            print_at_once(&format!("finished after {elapsed:.1?}: {name}"));
        }
    }
}

/// Looks at all work several times a second, for as long as the process runs.
fn watch() {
    let named_after = named_after();
    loop {
        thread::sleep(Duration::from_millis(50));
        let mut longest = Duration::ZERO;
        for work in all_work().iter_mut() {
            let elapsed = work.since.elapsed();
            longest = longest.max(elapsed);
            if elapsed > named_after {
                work.name_it();
            }
            if elapsed > work.limit
                && let Some(give_up) = work.give_up.take()
            {
                give_up(format!("still running after {:?}", work.limit));
            }
        }
        if longest > MAY_TAKE_MEMORY_AFTER
            && let Some(bytes) = memory_taken()
            && bytes > memory_limit()
        {
            give_up_on_the_longest(bytes);
        }
    }
}

/// Gives up on the work that has had the most time to take `bytes` of memory. The rest is named, as
/// it may be what takes it.
fn give_up_on_the_longest(bytes: u64) {
    let mut all = all_work();
    all.sort_by_key(|work| work.since);
    all.iter_mut().for_each(Work::name_it);
    let Some(work) = all.first_mut() else { return };
    let (elapsed, megabytes) = (work.since.elapsed(), bytes >> 20);
    if let Some(give_up) = work.give_up.take() {
        give_up(format!(
            "still running after {elapsed:.1?} while the program takes {megabytes} MB of memory (if it \
             finishes when it runs alone, the memory is taken by other work named above)"
        ));
    }
}
