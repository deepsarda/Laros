//! Deterministic "Did you mean …?" nearest-name matcher.
//!
//! Implements the exact rule from `docs/design.md`
//! (Compiler -> 12. Diagnostics -> A nearest name: every "Did you mean" line):
//! 1. Distance is optimal string alignment (Damerau-Levenshtein with adjacent
//!    character swaps counting as 1 edit) over Unicode scalar values (code points).
//! 2. Threshold is `max(1, written_chars / 3)` (integer division).
//! 3. Smallest distance within threshold wins; ties break deterministically by
//!    lexicographic code-point order (never by candidate input order).

/// Computes the optimal string alignment (restricted Damerau-Levenshtein) edit
/// distance between two strings over Unicode code points.
#[must_use]
pub fn osa_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let m = a_chars.len();
    let n = b_chars.len();

    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }

    let stride = n + 1;
    let mut dp = vec![0usize; (m + 1) * stride];

    for i in 0..=m {
        dp[i * stride] = i;
    }
    for (j, cell) in dp.iter_mut().enumerate().take(n + 1) {
        *cell = j;
    }

    for i in 1..=m {
        for j in 1..=n {
            let cost = usize::from(a_chars[i - 1] != b_chars[j - 1]);
            let mut best = (dp[(i - 1) * stride + j] + 1)
                .min(dp[i * stride + (j - 1)] + 1)
                .min(dp[(i - 1) * stride + (j - 1)] + cost);

            if i > 1
                && j > 1
                && a_chars[i - 1] == b_chars[j - 2]
                && a_chars[i - 2] == b_chars[j - 1]
            {
                best = best.min(dp[(i - 2) * stride + (j - 2)] + 1);
            }

            dp[i * stride + j] = best;
        }
    }

    dp[m * stride + n]
}

/// Finds the single closest candidate name to `written`, or `None` if none is
/// within `max(1, written.chars().count() / 3)`.
#[must_use]
pub fn nearest_name<'a>(
    written: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let written_len = written.chars().count();
    if written_len == 0 {
        return None;
    }
    let threshold = (written_len / 3).max(1);

    let mut best: Option<(usize, &'a str)> = None;
    for candidate in candidates {
        let dist = osa_distance(written, candidate);
        if dist == 0 || dist > threshold {
            continue;
        }
        match best {
            None => best = Some((dist, candidate)),
            Some((best_dist, best_name)) => {
                if dist < best_dist || (dist == best_dist && candidate < best_name) {
                    best = Some((dist, candidate));
                }
            }
        }
    }

    best.map(|(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_design_doc_worked_examples() {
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
