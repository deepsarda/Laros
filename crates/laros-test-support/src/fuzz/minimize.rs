//! Delta debugging: shrinking a failing input to a small one that fails the same way.

use std::time::Instant;

use super::Input;

/// How much a minimization may spend.
#[derive(Debug)]
pub(super) struct Budget {
    pub(super) checks_left: usize,
    pub(super) deadline: Instant,
    pub(super) checks_run: usize,
}

impl Budget {
    fn spent(&self) -> bool {
        self.checks_left == 0 || Instant::now() >= self.deadline
    }
}

/// The smallest input found, within `budget`, that `fails` still accepts: whole files left out
/// first, then lines of each file, then characters.
pub(super) fn minimize(
    input: &Input,
    budget: &mut Budget,
    fails: &mut dyn FnMut(&Input) -> bool,
) -> Input {
    let mut best = input.clone();
    let mut test = |candidate: &Input, budget: &mut Budget| {
        if budget.spent() {
            return false;
        }
        budget.checks_left -= 1;
        budget.checks_run += 1;
        fails(candidate)
    };

    let mut file = 0;
    while best.files.len() > 1 && file < best.files.len() {
        let mut candidate = best.clone();
        candidate.files.remove(file);
        if test(&candidate, budget) {
            best = candidate;
        } else {
            file += 1;
        }
    }

    for file in 0..best.files.len() {
        for by_lines in [true, false] {
            let text = best.files[file].1.clone();
            let units: Vec<&str> = if by_lines {
                text.split_inclusive('\n').collect()
            } else {
                text.split_inclusive(|_| true).collect()
            };
            let kept = ddmin(units, &mut |units: &[&str]| {
                let mut candidate = best.clone();
                candidate.files[file].1 = units.concat();
                test(&candidate, budget)
            });
            best.files[file].1 = kept.concat();
        }
    }
    best
}

/// Zeller's ddmin, removing complements only: a sublist of `units` that `fails` accepts, from
/// which no one chunk of the final granularity can be removed.
fn ddmin<T: Clone>(mut units: Vec<T>, fails: &mut dyn FnMut(&[T]) -> bool) -> Vec<T> {
    let mut chunks = 2usize;
    while !units.is_empty() {
        let size = units.len().div_ceil(chunks);
        let mut reduced = false;
        let mut start = 0;
        while start < units.len() {
            let end = (start + size).min(units.len());
            let mut candidate = units[..start].to_vec();
            candidate.extend_from_slice(&units[end..]);
            if fails(&candidate) {
                units = candidate;
                chunks = chunks.saturating_sub(1).max(2);
                reduced = true;
                break;
            }
            start = end;
        }
        if !reduced {
            if size == 1 {
                break;
            }
            chunks = (chunks * 2).min(units.len());
        }
    }
    units
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn ddmin_keeps_exactly_the_units_a_failure_needs() {
        let units: Vec<u32> = (0..40).collect();
        let kept = ddmin(units, &mut |u: &[u32]| u.contains(&7) && u.contains(&31));
        assert_eq!(kept, [7, 31]);
    }

    #[test]
    fn minimize_drops_files_then_lines_then_characters() {
        let input = Input {
            files: vec![
                (String::from("a.lr"), String::from("one\ntwo\n")),
                (String::from("b.lr"), String::from("x\nab<é3x>cd\ny\n")),
            ],
        };
        let mut budget = Budget {
            checks_left: 10_000,
            deadline: Instant::now() + Duration::from_secs(60),
            checks_run: 0,
        };
        let shrunk = minimize(&input, &mut budget, &mut |i: &Input| {
            i.files.iter().any(|(_, text)| text.contains("é3"))
        });
        assert_eq!(shrunk.files, [(String::from("b.lr"), String::from("é3"))]);
    }
}
