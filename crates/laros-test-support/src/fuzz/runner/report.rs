//! The report of a failed run: each distinct failure, its cases, and the shortest one's input,
//! minimized and whole, with the command that runs it again. When a candidate of a minimization
//! never finishes, the report ends the process too.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use super::ending::end_the_process;
use super::thread_of_case::{GivenUp, run_alone};
use super::{Check, Fuzz, Generate};
use crate::fuzz::minimize::minimize;
use crate::fuzz::{Failure, Input};

/// How many distinct failures are minimized, and what each minimization may spend: checks, and the
/// processor time that they use. So a busy machine changes nothing about what it finds.
const MINIMIZED_FAILURES: usize = 6;
const MINIMIZE_CHECKS: usize = 4_000;
const MINIMIZE_TIME: Duration = Duration::from_secs(10);

impl Fuzz {
    /// The report of every distinct failure: its cases, and the input of the shortest of them,
    /// minimized and whole. An input that never finished isn't minimized: each candidate
    /// would leave one more thread running.
    pub(super) fn report(
        &self,
        failures: &[(usize, Failure)],
        generate: &Arc<Generate>,
        check: &Arc<Check>,
    ) -> String {
        // Distinct failures, by property and signature, each with its cases.
        let mut distinct: Vec<(&Failure, Vec<(usize, &Failure)>)> = Vec::new();
        for (index, failure) in failures {
            match distinct.iter_mut().find(|(f, _)| f.same_as(failure)) {
                Some((_, cases)) => cases.push((*index, failure)),
                None => distinct.push((failure, vec![(*index, failure)])),
            }
        }
        let ran = match self.only {
            Some(case) => format!("case {case} alone"),
            None => format!("{} cases", self.cases),
        };
        let mut out = format!(
            "property test `{}` failed: {} distinct failures in {} failing cases (seed {:#x}, \
             {ran})\n",
            self.name,
            distinct.len(),
            failures.len(),
            self.seed,
        );
        let mut hung = None;
        for (n, (failure, cases)) in distinct.iter().enumerate() {
            let (shown, input, detail) = cases
                .iter()
                .map(|(case, failure)| (*case, self.input(*case, generate), &failure.detail))
                .min_by_key(|(case, input, _)| (input.len(), *case))
                .expect("a failure has a case");
            let indices: Vec<usize> = cases.iter().take(12).map(|(case, _)| *case).collect();
            let _ = writeln!(
                out,
                "\n{}. property `{}` broken: {}\n   in {} case(s): {indices:?}\n   detail: \
                 {detail}",
                n + 1,
                failure.property,
                failure.signature,
                cases.len(),
            );
            let shrinks = self.shrinks
                && failure.property != "terminates"
                && failure.property != "takes time linear in its input";
            if shrinks && n < MINIMIZED_FAILURES && hung.is_none() {
                let (small, checks);
                (small, checks, hung) = self.minimized(&input, failure, check);
                let _ = writeln!(
                    out,
                    "   minimized input ({checks} checks):\n      {}",
                    small.to_rust()
                );
            }
            let _ = writeln!(
                out,
                "   input of case {shown}, the shortest ({} bytes):\n      {}\n   reproduce: \
                 LAROS_FUZZ_SEED={:#x} LAROS_FUZZ_CASE={shown} {}",
                input.len(),
                input.to_rust(),
                self.seed,
                this_test()
            );
        }
        if let Some((input, reason)) = hung {
            let _ = writeln!(
                out,
                "\nMinimizing stopped at an input that was {reason}:\n      {}",
                input.to_rust()
            );
            end_the_process(&out);
        }
        out
    }

    /// `input` shrunk while `check` still fails it the way it failed first, the number of checks
    /// that took, and the candidate that was given up on, if one was: it's the last one tried.
    fn minimized(
        &self,
        input: &Input,
        failure: &Failure,
        check: &Arc<Check>,
    ) -> (Input, usize, Option<(Input, GivenUp)>) {
        let (mut checks, mut used, mut hung) = (0, Duration::ZERO, None);
        let small = minimize(input, &mut |candidate: &Input| {
            if hung.is_some() || checks == MINIMIZE_CHECKS || used >= MINIMIZE_TIME {
                return false;
            }
            checks += 1;
            match run_alone(candidate, check, self.hang_limit) {
                Ok((time, result)) => {
                    used += time;
                    result.is_err_and(|f| f.same_as(failure))
                }
                Err(reason) => {
                    hung = Some((candidate.clone(), reason));
                    false
                }
            }
        });
        (small, checks, hung)
    }
}

/// The command that runs the current test alone.
pub(super) fn this_test() -> String {
    command_for(thread::current().name())
}

/// The command that runs the test alone whose thread is named `test`.
pub(super) fn command_for(test: Option<&str>) -> String {
    let mut command = String::from("cargo test");
    let package = std::env::var("CARGO_PKG_NAME").ok();
    if let Some(package) = &package {
        let _ = write!(command, " -p {package}");
    }
    // A test binary is its target's name, then `-` and a hash; the library's own is the
    // package's name.
    let target = std::env::current_exe().ok().and_then(|exe| {
        let stem = Path::new(&exe).file_stem()?.to_str()?.to_owned();
        stem.rsplit_once('-').map(|(target, _)| target.to_owned())
    });
    if let (Some(target), Some(package)) = (target, package) {
        if target == package.replace('-', "_") {
            command.push_str(" --lib");
        } else {
            let _ = write!(command, " --test {target}");
        }
    }
    // With one test thread, a test runs on the main one, which isn't named after it.
    if let Some(test) = test.filter(|name| *name != "main") {
        let _ = write!(command, " -- --exact {test}");
    }
    command
}
