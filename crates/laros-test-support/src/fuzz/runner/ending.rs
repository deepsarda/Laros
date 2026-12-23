//! Work that never finishes. A thread can't be stopped from outside, and one in a loop that adds
//! nodes takes all of the machine's memory within a minute or two. So the first case, text or
//! candidate that runs too long **ends the process**, as soon as its report is printed. The other
//! tests of the program are cut off with it.

use std::io::{self, Write as _};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, Once, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::report::command_for;
use super::thread_of_case::is_on_a_case_thread;
use crate::fuzz::Input;

/// How long one text of a fixed list may be worked on.
const TEXT_LIMIT: Duration = Duration::from_secs(10);

/// Work that takes longer than this is named at once. When the process is stopped from outside, for
/// the memory it takes, that's all that says what it was doing.
pub(super) const NAMED_AFTER: Duration = Duration::from_secs(2);

/// Prints `report` and ends the process, as failed.
pub(crate) fn end_the_process(report: &str) -> ! {
    static ENDING: Mutex<()> = Mutex::new(());
    // Never unlocked: when two threads run too long, one report is printed whole.
    let _first = ENDING.lock();
    print_at_once(&format!(
        "\n{report}\nThe whole test program ends here, and its other tests are cut off: a thread that \
         never finishes can't be stopped, and may go on taking memory."
    ));
    process::exit(101)
}

/// Prints a line past the test harness, which keeps what a test prints until the test ends.
pub(super) fn print_at_once(line: &str) {
    // With nowhere to print, there's nothing left to say it to.
    let _ = io::stderr().write_all(format!("{line}\n").as_bytes());
}

/// Runs `f`, which works on `text`, on this thread. If it takes too long, the process ends with a
/// report that names the text: for a test that goes through a fixed list. A case of a
/// [`Fuzz`](super::Fuzz) is timed itself, so its texts aren't.
pub fn in_time<T>(label: &str, text: &str, f: impl FnOnce() -> T) -> T {
    in_time_of(TEXT_LIMIT, label, text, f)
}

pub(super) fn in_time_of<T>(limit: Duration, label: &str, text: &str, f: impl FnOnce() -> T) -> T {
    if is_on_a_case_thread() {
        return f();
    }
    let _watched = Watched::new(limit, Input::one(label, text));
    f()
}

/// A text that's worked on now.
struct Work {
    id: u64,
    input: Input,
    /// The name of the thread, which is the test's.
    test: Option<String>,
    since: Instant,
    limit: Duration,
    is_named: bool,
}

static WORK: Mutex<Vec<Work>> = Mutex::new(Vec::new());

fn work() -> MutexGuard<'static, Vec<Work>> {
    // A list of plain values: a panic leaves it whole.
    WORK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes its [`Work`] off the list when it's dropped.
struct Watched(u64);

impl Watched {
    fn new(limit: Duration, input: Input) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        static WATCHER: Once = Once::new();
        WATCHER.call_once(|| {
            thread::spawn(watch);
        });
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        work().push(Work {
            id,
            input,
            test: thread::current().name().map(str::to_owned),
            since: Instant::now(),
            limit,
            is_named: false,
        });
        Self(id)
    }
}

impl Drop for Watched {
    fn drop(&mut self) {
        work().retain(|work| work.id != self.0);
    }
}

/// Looks at the list a few times a second, for as long as the process runs.
fn watch() {
    loop {
        thread::sleep(Duration::from_millis(200));
        for work in work().iter_mut() {
            let elapsed = work.since.elapsed();
            let input = || work.input.to_rust();
            if elapsed > work.limit {
                end_the_process(&format!(
                    "still running after {:?} on this text:\n      {}\n   reproduce: {}",
                    work.limit,
                    input(),
                    command_for(work.test.as_deref())
                ));
            }
            if elapsed > NAMED_AFTER && !work.is_named {
                print_at_once(&format!("still running after {NAMED_AFTER:?}: {}", input()));
                work.is_named = true;
            }
        }
    }
}
