//! One check on a thread of its own, with the 1 MiB stack the compiler promises to fit in: it's
//! waited for a limited time, and a panic in it is a failure, not the end of the run.

use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Once, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use super::Check;
use crate::fuzz::{Exercised, Failure, Input};

/// The stack each case runs on: the stack the compiler promises to fit in.
pub const CASE_STACK: usize = 1 << 20;

/// What every case thread's name starts with; the panic hook stays quiet on these threads.
const THREAD_PREFIX: &str = "laros-fuzz";

/// How long a check on one fixed input may run.
const ALONE_LIMIT: Duration = Duration::from_secs(5);

/// What `f` returns and how long it took, run on a case thread named `name` with `stack` bytes
/// of stack; `None` when it's still running after `limit`, its thread left to finish on its own.
pub(crate) fn on_case_thread<T: Send + 'static>(
    name: &str,
    stack: usize,
    limit: Duration,
    f: impl FnOnce() -> T + Send + 'static,
) -> Option<(Duration, Result<T, Failure>)> {
    install_quiet_panic_hook();
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name(format!("{THREAD_PREFIX} {name}"))
        .stack_size(stack)
        .spawn(move || {
            let start = Instant::now();
            let result = catch_panic(f);
            // Nobody listens any more when the limit has passed.
            let _ = sender.send((start.elapsed(), result));
        })
        .expect("spawn a case thread");
    receiver.recv_timeout(limit).ok()
}

/// Runs `check` on `input` on a case thread, or `None` if it runs too long.
pub(super) fn run_alone(input: &Input, check: &Arc<Check>) -> Option<Result<Exercised, Failure>> {
    let (input, check) = (input.clone(), check.clone());
    let (_, result) = on_case_thread("one input", CASE_STACK, ALONE_LIMIT, move || check(&input))?;
    Some(result.and_then(|checked| checked))
}

/// Runs `check` on one fixed input, on a 1 MiB thread as the random cases run, and panics with
/// the failure if it fails: the body of a regression test.
pub fn assert_passes(
    input: &Input,
    check: impl Fn(&Input) -> Result<Exercised, Failure> + Send + Sync + 'static,
) -> Exercised {
    let check: Arc<Check> = Arc::new(check);
    match run_alone(input, &check) {
        Some(Ok(exercised)) => exercised,
        Some(Err(failure)) => panic!(
            "property `{}` broken: {}\n   detail: {}\n   input: {}",
            failure.property,
            failure.signature,
            failure.detail,
            input.to_rust()
        ),
        None => panic!("didn't terminate on {}", input.to_rust()),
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
            let is_case_thread = thread::current()
                .name()
                .is_some_and(|name| name.starts_with(THREAD_PREFIX));
            if is_case_thread {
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
