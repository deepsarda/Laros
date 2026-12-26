//! The words that another language has for an operator, like `not`, `and` and `as`, in the six places where
//! a row of the table is tested (`docs/errors.md`, How a message is tested). As names they're
//! correct. The signs are tested in `laros-db`, and their trees in
//! [`trees_of_signs_of_other_languages`](super::trees_of_signs_of_other_languages).

use laros_diagnostics::words::Place::{self, Before, BehindIs, Between};

use crate::around::assert_none;
use crate::{Diag, Entry, check, of_word};

/// Texts with `§` where a value stands: at the start of a statement, as a lambda's body, inside an
/// expression, in a condition, in an `@{ }` and at the top of a file.
pub(super) const PLACES: [(Entry, &str); 6] = [
    (Entry::Body, "c()\n§\nz = 1\n"),
    (Entry::Body, "f(() => §, 1)\nz = 1\n"),
    (Entry::Body, "f(c, §, d)\nz = 1\n"),
    (Entry::Body, "if (§) { d() }\nz = 1\n"),
    (Entry::Content, "<p>@{§}</p>\n<i>z</i>\n"),
    (Entry::File, "number x = §\nrecord Below { string s }\n"),
];

/// Each word and what stands around it, with `«…»` around what its error marks.
const WORDS: [(Place, &str, &str); 20] = [
    (Before, "not", "«not» a"),
    (Before, "typeof", "«typeof» a"),
    (Before, "new", "«new» A(1)"),
    (Before, "new Map", "«new Map»()"),
    (Before, "new Set", "«new Set»(a)"),
    (Before, "async", "«async» () => a"),
    (Between, "and", "a «and» b"),
    (Between, "or", "a «or» b"),
    (Between, "instanceof", "a «instanceof» B"),
    (Between, "<>", "a «<>» b"),
    (Between, "?:", "a «?:» b"),
    (Between, "in", "a «in» b"),
    (Between, "not in", "a «not in» b"),
    (Between, "as", "a «as» B"),
    (Between, "satisfies", "a «satisfies» B"),
    (Between, "is not", "a «is not» B"),
    (Between, "is not", "a «is not» null"),
    (Between, "if", "a «if» b else c"),
    (BehindIs, "null", "a is «null»"),
    (BehindIs, "\"…\"", "a is «\"b\"»"),
];

/// The error of the row `word` at `marked`, which starts at `start`. The edit of `async` takes the space behind it
/// out too.
pub(super) fn row(place: Place, word: &str, start: usize, marked: &str) -> Diag {
    let end = start + marked.len();
    Diag {
        text: marked.to_owned(),
        over: (word == "async").then_some(start..end + 1),
        ..of_word(word, place, start..end)
    }
}

#[test]
fn an_operator_of_another_language_as_a_word_is_one_error_in_six_places() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for (place, word, code) in WORDS {
            let (before, rest) = code.split_once('«').expect("a word");
            let (marked, after) = rest.split_once('»').expect("its end");
            let start = text.find('§').expect("a place") + before.len();
            let input = text.replace('§', &format!("{before}{marked}{after}"));
            let expected = row(place, word, start, marked);
            let found = check(entry, &input).diags;
            if found != [expected] {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * WORDS.len());
}

/// "None of the words is a keyword, so a value or a function of yours may have the name", and a line
/// that is whole with it is a statement of its own.
#[test]
fn a_line_that_uses_one_of_the_words_as_a_name_is_a_statement_of_its_own() {
    for word in ["in", "not", "and", "or", "as", "instanceof"] {
        for line in ["§", "§ = 1", "§ += 1", "§(b)", "§.b()", "§[0] = 1", "§ - 1"] {
            let line = line.replace('§', word);
            let input = format!("x = a\n{line}\ny = 1\n");
            let checked = check(Entry::Body, &input);
            assert_eq!(checked.diags, [], "{input:?}");
            let lines: Vec<String> = checked
                .root()
                .children()
                .map(|statement| statement.text().to_string())
                .collect();
            assert_eq!(lines, ["x = a", &line, "y = 1"], "{input:?}");
        }
    }
}

/// On a line of its own a word is a name like any other, whatever the line below holds.
#[test]
fn a_word_alone_on_its_line_below_a_value_is_a_statement_of_its_own() {
    for word in ["in", "not", "and", "or", "as", "instanceof"] {
        let input = format!("x = a\n{word}\nb\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        let lines: Vec<String> = checked
            .root()
            .children()
            .map(|statement| statement.text().to_string())
            .collect();
        assert_eq!(lines, ["x = a", word, "b"], "{input:?}");
    }
}
