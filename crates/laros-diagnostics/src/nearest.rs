//! Deterministic "Did you mean …?" nearest-name matcher.
//!
//! Implements the exact rule from `docs/design.md`
//! (Compiler -> 12. Diagnostics -> A nearest name: every "Did you mean" line):
//! 1. Distance is optimal string alignment (Damerau-Levenshtein with adjacent
//!    character swaps counting as 1 edit) over Unicode scalar values (code points).
//! 2. The same letters in another case are always near, and nearer than any other name. Of the others, the threshold
//!    is `max(1, written_chars / 3)` (integer division), and a one-letter name takes only a longer one.
//! 3. Smallest distance within threshold wins; ties break deterministically by
//!    lexicographic code-point order (never by candidate input order).
//!
//! Names that many searches look through, like all of a file's, are kept as [`SortedNames`], where
//! a search reads only the few near the written one.

use laros_base::Name;

use crate::sorted_names::SortedNames;

/// Computes the optimal string alignment (restricted Damerau-Levenshtein) edit
/// distance between two strings over Unicode code points.
#[must_use]
pub fn osa_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    Table::default()
        .distance_within(&a, &b, 0, usize::MAX)
        .expect("every distance is within `usize::MAX`")
}

/// The distances between the start of the written name and the start of a candidate: a row for
/// each letter of the candidate and one before them, with a column for each of the written name
/// and one before them. The rows are kept from one candidate to the next, so a search allocates
/// once, and candidates that start alike share the rows of that start.
#[derive(Debug, Default)]
struct Table {
    rows: Vec<Vec<usize>>,
    /// The least that a distance found through each row can be.
    least: Vec<usize>,
}

/// How many letters of a candidate are enough to know that it's too far from the written name.
/// Every name of its length that starts with them is too far as well.
#[derive(Debug)]
struct TooFar {
    letters: usize,
}

impl Table {
    /// The distance between `written` and `candidate`, unless it's over `limit`, which often
    /// shows long before the candidate's end. The first `shared` letters are those of the
    /// candidate before this one, which was read at least that far and was as long.
    fn distance_within(
        &mut self,
        written: &[char],
        candidate: &[char],
        shared: usize,
        limit: usize,
    ) -> Result<usize, TooFar> {
        if self.rows.len() <= candidate.len() {
            self.rows.resize_with(candidate.len() + 1, Vec::new);
            self.least.resize(candidate.len() + 1, 0);
        }
        if shared == 0 {
            self.rows[0].clear();
            self.rows[0].extend(0..=written.len());
            // An edit changes the length by one at most.
            self.least[0] = written.len().abs_diff(candidate.len());
            if self.least[0] > limit {
                return Err(TooFar { letters: 0 });
            }
        }
        for row in shared + 1..=candidate.len() {
            self.fill_row(written, candidate, row);
            // Every way to the end goes through this row, or swaps two letters over it, which costs as
            // much as a way through it.
            if self.least[row] > limit {
                return Err(TooFar { letters: row });
            }
        }
        let distance = self.rows[candidate.len()][written.len()];
        if distance > limit {
            return Err(TooFar {
                letters: candidate.len(),
            });
        }
        Ok(distance)
    }

    /// Fills row `i`, for the letter `i - 1` of `candidate`, from the two rows before it.
    fn fill_row(&mut self, written: &[char], candidate: &[char], i: usize) {
        let (above, below) = self.rows.split_at_mut(i);
        let (last, row) = (&above[i - 1], &mut below[0]);
        row.clear();
        row.push(i);
        for j in 1..=written.len() {
            let cost = usize::from(candidate[i - 1] != written[j - 1]);
            let mut best = (last[j] + 1).min(row[j - 1] + 1).min(last[j - 1] + cost);
            if i > 1
                && j > 1
                && candidate[i - 1] == written[j - 2]
                && candidate[i - 2] == written[j - 1]
            {
                best = best.min(above[i - 2][j - 2] + 1);
            }
            row.push(best);
        }
        // What's left of the two names differs in length by at least this much.
        let rest = candidate.len() - i;
        let through = |(j, distance): (usize, &usize)| distance + rest.abs_diff(written.len() - j);
        self.least[i] = row.iter().enumerate().map(through).min().unwrap_or(0);
    }
}

/// Whether `candidate` may be offered for `written` at all, however close it is. One edit
/// turns any letter into any other, so a one-letter name takes only a longer name: an unknown `x`
/// never suggests `y`. A candidate with no letters names nothing.
fn may_suggest(written: &[char], candidate: &[char]) -> bool {
    !candidate.is_empty() && (written.len() > 1 || candidate.len() > 1)
}

/// `name` with each of its letters in lowercase: two names with the same letters give the same.
pub(crate) fn in_lowercase(name: &str) -> impl Iterator<Item = char> {
    name.chars().flat_map(char::to_lowercase)
}

/// Finds the single closest candidate name to `written`, or `None` if none that
/// [may be offered](may_suggest) is within `max(1, written.chars().count() / 3)`.
#[must_use]
pub fn nearest_name<'a>(
    written: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let mut search = NearestName::to(written);
    search.look_at(candidates);
    search.found()
}

/// The search for the one name nearest to a written one, among names from several places. The
/// order they're looked at in changes nothing.
#[derive(Debug)]
pub struct NearestName<'a> {
    written: Vec<char>,
    lowercase: String,
    table: Table,
    best: Option<(usize, &'a str)>,
}

impl<'a> NearestName<'a> {
    #[must_use]
    pub fn to(written: &str) -> Self {
        Self {
            written: written.chars().collect(),
            lowercase: in_lowercase(written).collect(),
            table: Table::default(),
            best: None,
        }
    }

    /// The farthest a name can be and still win. One as far as the best so far can, by its
    /// spelling.
    fn limit(&self) -> usize {
        self.best
            .map_or((self.written.len() / 3).max(1), |(distance, _)| distance)
    }

    /// Looks at each of `names`.
    pub fn look_at(&mut self, names: impl IntoIterator<Item = &'a str>) {
        if self.written.is_empty() {
            return;
        }
        let mut letters: Vec<char> = Vec::new();
        for name in names {
            letters.clear();
            letters.extend(name.chars());
            if in_lowercase(name).eq(self.lowercase.chars()) {
                self.keep_same_letters(name);
                continue;
            }
            // One that's too far away is passed over.
            let _ = self.compare(name, &letters, 0, self.limit());
        }
    }

    /// Looks through `names`, reading only those that start near enough to the written name.
    pub fn look_through(&mut self, names: &'a SortedNames) {
        if self.written.is_empty() {
            return;
        }
        for (_, name) in names.with_letters_of(&self.lowercase) {
            self.keep_same_letters(name.as_str());
        }
        let length = self.written.len();
        // The nearest are most often as long, and the first one found narrows the rest.
        let mut difference = 0;
        while difference <= self.limit() {
            if let Some(shorter) = length.checked_sub(difference) {
                self.look_through_equally_long(names.of_length(shorter));
            }
            if difference > 0 {
                self.look_through_equally_long(names.of_length(length + difference));
            }
            difference += 1;
        }
    }

    /// Keeps `name`, which has the letters of the written one, unless it is the written one. It's nearer than any with
    /// other letters, however many of its own differ in their case.
    fn keep_same_letters(&mut self, name: &'a str) {
        let is_other = !name.chars().eq(self.written.iter().copied());
        if is_other && self.best.is_none_or(|best| (0, name) < best) {
            self.best = Some((0, name));
        }
    }

    /// Looks through `names`, sorted by their spelling and all of one length. Those that start
    /// alike stand together, so one start that's too far passes over all of them.
    fn look_through_equally_long(&mut self, mut names: &'a [(usize, Name)]) {
        let mut limit = self.limit();
        let mut before: Vec<char> = Vec::new();
        let mut letters: Vec<char> = Vec::new();
        while let Some(((_, name), rest)) = names.split_first() {
            let name = name.as_str();
            letters.clear();
            letters.extend(name.chars());
            let pairs = before.iter().zip(&letters);
            let shared = pairs
                .take_while(|(before, letter)| before == letter)
                .count();
            names = match self.compare(name, &letters, shared, limit) {
                // Of two as far, the first by spelling wins, and none after this one is.
                Ok(Some(distance)) => {
                    limit = distance - 1;
                    rest
                }
                Ok(None) => rest,
                Err(TooFar { letters: enough }) => {
                    let start = name
                        .char_indices()
                        .nth(enough)
                        .map_or(name, |(end, _)| &name[..end]);
                    let alike =
                        rest.partition_point(|(_, other)| other.as_str().starts_with(start));
                    &rest[alike..]
                }
            };
            if limit == 0 {
                return;
            }
            std::mem::swap(&mut before, &mut letters);
        }
    }

    /// Compares `name`, spelled in `letters`, with the written one, and keeps it when it's the
    /// nearest so far. The table holds the rows of its first `shared` letters. Gives back how far
    /// it is, or `None` for one that can't be offered: the written name itself is no other name.
    fn compare(
        &mut self,
        name: &'a str,
        letters: &[char],
        shared: usize,
        limit: usize,
    ) -> Result<Option<usize>, TooFar> {
        let distance = self
            .table
            .distance_within(&self.written, letters, shared, limit)?;
        if distance == 0 || !may_suggest(&self.written, letters) {
            return Ok(None);
        }
        if self.best.is_none_or(|best| (distance, name) < best) {
            self.best = Some((distance, name));
        }
        Ok(Some(distance))
    }

    /// The nearest name of all it looked at, when one was near enough.
    #[must_use]
    pub fn found(self) -> Option<&'a str> {
        self.best.map(|(_, name)| name)
    }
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
