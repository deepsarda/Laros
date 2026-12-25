//! JavaScript's `u?.[0]` and `onDone?.()`. In Laros a name stands behind `?.`: "`a?.b` reads `b` only
//! when `a` isn't `null`" (Language specification → Expressions → Member access and indexing). So before
//! a `[` or a `(` it's one error, which says to test the value, and to index or call it as it is.

use laros_diagnostics::Code;

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `?.` between `value`, which starts at `start`, and the index or the arguments
/// `behind` it, with their brackets.
/// The error at the `?.` between `value` and the index or the call `behind` it.
fn no_optional(start: usize, value: &str, behind: &str) -> Diag {
    let at = start + value.len();
    diag(
        Code::S149,
        at..at + "?.".len(),
        "?.",
        &format!("Laros has no `?.{}`", &behind[..1]),
        &format!("Test it first, like `if ({value} != null)`, and write `{value}{behind}`."),
    )
}

/// What's indexed, the index, and what's written after it.
const INDEXES: [(&str, &str, &str); 7] = [
    ("u", "[0]", ""),
    ("u.v", "[0]", ""),
    ("u", "[i + 1]", ""),
    ("u", "[\"a\"]", ""),
    ("u", "[0]", ".name"),
    ("u", "[0]", "?.name"),
    ("u", "[0]", " ?? b"),
];

/// What's called, its arguments, and what's written after them.
const CALLS: [(&str, &str, &str); 8] = [
    ("onDone", "()", ""),
    ("onDone", "(a)", ""),
    ("onDone", "(a, b: 1)", ""),
    ("onDone", "(\"a\", [1, 2])", ""),
    ("onDone", "(f(a))", ""),
    ("u.onDone", "()", ""),
    ("onDone", "(a)", ".b"),
    ("onDone", "()", " ?? b"),
];

/// Asserts that each of `forms` is its one error in each of `places`, and that what stands around it
/// reads as it does around the same without its `?.`.
#[track_caller]
fn assert_one_error_each(places: &[(Entry, &str)], forms: &[(&str, &str, &str)]) {
    let mut wrong = Vec::new();
    for &place in places {
        for &(value, behind, after) in forms {
            let written = format!("{value}?.{behind}{after}");
            let right = format!("{value}{behind}{after}");
            wrong.extend(differs(place, &written, &right, |start| {
                no_optional(start, value, behind)
            }));
        }
    }
    assert_none(&wrong, places.len() * forms.len());
}

#[test]
fn an_optional_index_is_one_error_in_every_place_of_a_value() {
    assert_one_error_each(&PLACES, &INDEXES);
}

#[test]
fn an_optional_call_is_one_error_that_keeps_its_arguments_in_every_place_of_a_value() {
    assert_one_error_each(&PLACES, &CALLS);
}

/// Where a call like that stands most: in a component's handler.
#[test]
fn an_optional_call_is_one_error_in_a_handler() {
    let places = [
        (Entry::Content, "<b on:click=@{() => §}>x</b>\n<i>z</i>\n"),
        (
            Entry::Content,
            "<b on:click=@{() => { § }}>x</b>\n<i>z</i>\n",
        ),
        (
            Entry::File,
            "component C() {\n  <b on:click=@{(ClickEvent e) => { a(); §; b() }}>x</b>\n}\nrecord Below { string s }\n",
        ),
    ];
    assert_one_error_each(&places, &CALLS);
}

#[test]
fn the_tree_of_optional_indexes_and_calls() {
    let input = concat!(
        "x = a?.[0]\n",
        "g(b.c?.[i + 1], d)\n",
        "if (e?.[0] == null) { g() }\n",
        "x = [h?.[\"k\"], 1]\n",
        "x = l?.[0]?.m\n",
        "onDone?.()\n",
        "u.onSave?.(a, b: 1)\n",
        "x = pick?.(a).b\n",
        "y = 2\n",
    );
    let error = |value: &str, behind: &str| {
        let start = at(input, &format!("{value}?.{behind}"), 0).start;
        no_optional(start, value, behind)
    };
    assert_parse(
        "optional_indexes_and_calls",
        Entry::Body,
        input,
        &[
            error("a", "[0]"),
            error("b.c", "[i + 1]"),
            error("e", "[0]"),
            error("h", "[\"k\"]"),
            error("l", "[0]"),
            error("onDone", "()"),
            error("u.onSave", "(a, b: 1)"),
            error("pick", "(a)"),
        ],
    );
}

#[test]
fn the_tree_of_optional_indexes_and_calls_in_markups_code() {
    let input = concat!(
        "<p class=@{a?.[0]}\n",
        "  title=\"b?.[0] @{c?.[0]}\">\n",
        "  @{d.e?.[0]} f?.[0] g?.()</p>\n",
        "<b on:click=@{() => onDone?.(h)}>x</b>\n",
    );
    let error = |value: &str, behind: &str, written: &str| {
        no_optional(at(input, written, 0).start, value, behind)
    };
    assert_parse(
        "optional_indexes_and_calls_in_markup",
        Entry::Content,
        input,
        &[
            error("a", "[0]", "a?.[0]}"),
            error("c", "[0]", "c?.[0]}"),
            error("d.e", "[0]", "d.e?.[0]"),
            error("onDone", "(h)", "onDone?.(h)"),
        ],
    );
}

/// "Only a name or a field path narrows. A call or an index, like `list[0]`, never does: bind the
/// result to a name first" (Expressions → is, rule 5). So a test of one of these is no advice, since
/// what's behind it would still be an error.
#[test]
fn an_optional_index_or_call_of_what_no_test_narrows_is_told_to_name_it_first() {
    let mut wrong = Vec::new();
    let values = ["u?.v", "f(a)", "u[1]", "u.f().v"];
    for place in PLACES {
        for value in values {
            for behind in ["[0]", "(a)"] {
                let written = format!("{value}?.{behind}");
                let right = format!("value{behind}");
                wrong.extend(differs(place, &written, &right, |start| Diag {
                    fix: format!(
                        "Give it a name first, like `value`, test that, and write `{right}`."
                    ),
                    ..no_optional(start, value, behind)
                }));
            }
        }
    }
    assert_none(&wrong, 2 * PLACES.len() * values.len());
}

/// "A target can't step through a nullable, so it has no `?.`: test the value first" (Statements →
/// Assignment, rule 6). That's the one error, and what it says to write is the index.
#[test]
fn an_optional_index_that_is_assigned_to_is_one_error() {
    assert_one_error_each(
        &[
            (Entry::Body, "§ = 1\nz = 1\n"),
            (Entry::Body, "§ += 1\nz = 1\n"),
            (Entry::Body, "g(() => { § = 1 })\nz = 1\n"),
        ],
        &[("u", "[0]", ""), ("u.v", "[0]", ""), ("u", "[0]", ".name")],
    );
}

/// `?.` before a name, a `?` that passes an error up with an index behind it, and `??` before a list
/// or a parenthesis.
#[test]
fn an_optional_member_and_an_index_after_a_question_mark_are_no_error() {
    let input = concat!(
        "x = u?.v\n",
        "x = u?.v?.w\n",
        "x = u?.v[0]\n",
        "x = u?.f(1)\n",
        "x = u[0]?.v\n",
        "x = u ?? [0]\n",
        "x = u ?? (a)\n",
        "x = load()?\n",
        "x = load()?.v\n",
        "x = load()?[0]\n",
        "if (u != null) { x = u[0] }\n",
        "if (onDone != null) { onDone() }\n",
        "x = \"u?.[0] onDone?.()\"\n",
        "<p title=\"u?.[0]\">u?.[0] onDone?.()</p>\n",
    );
    let checked = assert_parse("optional_members_and_indexes", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 14);
}
