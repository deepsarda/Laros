//! One check on a thread of its own, with the 1 MiB stack the compiler promises to fit in: it's
//! waited for a limited time, and a panic in it is a failure, not the end of the run.

use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Once, mpsc};
use std::thread;
use std::time::Duration;

use super::Check;
use super::ending::{TIME_LIMIT, Watched, end_the_process};
use super::report::this_test;
use crate::fuzz::processor_time::used_by_this_thread;
use crate::fuzz::{Exercised, Failure, Input};

/// The stack each case runs on: the stack the compiler promises to fit in.
///
/// On Linux it may be larger. The C library there gives a new thread the stack of one that has ended, if that's up to
/// four times what the new one asks for, and a thread's default is twice this. So a case that needs a little more
/// than this may pass there.
pub const CASE_STACK: usize = 1 << 20;

/// What every case thread's name starts with; the panic hook stays quiet on these threads.
const THREAD_PREFIX: &str = "laros-fuzz";

/// Why work was given up on, as in "still running after 60s".
pub(crate) type GivenUp = String;

/// What `f` returns and the processor time it used, run on a case thread named `name` with `stack`
/// bytes of stack. When it's given up on, after `limit` at the latest, its thread goes on. So the
/// caller says what it knows then, and ends the process ([`end_the_process`]).
pub(crate) fn on_case_thread<T: Send + 'static>(
    name: &str,
    stack: usize,
    limit: Duration,
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<(Duration, Result<T, Failure>), GivenUp> {
    install_quiet_panic_hook();
    let (sender, receiver) = mpsc::channel();
    let _watched = {
        let (name, sender) = (name.to_owned(), sender.clone());
        // Nobody listens any more if the work has finished just now.
        let give_up = move |reason| drop(sender.send(Err(reason)));
        Watched::new(limit, Box::new(move || name.clone()), Box::new(give_up))
    };
    thread::Builder::new()
        .name(format!("{THREAD_PREFIX} {name}"))
        .stack_size(stack)
        .spawn(move || {
            let start = used_by_this_thread();
            let result = catch_panic(f);
            let used = used_by_this_thread() - start;
            // Nobody listens any more if it was given up on.
            let _ = sender.send(Ok((used, result)));
        })
        .expect("spawn a case thread");
    receiver.recv().expect("the work or its watcher answers")
}

pub(super) fn is_on_a_case_thread() -> bool {
    let current = thread::current();
    let name = current.name();
    name.is_some_and(|name| name.starts_with(THREAD_PREFIX))
}

/// Runs `check` on `input` on a case thread, for `limit` at the most: the processor time it used, and
/// its result.
pub(super) fn run_alone(
    input: &Input,
    check: &Arc<Check>,
    limit: Duration,
) -> Result<(Duration, Result<Exercised, Failure>), GivenUp> {
    let (input, check) = (input.clone(), check.clone());
    let (used, result) = on_case_thread("one input", CASE_STACK, limit, move || check(&input))?;
    Ok((used, result.and_then(|checked| checked)))
}

/// Runs `check` on one fixed input, on a 1 MiB thread as the random cases run, and panics with
/// the failure if it fails: the body of a regression test. If it never finishes, the process ends.
pub fn assert_passes(
    input: &Input,
    check: impl Fn(&Input) -> Result<Exercised, Failure> + Send + Sync + 'static,
) -> Exercised {
    assert_passes_within(TIME_LIMIT, input, check)
}

pub(super) fn assert_passes_within(
    limit: Duration,
    input: &Input,
    check: impl Fn(&Input) -> Result<Exercised, Failure> + Send + Sync + 'static,
) -> Exercised {
    let check: Arc<Check> = Arc::new(check);
    match run_alone(input, &check, limit) {
        Ok((_, Ok(exercised))) => exercised,
        Ok((_, Err(failure))) => panic!(
            "property `{}` broken: {}\n   detail: {}\n   input: {}",
            failure.property,
            failure.signature,
            failure.detail,
            input.to_rust()
        ),
        Err(reason) => end_the_process(&format!(
            "{reason}, on this input:\n      {}\n   reproduce: {}",
            input.to_rust(),
            this_test()
        )),
    }
}

/// `f`'s result, or a panic it raised as a failure of the property that nothing panics.
fn catch_panic<T>(f: impl FnOnce() -> T) -> Result<T, Failure> {
    LAST_PANIC.with(|last| last.take());
    panic::catch_unwind(AssertUnwindSafe(f)).map_err(|payload| {
        let message = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("a panic with no message")
            .to_owned();
        let place = LAST_PANIC
            .with(|last| last.take())
            .unwrap_or_else(|| String::from("an unknown place"));
        Failure::new("no panic", format!("panicked at {place}"), message)
    })
}

thread_local! {
    /// Where the last panic on this thread was raised.
    static LAST_PANIC: std::cell::Cell<Option<String>> = const { std::cell::Cell::new(None) };
}

/// Installs, once, a panic hook that records where a case thread panicked and prints nothing,
/// since the report prints each failure once; panics on every other thread print as before.
fn install_quiet_panic_hook() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if is_on_a_case_thread() {
                let place = info.location().map_or_else(
                    || String::from("an unknown place"),
                    |l| {
                        format!(
                            "{}:{}:{}",
                            l.file().replace('\\', "/"),
                            l.line(),
                            l.column()
                        )
                    },
                );
                LAST_PANIC.with(|last| last.set(Some(place)));
            } else {
                previous(info);
            }
        }));
    });
}
