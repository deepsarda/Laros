//! A word that starts a declaration is in three more lists: the keywords that a misspelling may mean, the
//! words that need a name, and the words that make an example of the design a whole file. Nothing else
//! notices that a new word is missing in one, so each test here asks for every word of [`DeclWord`].

use laros_base::FilePath;
use laros_diagnostics::{
    Message, NoSource,
    messages::{S020, S189},
};
use laros_docs::{Entry, choose_entry};

use super::DeclWord;
use crate::parse_file;

/// The words that no name of its own follows: the type an `impl` is for, a `session`'s record, or a block.
const NEEDS_NO_NAME: [&str; 5] = ["impl", "session", "config", "tokens", "messages"];

fn words() -> impl Iterator<Item = &'static str> {
    DeclWord::ALL.into_iter().map(|(word, _)| word)
}

/// The errors of a file with this text: the first line of each, and its help.
fn errors(text: &str) -> Vec<(String, String)> {
    let file = FilePath::new("a.lr").expect("a valid path");
    let parse = parse_file(&file, text);
    let messages = parse.errors().iter().map(|error| &error.message);
    messages
        .map(|message| (message.text(&parse), message.help(&parse)))
        .collect()
}

#[test]
fn every_word_that_starts_a_declaration_is_found_when_its_misspelled() {
    let is_found = |word: &str| {
        // `ocmponent`: two letters swapped, which is one edit however short the word is.
        let (first, second, rest) = (&word[..1], &word[1..2], &word[2..]);
        let wrong = format!("{second}{first}{rest}");
        let says = Message::from(S189 {
            found: &wrong,
            near: word,
        });
        let says = (says.text(&NoSource), says.help(&NoSource));
        // A name follows most of them, and braces the others.
        [" A\n", " { }\n"]
            .iter()
            .any(|after| errors(&format!("{wrong}{after}")).contains(&says))
    };
    let missing: Vec<&str> = words().filter(|word| !is_found(word)).collect();
    assert_eq!(missing, [""; 0], "add these to `KEYWORDS`");
}

#[test]
fn every_word_that_declares_a_name_asks_for_it_when_its_missing() {
    let asks = |word: &str| {
        let says = Message::from(S020::Name {
            kind: word,
            example: "",
        });
        let says = says.text(&NoSource);
        errors(&format!("{word}\n"))
            .iter()
            .any(|(text, _)| *text == says)
    };
    let needs_none: Vec<&str> = words().filter(|word| !asks(word)).collect();
    assert_eq!(needs_none, NEEDS_NO_NAME, "add the others to `DECLARED`");
}

#[test]
fn every_word_that_starts_a_declaration_makes_an_example_a_whole_file() {
    let missing: Vec<&str> = words()
        .filter(|word| choose_entry(&format!("{word} A\n")) != Entry::File)
        .collect();
    assert_eq!(missing, [""; 0], "add these to `FILE_WORDS` of laros-docs");
}
