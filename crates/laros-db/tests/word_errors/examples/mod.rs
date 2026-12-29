//! "What it tells the reader to write is valid at that place" (`docs/errors.md`, What a message says). Each
//! piece of code that a row or a topic shows stands here in a file of the kind
//! that it belongs to, with the names around it that it uses, and there it has no error.
//!
//! Types aren't checked yet. Once they are, the same programs show that the examples fit their types too.

mod in_sentences;
mod of_rows;
mod programs;

use std::collections::BTreeSet;

use laros_diagnostics::words::{Place, Topic, WordRow, all};

use super::{File, Wrong, assert_all};
use in_sentences::{MORE_CODE, NO_PIECE_OF_A_PROGRAM};
use of_rows::EXAMPLES;
use programs::{
    ATTRIBUTE, ATTRIBUTE_OF_A_COMPONENT, ATTRIBUTE_OF_A_LINK, ATTRIBUTE_OF_AN_INPUT, BESIDE,
    CONFIG_FILE, FILE, IN_A_HANDLER, IN_A_TAG, SERVER_FILE, STORE_FILE, TYPE, VALUE,
};

/// Where code stands, with `§` for it.
type Around = File<'static>;

/// Where the example of `topic` belongs.
const fn around(topic: Topic) -> Around {
    match topic {
        Topic::Addresses
        | Topic::Comments
        | Topic::Dates
        | Topic::Formatting
        | Topic::Lambdas
        | Topic::Lists
        | Topic::Logging
        | Topic::Loops
        | Topic::Maps
        | Topic::Null
        | Topic::Numbers
        | Topic::Texts
        | Topic::Types
        | Topic::Values => ("lib/a.lr", "function void go() {\n§\n}\n"),
        Topic::Conditions | Topic::Match | Topic::OtherLanguages => {
            ("lib/a.lr", "function void go(number count) {\n§\n}\n")
        }
        Topic::Http => (
            "lib/a.server.lr",
            "function Result<string, HttpError> go() {\nreturn §\n}\n",
        ),
        Topic::Errors
        | Topic::Functions
        | Topic::Javascript
        | Topic::Json
        | Topic::Methods
        | Topic::Records
        | Topic::Unions
        | Topic::Waiting => FILE,
        Topic::Server => SERVER_FILE,
        Topic::Stores => STORE_FILE,
        Topic::Config => CONFIG_FILE,
        Topic::Tests => ("lib/a.test.lr", "§\n"),
        Topic::Pages => ("routes/about/page.lr", "§\n"),
        Topic::Components | Topic::Sharing => ("components/a.component.lr", "§\n"),
        Topic::Browser | Topic::Elements | Topic::Forms | Topic::State | Topic::Timers => (
            "components/a.component.lr",
            "component C() {\n§\n<p>a</p>\n}\n",
        ),
        Topic::Attributes | Topic::Effects | Topic::Markup => (
            "components/a.component.lr",
            "component C(string title, number count, () => void save) {\n§\n<p>a</p>\n}\n",
        ),
    }
}

/// What a reader would write for the `…` of `code`.
fn filled(code: &str) -> String {
    let instead = if code.starts_with("store ") {
        "mut string name = \"a\""
    } else if code.starts_with("interface ") {
        "function number area()"
    } else if code.starts_with("impl ") {
        "function string label() { return self.name }"
    } else if code.starts_with("component ") || code.starts_with('@') && code.contains(" (") {
        "<p>a</p>"
    } else if code.starts_with("function T? ") {
        "return items.first"
    } else if code.starts_with("function number ") {
        "return 1"
    } else if code.contains(" function Response ") {
        "return Response(200)"
    } else if code.starts_with("test ") {
        "assert 1 + 1 == 2"
    } else {
        "log.info(\"a\")"
    };
    code.replace('…', instead)
}

/// The program that `code` makes in its place.
fn program((path, text): Around, code: &str) -> (&'static str, String) {
    (path, text.replace('§', &filled(code)))
}

/// Notes what's wrong with `code` in its place, with the other files beside it.
fn check(wrong: &mut Wrong, around: Around, code: &str) {
    let (path, text) = program(around, code);
    let beside = BESIDE.into_iter().filter(|(other, _)| *other != path);
    let files: Vec<File<'_>> = [(path, &text[..])].into_iter().chain(beside).collect();
    wrong.check_correct(&files);
}

/// The code of `list`, without the program around it.
fn code_of(list: &'static [(Around, &[&str])]) -> impl Iterator<Item = &'static str> {
    list.iter().flat_map(|(_, codes)| *codes).copied()
}

/// The sentences of a row for its first word: what's wrong, and each line of the help.
fn sentences(row: &WordRow) -> Vec<String> {
    let said = [&row.wrong].into_iter().chain(row.help);
    said.map(|text| text.replace("«word»", row.words[0]))
        .collect()
}

/// What stands in backticks in `text`.
fn in_backticks(text: &str) -> impl Iterator<Item = &str> {
    text.split('`').skip(1).step_by(2)
}

/// Each code behind "for example:".
fn examples_in(text: &str) -> impl Iterator<Item = &str> {
    text.split("for example: `").skip(1).map(|rest| {
        let (code, _) = rest.split_once('`').expect("the end of an example");
        code
    })
}

/// A row whose example isn't on the list, and one on the list that no row has, are named here: each new
/// example needs its place.
#[test]
fn every_example_of_a_row_has_a_place() {
    let said: Vec<String> = all().flat_map(|(_, row)| sentences(row)).collect();
    let of_rows: BTreeSet<&str> = said.iter().flat_map(|text| examples_in(text)).collect();
    let listed: Vec<&str> = code_of(EXAMPLES).collect();
    let placed: BTreeSet<&str> = listed.iter().copied().collect();
    assert_eq!(listed.len(), placed.len(), "an example stands here twice");
    let not_in_both: Vec<_> = of_rows.symmetric_difference(&placed).collect();
    assert_eq!(not_in_both, [&""; 0]);
}

#[test]
fn every_example_of_a_row_is_correct_in_its_place() {
    assert_all(|wrong| {
        for &(around, codes) in EXAMPLES {
            for code in codes {
                check(wrong, around, code);
            }
        }
    });
}

/// "An exact replacement is "Write `else if` instead."": for a name or a type, that's what goes in its
/// place.
#[test]
fn what_a_row_says_to_write_instead_of_a_name_or_a_type_is_correct_there() {
    let mut tried = 0;
    assert_all(|wrong| {
        for (_, row) in all() {
            for word in row.words {
                for line in row.help {
                    let line = line.replace("«word»", word);
                    let Some((said, _)) = line.split_once("` instead") else {
                        continue;
                    };
                    let (before, code) = said.rsplit_once('`').expect("the start of the code");
                    // "Use `expose` with `requires` instead" is about a way, and not about a name.
                    if !before.to_lowercase().ends_with("write ") {
                        continue;
                    }
                    let (around, code) = if row.place == Place::Type {
                        (TYPE, code.to_owned())
                    } else if row.place != Place::Name {
                        continue;
                    } else if code.starts_with("dom.") {
                        (IN_A_HANDLER, format!("log.info(\"a\", v: {code})"))
                    } else {
                        (VALUE, code.to_owned())
                    };
                    tried += 1;
                    check(wrong, around, &code);
                }
            }
        }
    });
    assert!(tried > 80, "{tried} words have something to write instead");
}

/// Whether `code` has `piece` in it, and not only as a part of a longer name. A tag may have attributes.
fn has_piece(code: &str, piece: &str) -> bool {
    let is_tag = piece.starts_with('<') && piece.ends_with('>') && !piece.contains(' ');
    let piece = if is_tag {
        &piece[..piece.len() - 1]
    } else {
        piece
    };
    // A unit stands right behind its number: `40pct`.
    let is_letter = |c: Option<char>| c.is_some_and(|c| c.is_alphabetic() || c == '_');
    let goes_on = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    code.match_indices(piece).any(|(at, _)| {
        let (before, after) = (&code[..at], &code[at + piece.len()..]);
        let joined_before =
            is_letter(before.chars().next_back()) && is_letter(piece.chars().next());
        let joined_after = goes_on(piece.chars().next_back()) && goes_on(after.chars().next());
        !joined_before && !joined_after
    })
}

/// A name that a sentence mentions, like `ignoreCase: true`, is as much advice as an example is.
#[test]
fn all_code_in_the_sentences_of_a_row_stands_in_a_correct_program() {
    let correct: Vec<&str> = code_of(EXAMPLES)
        .chain(Topic::ALL.iter().map(|topic| topic.example()))
        .collect();
    let mut unknown = BTreeSet::new();
    let mut needed = BTreeSet::new();
    for (_, row) in all() {
        for text in sentences(row) {
            for piece in in_backticks(&text) {
                // What the reader wrote: the `memo` of "without `memo` around it".
                let is_theirs = row.words.contains(&piece);
                if is_theirs || correct.iter().any(|code| has_piece(code, piece)) {
                    continue;
                }
                match code_of(MORE_CODE).find(|code| has_piece(code, piece)) {
                    Some(code) => {
                        needed.insert(code);
                    }
                    None => {
                        unknown.insert(piece.to_owned());
                    }
                }
            }
        }
    }
    let unknown: BTreeSet<&str> = unknown.iter().map(String::as_str).collect();
    assert_eq!(unknown, BTreeSet::from(NO_PIECE_OF_A_PROGRAM));
    let not_needed: Vec<&str> = code_of(MORE_CODE)
        .filter(|code| !needed.contains(code))
        .collect();
    assert_eq!(not_needed, [""; 0]);
}

#[test]
fn the_other_code_for_the_sentences_is_correct() {
    assert_all(|wrong| {
        for &(around, codes) in MORE_CODE {
            for code in codes {
                check(wrong, around, code);
            }
        }
    });
}

/// `laros explain` prints it below the explanation, whole, so that people can copy it.
#[test]
fn every_example_of_a_topic_is_correct_in_its_place() {
    assert_all(|wrong| {
        for &topic in Topic::ALL {
            check(wrong, around(topic), topic.example());
        }
    });
}

/// The programs tell when code in them is wrong. Otherwise nothing here would show anything.
#[test]
fn a_wrong_example_has_an_error_in_every_program() {
    let attributes = [
        ATTRIBUTE,
        ATTRIBUTE_OF_A_COMPONENT,
        ATTRIBUTE_OF_A_LINK,
        ATTRIBUTE_OF_AN_INPUT,
    ];
    let topics = Topic::ALL.iter().map(|&topic| around(topic));
    let rows = EXAMPLES.iter().chain(MORE_CODE).map(|&(around, _)| around);
    for around in topics.chain(rows) {
        for code in ["wrong1", "wrong1(wrong2)", "Wrong1 wrong2 = wrong3"] {
            // By itself, it would be a text of the page, or an attribute.
            let code = if around == IN_A_TAG {
                format!("@{{{code}}}")
            } else if attributes.contains(&around) {
                format!("title=@{{{code}}}")
            } else {
                code.to_owned()
            };
            let (path, text) = program(around, &code);
            let found = super::errors_of(&[(path, &text)]);
            assert!(!found.is_empty(), "{path}: {text}");
        }
    }
}
