//! The Laros text that the compiler's own tests are written about: every string of their Rust code.
//! It holds each mistake that somebody thought of, so it reaches the errors that a random change of
//! correct code hardly ever makes. The code of the crate's [programs](crate::programs), and the strings
//! of tests that are gone, belong to it too.

mod rust_strings;

use std::collections::HashSet;
use std::fs;
use std::sync::OnceLock;

use super::corpus::workspace_root;
use crate::files_below;
use crate::programs::{code_of_programs, kept_strings};
use rust_strings::strings;

/// Whose tests are read.
const CRATES: [&str; 3] = ["laros-syntax", "laros-hir", "laros-db"];

/// The random tests, which these texts are for: their own strings name properties, and pieces of
/// code that make a text only together.
const RANDOM_TESTS: [&str; 2] = ["random_inputs", "random_projects"];

/// What stands for a place in one of [`TestTexts::places`], as the tests' own templates write it.
pub const PLACE: char = '§';

/// The strings of the compiler's tests, and the code of the programs beside them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestTexts {
    /// The whole ones.
    pub texts: Vec<String>,
    /// Those with a [`PLACE`] in them, where a test puts something of its own.
    pub places: Vec<String>,
}

/// The strings of the compiler's tests, each once, in the order of the files' paths and then of
/// their code, then those kept as text files, read once. As with [`super::corpus`], a seed draws the same ones on every run until a
/// test changes.
pub fn test_texts() -> &'static TestTexts {
    static TEXTS: OnceLock<TestTexts> = OnceLock::new();
    TEXTS.get_or_init(read_tests)
}

fn read_tests() -> TestTexts {
    let crates = workspace_root().join("crates");
    let of_a_random_test =
        |path: &str| path.split('/').any(|folder| RANDOM_TESTS.contains(&folder));
    let mut seen = HashSet::new();
    let (places, texts) = CRATES
        .iter()
        .flat_map(|name| files_below(&crates.join(name).join("tests")))
        .filter(|(path, _)| path.ends_with(".rs") && !of_a_random_test(path))
        .flat_map(|(_, file)| strings(&fs::read_to_string(file).expect("a test's code is read")))
        .chain(kept_strings())
        .chain(code_of_programs())
        .filter(|text| !text.trim().is_empty() && !is_sentence(text))
        .filter(|text| seen.insert(text.clone()))
        .partition(|text| text.contains(PLACE));
    TestTexts { texts, places }
}

/// Whether `text` is what a test says, or what it expects a message to say, and no Laros code: a
/// line of several words with nothing of code in it but what it quotes.
fn is_sentence(text: &str) -> bool {
    let mut quoted = false;
    let has_code = text.chars().any(|c| {
        quoted ^= c == '`';
        !quoted && "{}<>;=()[]\"\n".contains(c)
    });
    !has_code && text.split(' ').count() > 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tests_are_read_in_the_same_order_every_time() {
        assert_eq!(read_tests(), read_tests());
    }

    #[test]
    fn a_sentence_has_no_code_but_what_it_quotes() {
        for code in [
            "a b c d e;",
            "if (a) { b }",
            "x = \"a b c d e\"",
            "a b c",
            "a\nb c d e f",
        ] {
            assert!(!is_sentence(code), "{code:?}");
        }
        for sentence in [
            "a value is missing after `=`",
            "Write `a = { b }` instead of it.",
            "an edit that leaves its error",
        ] {
            assert!(is_sentence(sentence), "{sentence:?}");
        }
    }

    #[test]
    fn the_tests_have_thousands_of_texts_and_hundreds_of_places() {
        let TestTexts { texts, places } = test_texts();
        assert!(texts.len() > 5_000, "only {} texts", texts.len());
        assert!(places.len() > 200, "only {} places", places.len());
        assert!(texts.iter().all(|text| !text.contains(PLACE)));
    }
}
