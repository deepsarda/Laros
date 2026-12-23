//! Every contextual keyword is an ordinary name wherever it doesn't stand where the spec makes it
//! a keyword (Language specification → Lexical structure → Keywords → Contextual keywords). So
//! each word of the spec's table, in every form a name can start a statement in, in every kind of
//! body, and everywhere a name is declared, parses with no error and to the tree an ordinary name
//! gives; and so does each word next to each other one. Nothing here is random. A normal run takes
//! every word to every place with a part of the forms, and every form there with some of the words;
//! `LAROS_FUZZ_CASES` makes it all of them.

mod declared;
mod forms;
mod pairs;
mod statements;
mod words;

use std::collections::BTreeMap;

use laros_test_support::fuzz::is_long_run;

use crate::tree_shape::{TreeShape, clean_shape};

/// What stands for the word in a form.
const WORD: &str = "WORD";

/// What stands for a second word, in a form of two.
const OTHER: &str = "OTHER";

/// One text to try each word in.
struct Form {
    /// The place, as a failure names it: "a function's body".
    place: &'static str,
    /// The form, as a failure names it.
    form: String,
    /// The whole file, [`WORD`] in place of the word.
    file: String,
}

impl Form {
    /// The file with `word` in it, and `other` as the second word.
    fn with(&self, word: &str, other: &str) -> String {
        self.file.replace(WORD, word).replace(OTHER, other)
    }
}

/// Forms, each with the tree it has when its words are ordinary names.
struct Expected<'f> {
    forms: Vec<(&'f Form, TreeShape)>,
    /// Whether the forms are valid as one file. An import comes first in its file, so forms that
    /// hold one aren't.
    can_be_joined: bool,
}

impl<'f> Expected<'f> {
    /// # Panics
    /// Panics if a form isn't valid for ordinary names.
    fn of(forms: impl Iterator<Item = &'f Form>) -> Self {
        let (word, other) = ("ordinary", "another");
        let with_its_tree = |form: &'f Form| {
            let shape = clean_shape("file", &form.with(word, other)).unwrap_or_else(|error| {
                let Form { place, form, file } = form;
                panic!("`{form}` in {place} isn't valid for any name: {error}\n{file}")
            });
            (form, shape)
        };
        let mut expected = Self {
            forms: forms.map(with_its_tree).collect(),
            can_be_joined: false,
        };
        expected.can_be_joined = expected.holds_together(word, other);
        expected
    }

    /// Each form that has an error with `word` and `other` as its names, or another tree than
    /// with ordinary ones, and what's wrong.
    fn mistakes(&self, word: &str, other: &str) -> Vec<(&'f Form, String)> {
        if self.can_be_joined && self.holds_together(word, other) {
            return Vec::new();
        }
        let mistake = |(form, expected): &(&'f Form, TreeShape)| {
            let mistake = match clean_shape("file", &form.with(word, other)) {
                Ok(shape) if shape == *expected => return None,
                Ok(_) => "no error, but another tree than an ordinary name's".to_owned(),
                Err(error) => error,
            };
            Some((*form, mistake))
        };
        let mistakes: Vec<_> = self.forms.iter().filter_map(mistake).collect();
        assert!(
            !mistakes.is_empty() || !self.can_be_joined,
            "`{word}`, `{other}`: each form is read right alone, and not all in one file"
        );
        mistakes
    }

    /// Whether every form is right with `word` and `other` as its names, all read as one file:
    /// many times faster than reading each alone.
    fn holds_together(&self, word: &str, other: &str) -> bool {
        let (mut text, mut expected) = (String::new(), Vec::new());
        for (form, shape) in &self.forms {
            text.push_str(&form.with(word, other));
            // Each file's own root is left out: together they have one.
            expected.extend(&shape[1..]);
        }
        clean_shape("file", &text).is_ok_and(|shape| shape[1..] == expected)
    }
}

/// What each word of one form got wrong, over many of both.
#[derive(Default)]
struct Mistakes<'f> {
    /// Each place, form and mistake, with the words that make it.
    of: BTreeMap<(&'f str, &'f str, String), Vec<String>>,
}

impl<'f> Mistakes<'f> {
    fn add(&mut self, words: &str, mistakes: Vec<(&'f Form, String)>) {
        for (form, mistake) in mistakes {
            let of_form = self.of.entry((form.place, form.form.as_str(), mistake));
            of_form.or_default().push(words.to_owned());
        }
    }

    /// # Panics
    /// Panics with each mistake, the words that make it together.
    fn assert_none(&self) {
        let list: Vec<String> = self
            .of
            .iter()
            .map(|((place, form, mistake), words)| {
                let words = words.join(", ");
                format!("{words} as a name in `{form}`, in {place}: {mistake}")
            })
            .collect();
        assert!(
            list.is_empty(),
            "{} mistakes:\n{}",
            list.len(),
            list.join("\n")
        );
    }
}

/// A word goes through one in this many of a place's forms in a normal run: other ones than the next
/// word, and than in the next place.
const SHARES: usize = 4;

/// Each of `words` is an ordinary name in each of `forms`, the ones `is_a_keyword` says are
/// keywords there left out: its text has no error, and the tree an ordinary name gives.
///
/// # Panics
/// Panics with every word, form and place that breaks it, the words of one form together.
fn assert_ordinary_names(
    words: &[String],
    forms: &[Form],
    is_a_keyword: impl Fn(&str, &Form) -> bool,
) {
    let in_share = |share: usize| forms.iter().skip(share).step_by(SHARES);
    let shares: Vec<Expected<'_>> = (0..SHARES)
        .map(|share| Expected::of(in_share(share)))
        .collect();
    let place = forms.first().map_or(0, |form| form.place.len());
    let mut mistakes = Mistakes::default();
    for (at, word) in words.iter().enumerate() {
        let is_a_name = |form: &&Form| !is_a_keyword(word, form);
        for (share, expected) in shares.iter().enumerate() {
            if !is_long_run() && share != (at + place) % SHARES {
                continue;
            }
            let of_word = if in_share(share).all(|form| is_a_name(&form)) {
                expected.mistakes(word, word)
            } else {
                Expected::of(in_share(share).filter(is_a_name)).mistakes(word, word)
            };
            mistakes.add(word, of_word);
        }
    }
    mistakes.assert_none();
}
