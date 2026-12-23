//! Deterministic "Did you mean …?" nearest-name matcher.
//!
//! Implements the exact rule from `docs/design.md`
//! (Compiler -> 12. Diagnostics -> A nearest name: every "Did you mean" line):
//! 1. Distance is optimal string alignment (Damerau-Levenshtein with adjacent
//!    character swaps counting as 1 edit) over Unicode scalar values (code points).
//! 2. Threshold is `max(1, written_chars / 3)` (integer division). A one-letter name takes only
//!    itself in the other letter case or a longer name.
//! 3. Smallest distance within threshold wins; ties break deterministically by
//!    lexicographic code-point order (never by candidate input order).

/// Computes the optimal string alignment (restricted Damerau-Levenshtein) edit
/// distance between two strings over Unicode code points.
#[must_use]
pub fn osa_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    Rows::default()
        .distance_within(&a, &b, usize::MAX)
        .expect("every distance is within `usize::MAX`")
}

/// The last three rows of the distance table, all that the next row reads. They're kept from
/// one candidate to the next, so comparing a name with every name in scope allocates once.
#[derive(Default)]
struct Rows {
    before_last: Vec<usize>,
    last: Vec<usize>,
    current: Vec<usize>,
}

impl Rows {
    /// The distance between `a` and `b`, or `None` as soon as it's known to be over `limit`.
    fn distance_within(&mut self, a: &[char], b: &[char], limit: usize) -> Option<usize> {
        // An edit changes the length by one at most.
        if a.len().abs_diff(b.len()) > limit {
            return None;
        }
        self.last.clear();
        self.last.extend(0..=b.len());
        let mut last_lowest = 0;
        for i in 1..=a.len() {
            self.current.clear();
            self.current.push(i);
            let mut lowest = i;
            for j in 1..=b.len() {
                let cost = usize::from(a[i - 1] != b[j - 1]);
                let mut best = (self.last[j] + 1)
                    .min(self.current[j - 1] + 1)
                    .min(self.last[j - 1] + cost);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    best = best.min(self.before_last[j - 2] + 1);
                }
                self.current.push(best);
                lowest = lowest.min(best);
            }
            // Every later row is built from the two before it, by steps that only add.
            if lowest > limit && last_lowest > limit {
                return None;
            }
            last_lowest = lowest;
            // The rows move up by one; the oldest is written over next.
            std::mem::swap(&mut self.before_last, &mut self.last);
            std::mem::swap(&mut self.last, &mut self.current);
        }
        Some(self.last[b.len()]).filter(|&distance| distance <= limit)
    }
}

/// Whether `candidate` may be offered for `written` at all, however close it is. One edit
/// turns any letter into any other, so a one-letter name takes only itself in the other letter
/// case or a longer name: an unknown `x` never suggests `y`. A candidate with no letters names
/// nothing.
fn may_suggest(written: &[char], candidate: &[char]) -> bool {
    match (written, candidate) {
        (_, []) => false,
        ([written], [candidate]) => written.to_lowercase().eq(candidate.to_lowercase()),
        _ => true,
    }
}

/// Finds the single closest candidate name to `written`, or `None` if none that
/// [may be offered](may_suggest) is within `max(1, written.chars().count() / 3)`.
#[must_use]
pub fn nearest_name<'a>(
    written: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let written: Vec<char> = written.chars().collect();
    if written.is_empty() {
        return None;
    }
    let threshold = (written.len() / 3).max(1);

    let mut rows = Rows::default();
    let mut chars: Vec<char> = Vec::new();
    let mut best: Option<(usize, &'a str)> = None;
    for candidate in candidates {
        chars.clear();
        chars.extend(candidate.chars());
        if !may_suggest(&written, &chars) {
            continue;
        }
        // One farther than the best so far can't win; one as far still can, by its spelling.
        let limit = best.map_or(threshold, |(distance, _)| distance);
        let Some(distance) = rows.distance_within(&written, &chars, limit) else {
            continue;
        };
        if distance > 0 && best.is_none_or(|nearest| (distance, candidate) < nearest) {
            best = Some((distance, candidate));
        }
    }

    best.map(|(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_nearest_transposed_candidate_names() {
        assert_eq!(nearest_name("bagde", ["badge", "empty"]), Some("badge"));
        assert_eq!(nearest_name("abuot", ["about", "contact"]), Some("about"));
        assert_eq!(nearest_name("tgas", ["tags", "title"]), Some("tags"));
    }

    #[test]
    fn tie_breaking_is_lexicographic_and_order_independent() {
        // Both "cat" and "bat" are distance 1 from "hat".
        assert_eq!(nearest_name("hat", ["cat", "bat"]), Some("bat"));
        assert_eq!(nearest_name("hat", ["bat", "cat"]), Some("bat"));
    }

    /// "A one-letter name takes only itself in the other letter case or a longer name, so an
    /// unknown `x` never suggests `y`" (rule 2).
    #[test]
    fn a_one_letter_name_suggests_itself_in_the_other_case_or_a_longer_name() {
        assert_eq!(nearest_name("x", ["y", "t"]), None);
        assert_eq!(nearest_name("x", ["y", "X"]), Some("X"));
        assert_eq!(nearest_name("É", ["y", "é"]), Some("é"));
        assert_eq!(nearest_name("x", ["y", "xs"]), Some("xs"));
        // One edit away at most, and a tie is still the first by code point.
        assert_eq!(nearest_name("x", ["xyz", "ab"]), None);
        assert_eq!(nearest_name("x", ["ax", "X"]), Some("X"));
        // A longer name still takes a one-letter one.
        assert_eq!(nearest_name("xs", ["x"]), Some("x"));
        assert_eq!(nearest_name("x", [""]), None);
    }

    #[test]
    fn respects_threshold_and_unicode_code_points() {
        // Length 5 -> threshold max(1, 5/3) = 1. Distance 2 must be rejected.
        assert_eq!(osa_distance("bagde", "bxxde"), 2);
        assert_eq!(nearest_name("bagde", ["bxxde"]), None);

        // Length 9 -> threshold 3. Distance 3 is accepted, distance 4 is rejected.
        assert_eq!(nearest_name("abcdefghi", ["abcxyzghi"]), Some("abcxyzghi"));
        assert_eq!(nearest_name("abcdefghi", ["abwxyzghi"]), None);

        // Exact match (distance 0) is not suggested as "Did you mean".
        assert_eq!(nearest_name("badge", ["badge"]), None);

        // Empty written name never suggests anything.
        assert_eq!(nearest_name("", ["a"]), None);

        // Unicode code-point swap counts as 1 edit.
        assert_eq!(osa_distance("café", "caéf"), 1);
        assert_eq!(nearest_name("caéf", ["café"]), Some("café"));
    }
}
