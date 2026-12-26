//! "A `@{ }` block holds constants and then its value" (Language specification → Markup → Inserting
//! values). So `<p>@{a := 1}</p>` and `<p>@{const a = 1}</p>`, which declare a name and insert
//! nothing, are one error, and so are those with a value behind them.

use laros_diagnostics::words::Place::{Between, Statement};
use laros_diagnostics::{
    Arg, NoteId,
    messages::{S031, S104},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag, of_word};

/// Texts with `§` for the code of an `@{ }`.
const INSERTIONS: [(Entry, &str); 5] = [
    (Entry::Content, "<p>@{§}</p>\n<b>c</b>\n"),
    (Entry::Content, "<p>a @{ § } b</p>\n<b>c</b>\n"),
    (Entry::Content, "<p title=@{§}>b</p>\n<b>c</b>\n"),
    (Entry::Content, "<p title=\"b @{§}\">b</p>\n<b>c</b>\n"),
    (
        Entry::File,
        "component A() {\n  <p>@{\n    §\n  }</p>\n  <b>c</b>\n}\nnumber n = 1\n",
    ),
];

/// The error at the `:=` in `written`, which starts at `start`: its row's, wherever it stands.
fn colon_equals(start: usize, written: &str) -> Diag {
    let from = start + at(written, ":=", 0).start;
    of_word(":=", Between, from..from + 2)
}

/// The row of each word says how a variable is made, alone in an `@{ }` or before its value.
#[test]
fn a_word_of_javascript_that_declares_a_name_in_an_insertion_is_the_one_error() {
    let mut wrong = Vec::new();
    let declarations = [
        "const a = 1",
        "const a = 1;",
        "const number a = 1",
        "const a: number = 1",
        "let a = 1",
        "var a = 1",
        "const a = 1; a",
        "const a = 1; number b = 2; a + b",
        "let a = 1; a",
        "var a = 1; a",
    ];
    for place in INSERTIONS {
        for written in declarations {
            let (word, _) = written.split_once(' ').expect("a word");
            wrong.extend(differs(place, written, "a", |start| {
                of_word(word, Statement, start..start + word.len())
            }));
        }
    }
    assert_none(&wrong, INSERTIONS.len() * declarations.len());
}

#[test]
fn a_declaration_with_its_type_after_its_name_alone_in_an_insertion_is_written_above_the_markup() {
    let mut wrong = Vec::new();
    let declarations = [
        ("a: number", " = 1", "number a = 1"),
        ("a: string", " = \"b\"", "string a = \"b\""),
    ];
    for place in INSERTIONS {
        for (typed, value, right) in declarations {
            wrong.extend(differs(place, &format!("{typed}{value}"), "a", |start| {
                diag(
                    S104 {
                        found: typed,
                        fix: NoteId::WriteAboveTheMarkup.with([Arg::from(right), Arg::from("a")]),
                    },
                    start..start + typed.len(),
                    typed,
                )
            }));
        }
    }
    assert_none(&wrong, INSERTIONS.len() * declarations.len());
}

/// The row of `:=` has no code of the reader's, so it says the same in each `@{ }`, alone or before a value.
#[test]
fn a_colon_equals_that_declares_a_name_in_an_insertion_is_the_error_of_its_sign() {
    let mut wrong = Vec::new();
    let declarations = ["a := 1", "a := true", "a := 1; a", "a := f(b); a"];
    for place in INSERTIONS {
        for written in declarations {
            wrong.extend(differs(place, written, "a", |start| {
                colon_equals(start, written)
            }));
        }
    }
    assert_none(&wrong, INSERTIONS.len() * declarations.len());
}

/// An assignment changes a variable, however its sign is written, so it has the error of `count +=
/// 1` there, over the whole of it.
#[test]
fn an_assignment_with_a_colon_equals_in_an_insertion_is_the_error_of_an_assignment() {
    let mut wrong = Vec::new();
    let assignments = ["a.b := 1", "l[0] := 1"];
    for place in INSERTIONS {
        for written in assignments {
            wrong.extend(differs(place, written, "a", |start| {
                diag(S031::Change {}, start..start + written.len(), written)
            }));
        }
    }
    assert_none(&wrong, INSERTIONS.len() * assignments.len());
}

#[test]
fn the_trees_of_declarations_of_other_languages_in_insertions() {
    let input = "<p>@{a := 1}</p>\n<p>@{const b = 1}</p>\n<p>@{const c = 1; c}</p>\n";
    assert_parse(
        "declarations_of_other_languages_in_insertions",
        Entry::Content,
        input,
        &[
            colon_equals(at(input, "a := 1", 0).start, "a := 1"),
            of_word("const", Statement, at(input, "const", 0)),
            of_word("const", Statement, at(input, "const", 1)),
        ],
    );
}
