//! "A `@{ }` block holds constants and then its value" (Language specification → Markup → Inserting
//! values). So `<p>@{a := 1}</p>` and `<p>@{const a = 1}</p>`, which declare a name and insert
//! nothing, are one error whose advice has both: the declaration above the markup, and the name in
//! the braces. With a value after it a constant may stay, and what changes goes above, since "code
//! inside markup can't change variables".

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S031, S104, S149, S156},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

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

/// The error at `sign` in `written`, which starts at `start`.
fn no_such(start: usize, sign: &str, written: &str, fix: &Arg) -> Diag {
    let (word, fix) = (sign, fix.clone());
    let message = if sign == ":=" {
        Message::from(S149 { word, fix })
    } else {
        Message::from(S156 { word, fix })
    };
    let from = start + at(written, sign, 0).start;
    diag(message, from..from + sign.len(), sign)
}

/// The advice to write `declaration`, which declares `name`, above the markup.
fn above(declaration: &str, name: &str) -> Arg {
    NoteId::WriteAboveTheMarkup.with([declaration, name])
}

/// The advice to write a type, as in `declaration`.
fn with_a_type(declaration: &str) -> Arg {
    NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from(declaration)])
}

/// Asserts that each of `forms`, a sign, a text with it and the advice, is one error in each `@{ }`,
/// and that what's around it reads as it does around a value.
#[track_caller]
fn assert_one_error_in_each_insertion(forms: &[(&str, &str, Arg)]) {
    let mut wrong = Vec::new();
    for place in INSERTIONS {
        for (sign, written, fix) in forms {
            wrong.extend(differs(place, written, "a", |start| {
                no_such(start, sign, written, fix)
            }));
        }
    }
    assert_none(&wrong, INSERTIONS.len() * forms.len());
}

#[test]
fn a_declaration_alone_in_an_insertion_is_one_error_that_writes_it_above_the_markup() {
    let number = || above("number a = 1", "a");
    let changing = || above("mut number a = 1", "a");
    assert_one_error_in_each_insertion(&[
        (":=", "a := 1", number()),
        (":=", "a := true", above("boolean a = true", "a")),
        ("const", "const a = 1", number()),
        ("const", "const a = 1;", number()),
        ("const", "const number a = 1", number()),
        ("const", "const a: number = 1", number()),
        ("let", "let a = 1", changing()),
        ("var", "var a = 1", changing()),
    ]);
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

#[test]
fn a_constant_before_an_insertions_value_stays_there() {
    assert_one_error_in_each_insertion(&[
        (":=", "a := 1; a", NoteId::WriteType.with(["number a = 1"])),
        ("const", "const a = 1; a", with_a_type("number a = 1")),
        (
            "const",
            "const a = 1; number b = 2; a + b",
            with_a_type("number a = 1"),
        ),
    ]);
}

#[test]
fn what_changes_before_an_insertions_value_goes_above_the_markup() {
    assert_one_error_in_each_insertion(&[
        ("let", "let a = 1; a", above("mut number a = 1", "a")),
        ("var", "var a = 1; a", above("mut number a = 1", "a")),
    ]);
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
                diag(
                    S031 { found: written },
                    start..start + written.len(),
                    written,
                )
            }));
        }
    }
    assert_none(&wrong, INSERTIONS.len() * assignments.len());
}

#[test]
fn the_trees_of_declarations_of_other_languages_in_insertions() {
    let input = "<p>@{a := 1}</p>\n<p>@{const b = 1}</p>\n<p>@{const c = 1; c}</p>\n";
    let error = |sign, written, fix| no_such(at(input, written, 0).start, sign, written, &fix);
    assert_parse(
        "declarations_of_other_languages_in_insertions",
        Entry::Content,
        input,
        &[
            error(":=", "a := 1", above("number a = 1", "a")),
            error("const", "const b = 1", above("number b = 1", "b")),
            error("const", "const c = 1", with_a_type("number c = 1")),
        ],
    );
}
