//! The Laros text that the compiler's own tests are written about: every string of their Rust code.
//! It holds each mistake that somebody thought of, so it reaches the errors that a random change of
//! correct code hardly ever makes. The code of the crate's [programs](crate::programs), and the strings
//! of tests that are gone, belong to it too.

mod rust_strings;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::corpus::{sorted_dir, workspace_root};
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
    let mut files = Vec::new();
    for name in CRATES {
        let tests = workspace_root().join("crates").join(name).join("tests");
        collect_rust_files(&tests, &mut files);
    }
    let mut seen = HashSet::new();
    let (places, texts) = files
        .iter()
        .flat_map(|path| strings(&fs::read_to_string(path).expect("a test's code is read")))
        .chain(kept_strings())
        .chain(code_of_programs())
        .filter(|text| !text.trim().is_empty() && !is_sentence(text))
        .filter(|text| seen.insert(text.clone()))
        .partition(|text| text.contains(PLACE));
    TestTexts { texts, places }
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for path in sorted_dir(dir) {
        if path.is_dir() {
            if !RANDOM_TESTS.iter().any(|name| path.ends_with(name)) {
                collect_rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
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
