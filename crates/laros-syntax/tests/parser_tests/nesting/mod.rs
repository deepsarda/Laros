//! The 1,000-level nesting limit, for every construct that nests, and inputs far deeper or longer
//! than any real file. Every test runs on a plain thread with a 1 MiB stack and no stack growth
//! of its own, so a stage that recursed without `maybe_grow` would overflow here.

mod broken_constructs;
mod deep_inputs;
mod every_construct;
mod limit;
mod long_runs_of_brackets;

/// Runs `f` on a fresh thread with a 1 MiB stack.
pub(crate) fn on_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .expect("spawn a test thread")
        .join()
        .expect("the test thread panicked");
}
