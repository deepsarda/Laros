//! The processor time a thread has used. A clock goes on while other programs have the processor,
//! so on a busy machine it says more about them than about the work. This says how much work was
//! done, but for what the processor's caches and its other half make of it.
//!
//! Everything that asks the system for it is in this module, with the only `unsafe` function in the
//! workspace: nothing safe gives a thread's cycles on Windows.

use std::cell::Cell;
use std::time::Duration;

thread_local! {
    /// The time of a thread that [makes it up](pretend_to_use).
    static MADE_UP: Cell<Option<Duration>> = const { Cell::new(None) };
}

/// What the current thread has used since it started. Only the difference of two such times means
/// anything.
pub(crate) fn used_by_this_thread() -> Duration {
    MADE_UP.get().unwrap_or_else(system::used_by_this_thread)
}

/// Makes up that this thread uses `time`, for the tests of what's measured: it's exact on any machine, and
/// none goes by. From the first call on, the thread's time is only what it makes up. That's until it ends,
/// and each text and each case has a thread of its own. So real work is measured unless it calls this
/// itself.
pub fn pretend_to_use(time: Duration) {
    MADE_UP.set(Some(used_by_this_thread() + time));
}

#[cfg(windows)]
mod system {
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::System::Threading::GetCurrentThread;
    use windows_sys::Win32::System::WindowsProgramming::QueryThreadCycleTime;

    pub(super) fn used_by_this_thread() -> Duration {
        Duration::from_secs_f64(cycles_of_this_thread() as f64 / cycles_per_second())
    }

    #[expect(
        unsafe_code,
        reason = "no safe function gives a thread's cycles on Windows"
    )]
    fn cycles_of_this_thread() -> u64 {
        let mut cycles = 0;
        // SAFETY: `GetCurrentThread` takes nothing and can't fail. It gives a constant that stands
        // for the calling thread, with the right to query it, and is never closed.
        // `QueryThreadCycleTime` writes one `u64` to the place it's given, which is a local
        // variable that nothing else refers to.
        let is_known = unsafe { QueryThreadCycleTime(GetCurrentThread(), &raw mut cycles) };
        assert_ne!(is_known, 0, "Windows says how many cycles a thread used");
        cycles
    }

    /// A thread that keeps the processor for a short while uses the cycles of all of it, and one
    /// that's interrupted uses fewer. So the most of many tries is right.
    fn cycles_per_second() -> f64 {
        const TRIES: usize = 50;
        const TRY: Duration = Duration::from_micros(200);
        static RATE: OnceLock<f64> = OnceLock::new();
        *RATE.get_or_init(|| {
            let rate = |_| {
                let (start, before) = (Instant::now(), cycles_of_this_thread());
                while start.elapsed() < TRY {}
                let cycles = cycles_of_this_thread() - before;
                cycles as f64 / start.elapsed().as_secs_f64()
            };
            (0..TRIES).map(rate).fold(0.0, f64::max)
        })
    }
}

#[cfg(unix)]
mod system {
    use std::time::Duration;

    use rustix::time::{ClockId, clock_gettime};

    pub(super) fn used_by_this_thread() -> Duration {
        let used = clock_gettime(ClockId::ThreadCPUTime);
        Duration::try_from(used).expect("a thread's time isn't negative")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::time::{Duration, Instant};
    use std::{fs, thread};

    use super::{pretend_to_use, used_by_this_thread};

    #[test]
    fn a_thread_that_waits_uses_no_time() {
        let start = used_by_this_thread();
        thread::sleep(Duration::from_millis(300));
        let used = used_by_this_thread() - start;
        assert!(used < Duration::from_millis(30), "{used:?}");
    }

    /// Real time, so nothing in it is exact.
    #[test]
    fn a_thread_that_works_uses_time_and_not_much_more_than_goes_by() {
        let (clock, start) = (Instant::now(), used_by_this_thread());
        while clock.elapsed() < Duration::from_millis(100) {}
        let used = used_by_this_thread() - start;
        let gone_by = clock.elapsed();
        assert!(
            Duration::ZERO < used && used < gone_by * 2,
            "{used:?} of {gone_by:?}"
        );
    }

    #[test]
    fn a_thread_that_makes_its_time_up_uses_exactly_that_and_every_other_thread_is_measured() {
        let work = || std::hint::black_box((0..100_000_u32).fold(0, |sum, n| sum ^ n));
        pretend_to_use(Duration::ZERO);
        let start = used_by_this_thread();
        for time in [1, 700, 5_000_000_000] {
            work();
            pretend_to_use(Duration::from_nanos(time));
        }
        let used = used_by_this_thread() - start;
        assert_eq!(used, Duration::from_nanos(5_000_000_701));

        let really_used = thread::spawn(move || {
            let start = used_by_this_thread();
            work();
            used_by_this_thread() - start
        });
        assert_ne!(really_used.join().expect("it ends"), Duration::ZERO);
    }

    /// The lint lists of a manifest, by the tool's name: `rust` and `clippy`.
    fn lints(manifest: &str, prefix: &str) -> BTreeMap<String, Vec<String>> {
        let mut lists = BTreeMap::new();
        let mut current: Option<String> = None;
        for line in manifest.lines().filter(|line| !line.trim().is_empty()) {
            if let Some(header) = line.strip_prefix('[') {
                current = header
                    .strip_prefix(prefix)
                    .map(|tool| tool.trim_end_matches(']').to_owned());
            } else if let Some(tool) = &current
                && !line.starts_with('#')
            {
                let list: &mut Vec<String> = lists.entry(tool.clone()).or_default();
                list.push(line.to_owned());
            }
        }
        lists
    }

    #[test]
    fn this_crates_lints_are_the_workspaces_but_for_one_that_allows_exceptions() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let read = |path: &str| fs::read_to_string(here.join(path)).expect("a manifest");
        let mut workspace = lints(&read("../../Cargo.toml"), "workspace.lints.");
        let rust = workspace.get_mut("rust").expect("the workspace has lints");
        let unsafe_code = rust
            .iter_mut()
            .find(|lint| lint.as_str() == "unsafe_code = \"forbid\"")
            .expect("the workspace forbids unsafe code");
        *unsafe_code = "unsafe_code = \"deny\"".to_owned();
        assert_eq!(lints(&read("Cargo.toml"), "lints."), workspace);
    }

    #[test]
    fn one_function_alone_is_allowed_to_be_unsafe() {
        fn count_in(dir: &Path, found: &mut Vec<(String, usize)>) {
            for entry in fs::read_dir(dir).expect("a folder of this crate") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    count_in(&path, found);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    let text = fs::read_to_string(&path).expect("a source file");
                    // Put together here, so that this test isn't counted itself.
                    let block = ["unsafe", " {"].concat();
                    let lint = ["unsafe_code", ","].concat();
                    let count = text.matches(&block).count() + text.matches(&lint).count();
                    if count > 0 {
                        let name = path.file_name().expect("a file's name");
                        found.push((name.to_string_lossy().into_owned(), count));
                    }
                }
            }
        }
        let mut found = Vec::new();
        for dir in ["src", "tests"] {
            count_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join(dir), &mut found);
        }
        // The exception and the block it's for.
        assert_eq!(found, [("processor_time.rs".to_owned(), 2)]);
    }
}
