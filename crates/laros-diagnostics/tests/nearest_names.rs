//! Every way to look for a near name gives the name that the rule gives when each name is measured
//! against it, one after the other: "the close-enough name with the smallest distance. A tie goes to
//! the first in the candidates' sorted order, by code point, so the answer never depends on the
//! order the names were read in" (Compiler → 12. Diagnostics → A nearest name, rules 1 to 3). The
//! rule is written out here as plainly as it reads, and compared on short names, all of them, and
//! on random ones.

use laros_base::Name;
use laros_diagnostics::{NearestName, SortedNames, nearest_name, osa_distance};

fn letters(name: &str) -> Vec<char> {
    name.chars().collect()
}

/// Rule 1: "the number of edits that turn one into the other, where an edit inserts, deletes or
/// replaces one character, or swaps two neighbouring characters …. Characters are code points."
fn distance(a: &[char], b: &[char]) -> usize {
    let mut table = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            if i == 0 || j == 0 {
                table[i][j] = i + j;
                continue;
            }
            let replaced = table[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let one_more = table[i - 1][j].min(table[i][j - 1]) + 1;
            table[i][j] = replaced.min(one_more);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                table[i][j] = table[i][j].min(table[i - 2][j - 2] + 1);
            }
        }
    }
    table[a.len()][b.len()]
}

/// How far `name` is from `written`, where it's close enough. Rule 2: "at most a third of the written
/// name's length, and never less than 1 …. The same letters in another case are always close enough,
/// and closer than any other name …. A one-letter name takes only itself in the other letter case or a
/// longer name." The written name itself is never offered, and neither is a name with no letters.
fn how_far(written: &str, name: &str) -> Option<usize> {
    if name == written || name.is_empty() {
        return None;
    }
    let in_lowercase =
        |name: &str| -> Vec<char> { name.chars().flat_map(char::to_lowercase).collect() };
    if in_lowercase(name) == in_lowercase(written) {
        return Some(0);
    }
    let (letters, of_name) = (letters(written), letters(name));
    let is_taken = letters.len() > 1 || of_name.len() > 1;
    let distance = distance(&letters, &of_name);
    (is_taken && distance <= (letters.len() / 3).max(1)).then_some(distance)
}

/// Rule 3: the names of `names` at the smallest distance from `written`, by their code points. The
/// first is the nearest, and the others tie with it.
fn nearest_of_all<'a>(written: &str, names: &[&'a str]) -> Vec<&'a str> {
    let mut close: Vec<(usize, Vec<char>, &str)> = names
        .iter()
        .filter_map(|name| Some((how_far(written, name)?, letters(name), *name)))
        .collect();
    close.sort();
    close.dedup();
    let least = close.first().map(|&(distance, ..)| distance);
    let nearest = close.into_iter().filter(|&(d, ..)| Some(d) == least);
    nearest.map(|(.., name)| name).collect()
}

fn sorted(names: &[&str]) -> SortedNames {
    names.iter().map(|name| Name::new(name)).collect()
}

/// The nearest of `names`, in which every search agrees: over all of them as they're read, over all
/// of them sorted, and over some of each, in parts, the sorted ones first or last.
#[track_caller]
fn assert_every_search_finds(written: &str, names: &[&str], nearest: Option<&str>) {
    let shown = || format!("`{written}` among {names:?}");
    assert_eq!(
        nearest_name(written, names.iter().copied()),
        nearest,
        "{}",
        shown()
    );

    let all = sorted(names);
    let mut search = NearestName::to(written);
    search.look_through(&all);
    assert_eq!(search.found(), nearest, "sorted: {}", shown());

    let third = names.len() / 3;
    let (first, rest) = names.split_at(third);
    let (second, last) = rest.split_at(third);
    let (first_sorted, last_sorted) = (sorted(first), sorted(last));
    let mut search = NearestName::to(written);
    search.look_through(&first_sorted);
    search.look_at(second.iter().copied());
    search.look_through(&last_sorted);
    assert_eq!(
        search.found(),
        nearest,
        "read between two sorted parts: {}",
        shown()
    );

    let mut search = NearestName::to(written);
    search.look_at(last.iter().copied());
    search.look_at(second.iter().copied());
    search.look_through(&first_sorted);
    assert_eq!(search.found(), nearest, "a sorted part last: {}", shown());
}

/// Every name of at most `longest` letters of `alphabet`, the empty one first.
fn every_name(alphabet: &[char], longest: usize) -> Vec<String> {
    let mut names = vec![String::new()];
    let mut from = 0;
    for _ in 0..longest {
        let to = names.len();
        for at in from..to {
            for letter in alphabet {
                names.push(format!("{}{letter}", names[at]));
            }
        }
        from = to;
    }
    names
}

#[test]
fn the_distance_between_any_two_short_names_is_the_fewest_edits() {
    let names = every_name(&['a', 'b', 'c'], 5);
    assert_eq!(names.len(), 1 + 3 + 9 + 27 + 81 + 243);
    for a in &names {
        for b in &names {
            assert_eq!(
                osa_distance(a, b),
                distance(&letters(a), &letters(b)),
                "{a} and {b}"
            );
        }
    }
}

#[test]
fn every_search_finds_the_nearest_of_any_two_short_names() {
    let names = every_name(&['a', 'b', 'B'], 3);
    for written in names.iter().filter(|written| !written.is_empty()) {
        for one in &names {
            for other in &names {
                let two = [one.as_str(), other.as_str()];
                let nearest = nearest_of_all(written, &two).first().copied();
                assert_every_search_finds(written, &two, nearest);
            }
        }
    }
}

/// A code of ISO 4217 and a constant of another language are written in capitals throughout.
#[test]
fn the_same_letters_in_another_case_are_nearer_than_every_other_name() {
    let rows: [(&str, &[&str], Option<&str>); 9] = [
        ("INR", &["Inr", "Usd"], Some("Inr")),
        ("USERID", &["user", "userId"], Some("userId")),
        ("userid", &["userId", "userIds"], Some("userId")),
        // One edit away, and `Inr` two.
        ("INR", &["IND", "Inr"], Some("Inr")),
        ("Id", &["ID", "iD", "Ids"], Some("ID")),
        ("É", &["e", "é"], Some("é")),
        // The written name itself.
        ("INR", &["INR"], None),
        // Two other letters of three, and of five.
        ("INR", &["Iqd", "Ils"], None),
        ("Price", &["Prune"], None),
    ];
    for (written, names, nearest) in rows {
        assert_every_search_finds(written, names, nearest);
    }
}

/// SplitMix64, so that a failure is the same on every machine.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn name(&mut self, alphabet: &[char], longest: usize) -> Vec<char> {
        let length = self.below(longest + 1);
        (0..length)
            .map(|_| alphabet[self.below(alphabet.len())])
            .collect()
    }

    /// `name` after `edits` random edits: a letter more, one less, another one, or two swapped.
    fn edited(&mut self, name: &[char], alphabet: &[char], edits: usize) -> Vec<char> {
        let mut name = name.to_vec();
        for _ in 0..edits {
            let letter = alphabet[self.below(alphabet.len())];
            let at = self.below(name.len() + 1);
            match self.below(4) {
                1 if at < name.len() => drop(name.remove(at)),
                2 if at < name.len() => name[at] = letter,
                3 if at + 1 < name.len() => name.swap(at, at + 1),
                _ => name.insert(at, letter),
            }
        }
        name
    }
}

/// `name` with the case of each of its letters turned around, where that's one letter as well.
fn in_the_other_case(name: &[char]) -> Vec<char> {
    let turned = |&letter: &char| {
        let mut other: Vec<char> = if letter.is_lowercase() {
            letter.to_uppercase().collect()
        } else {
            letter.to_lowercase().collect()
        };
        if other.len() == 1 {
            other.remove(0)
        } else {
            letter
        }
    };
    name.iter().map(turned).collect()
}

/// Few letters make many names that are near, and many ties. `é` and `日` are two and three bytes
/// long, `É` is `é` in the other letter case, and `ß` has no other case of one letter.
const ALPHABETS: [&[char]; 4] = [
    &['a', 'b'],
    &['a', 'A', 'b', '_'],
    &['a', 'é', 'É', '日', 'ß'],
    &['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j'],
];

#[test]
fn every_search_finds_the_nearest_of_many_random_names() {
    let mut random = Random(1);
    let [mut none, mut one, mut ties, mut far, mut of_one_letter] = [0; 5];
    let mut in_another_case = 0;
    for case in 0..20_000 {
        let alphabet = ALPHABETS[random.below(ALPHABETS.len())];
        let longest = [1, 4, 9, 13][random.below(4)];
        let mut written = random.name(alphabet, longest);
        if written.is_empty() {
            written.push(alphabet[0]);
        }
        let names: Vec<String> = (0..random.below(30))
            .map(|_| {
                let name = match random.below(30) {
                    0 => in_the_other_case(&written),
                    1..10 => random.name(alphabet, longest + 2),
                    _ => {
                        let edits = random.below(6);
                        random.edited(&written, alphabet, edits)
                    }
                };
                name.into_iter().collect()
            })
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let written: String = written.into_iter().collect();

        let nearest = nearest_of_all(&written, &names);
        println!("case {case}");
        assert_every_search_finds(&written, &names, nearest.first().copied());

        none += usize::from(nearest.is_empty());
        one += usize::from(nearest.len() == 1);
        ties += usize::from(nearest.len() > 1);
        let is_far = |name: &&str| distance(&letters(&written), &letters(name)) > 1;
        far += usize::from(nearest.first().is_some_and(is_far));
        of_one_letter += usize::from(written.chars().count() == 1 && !nearest.is_empty());
        let limit = (written.chars().count() / 3).max(1);
        let is_far = |name: &&str| {
            how_far(&written, name) == Some(0)
                && distance(&letters(&written), &letters(name)) > limit
        };
        in_another_case += usize::from(nearest.first().is_some_and(is_far));
    }
    // Each kind of answer comes up often enough for the comparison to say something about it.
    let seen = [none, one, ties, far, of_one_letter, in_another_case];
    assert!(seen.iter().all(|&cases| cases > 300), "{seen:?}");
}
