//! Texts mixed from the ones that the compiler's own tests are about: one put where another has a
//! place for something, two in a row, one inside an example of the spec or something unfinished, and a
//! few changes on top. Each test tries a mistake alone or in a place or two. Here it stands in any, with
//! any other beside it.

use laros_docs::choose_entry;
use laros_test_support::fuzz::{
    Exercised, Failure, Fuzz, Input, PLACE, Rng, corpus, mutate, test_texts,
};

use crate::inside_something_unfinished::PLACES;
use crate::invariants::{ENTRIES, check_parse, entry_named};
use crate::mutated::label;

/// Cases per run, sized for a few seconds in an optimized build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 2_500;

/// How many texts one case holds: most are so short that a thread for one alone costs more than its
/// check. A run draws each text of the tests several times.
const TEXTS_IN_A_CASE: usize = 10;

/// How deep one text stands in others' places.
const DEEPEST: usize = 3;

/// How long a text may get, in bytes, by standing in each place of another. One of the tests' texts is a table
/// of 22 KB with 75 places. In its own places it's 1.6 MB, and reading that a few times takes a large part of
/// the time that a case has.
const LONGEST: usize = 100_000;

pub(crate) fn mixed(rng: &mut Rng) -> Input {
    let files = (0..TEXTS_IN_A_CASE).map(|_| {
        if rng.one_in(5) {
            let (entry, before, after) = rng.pick(&PLACES);
            return ((*entry).to_owned(), format!("{before}{}{after}", text(rng)));
        }
        let text = text(rng);
        let entry = if rng.one_in(4) {
            *rng.pick(&ENTRIES)
        } else {
            label(choose_entry(&text))
        };
        (entry.to_owned(), text)
    });
    Input {
        files: files.collect(),
    }
}

fn text(rng: &mut Rng) -> String {
    let text = match rng.below(10) {
        0 => {
            let example = &rng.pick(corpus()).text;
            let (at, piece) = (rng.char_boundary(example), piece(rng, DEEPEST - 1));
            format!("{}{piece}{}", &example[..at], &example[at..])
        }
        1 | 2 => format!("{}\n{}\n", piece(rng, 0), piece(rng, 0)),
        _ => piece(rng, 0),
    };
    if rng.one_in(2) {
        return text;
    }
    let changes = rng.between(1, 3);
    mutate(rng, &text, changes)
}

/// One text, `depth` places deep in others.
fn piece(rng: &mut Rng, depth: usize) -> String {
    let tests = test_texts();
    if depth < DEEPEST && rng.one_in(2) {
        let around = rng.pick(&tests.places);
        let inside = piece(rng, depth + 1);
        let in_each = around.len() + around.matches(PLACE).count() * inside.len();
        return match around.split_once(PLACE) {
            Some((before, _)) if rng.one_in(3) => format!("{before}{inside}"),
            _ if in_each > LONGEST => inside,
            _ => around.replace(PLACE, &inside),
        };
    }
    let text = rng.pick(&tests.texts);
    match rng.below(10) {
        0 => format!("{text} {}", rng.pick(&tests.texts)),
        1 => format!("{text}{}", rng.pick(&tests.texts)),
        2 => format!("{text}\n{text}"),
        _ => text.clone(),
    }
}

fn check(input: &Input) -> Result<Exercised, Failure> {
    let texts = input.files.iter().map(|(entry, text)| {
        check_parse(entry, text)?;
        Ok(entry_named(entry))
    });
    texts.collect()
}

#[test]
fn the_tests_texts_put_into_each_others_places_keep_every_property() {
    let summary = Fuzz::new("mixed syntax", CASES).run(mixed, check);
    for entry in ENTRIES {
        summary.assert_share(entry, 4);
    }
}
