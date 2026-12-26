//! The words between two values that Laros has an operator for, like `and` and `not in`, in the six places
//! where a row of the table is tested (`docs/errors.md`, How a message is tested). As names they're
//! correct. The signs are tested in `laros-db`, and their trees in
//! [`trees_of_signs_of_other_languages`](super::trees_of_signs_of_other_languages).

use laros_diagnostics::{NoteId, messages::S149};

use crate::{Diag, Entry, check, diag};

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

/// Their rows aren't in use yet, so these have the error of before.
#[test]
fn an_operator_of_another_language_as_a_word_is_one_error_in_six_places() {
    let written = |word: &'static str, right: &str| {
        let fix = NoteId::WriteInstead.with([right]);
        diag(S149 { word, fix }, 0..0, word).safe(right)
    };
    let told = |word: &'static str, fix| diag(S149 { word, fix }, 0..0, word);
    let words = [
        ("a and b", written("and", "&&")),
        ("a or b", written("or", "||")),
        ("a instanceof B", written("instanceof", "is")),
        ("a <> b", written("<>", "!=")),
        ("a ?: b", written("?:", "??")),
        ("a in b", told("in", NoteId::TestWhatHasIt.with(["b", "a"]))),
        (
            "a not in b",
            told("not in", NoteId::TestThatNoneHas.with(["b", "a"])),
        ),
        ("a as B", told("as", NoteId::NoCast.with(["as B"]))),
    ];
    for (entry, text) in PLACES {
        let start = text.find('§').expect("a place") + "a ".len();
        for (code, error) in &words {
            let input = text.replace('§', code);
            let at = start..start + error.text.len();
            let expected = Diag {
                at,
                ..error.clone()
            };
            assert_eq!(check(entry, &input).diags, [expected], "{input:?}");
        }
    }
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
