//! JavaScript drops a list's repeats by way of a set: `[...new Set(a)]`, or `Array.from(new Set(a))`.
//! It's one habit with one form in Laros, "`List<T> distinct()` | Drops repeats, keeping the first |
//! Replaces `[...new Set(a)]`" (API reference → 1.4 `List<T>`). So it's one error over the code that
//! the form stands for, and neither the `...`, the `Array` nor the `new` is another.

use laros_diagnostics::messages::S149;

use super::{Call, Write, no_new};
use crate::around::{assert_none, differs};
use crate::expressions::operators_of_other_languages_in_every_place::PLACES;
use crate::{Diag, Entry, assert_parse, diag};

/// `S149` over `list`, which starts at byte `start`, with the code that makes the same list.
fn no_such_list(start: usize, list: &str, laros: &str) -> Diag {
    diag(
        S149 {
            word: list,
            fix: Write(laros).fix(),
        },
        start..start + list.len(),
        list,
    )
}

/// Asserts that each of `rows`, a list in JavaScript and in Laros with what goes on after both, is
/// one error over the list.
#[track_caller]
fn assert_one_error_each(name: &str, rows: &[(&str, &str, &str)]) {
    let mut input = String::new();
    let mut expected = Vec::new();
    for (list, after, laros) in rows {
        input.push_str("a = ");
        expected.push(no_such_list(input.len(), list, laros));
        input.push_str(&format!("{list}{after}\n"));
    }
    let checked = assert_parse(name, Entry::Body, &input, &expected);
    assert_eq!(checked.root().children().count(), rows.len());
}

#[test]
fn a_list_made_of_a_new_set_is_one_error_that_writes_distinct() {
    assert_one_error_each(
        "lists_made_of_a_new_set",
        &[
            ("[...new Set(xs)]", "", "xs.distinct()"),
            ("Array.from(new Set(xs))", "", "xs.distinct()"),
            ("[...new Set<string>(xs)]", "", "xs.distinct()"),
            ("Array.from(new Set<string>(xs))", "", "xs.distinct()"),
            ("[ ...new Set(xs), ]", "", "xs.distinct()"),
            ("[...new Set(xs.map(f))]", ".length", "xs.map(f).distinct()"),
            (
                "Array.from(new Set(user.tags))",
                ".sorted()",
                "user.tags.distinct()",
            ),
            ("[...new Set([a, b])]", "", "[a, b].distinct()"),
            ("[...new Set()]", "", "[]"),
        ],
    );
}

/// `b ?? c.distinct()` would drop the repeats of `c` alone.
#[test]
fn a_list_that_binds_less_tightly_than_a_member_is_in_parentheses_in_the_advice() {
    assert_one_error_each(
        "lists_made_of_a_new_set_of_an_operator",
        &[
            ("[...new Set(b ?? c)]", "", "(b ?? c).distinct()"),
            (
                "Array.from(new Set(if (b) c else d))",
                "",
                "(if (b) c else d).distinct()",
            ),
        ],
    );
}

#[test]
fn a_list_made_of_a_new_set_is_that_one_error_in_every_place_of_a_value() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for place in PLACES {
        for list in ["[...new Set(xs)]", "Array.from(new Set(xs))"] {
            all += 1;
            wrong.extend(differs(place, list, "xs.distinct()", |start| {
                no_such_list(start, list, "xs.distinct()")
            }));
        }
    }
    assert_none(&wrong, all);
}

/// A function that changes each item is no part of the habit, so the advice is the set's alone.
#[test]
fn a_new_set_beside_another_argument_is_a_set() {
    let input = "a = Array.from(new Set(xs), f)\n";
    assert_parse(
        "new_set_beside_another_argument",
        Entry::Body,
        input,
        &[no_new(input, 0, Write("Set.from(xs)"))],
    );
}

/// Rule 2 of Replaced JavaScript built-ins: a `Set` or an `Array` of the file's own may do anything.
#[test]
fn a_set_or_an_array_of_the_files_own_drops_no_repeats() {
    for (name, class, advice) in [
        ("own_set_in_array_from", "Set", Call("Set(xs)")),
        ("new_set_in_an_own_array", "Array", Write("Set.from(xs)")),
    ] {
        let input = format!(
            "import {{ {class} }} from \"./bags\"\nfunction void f() {{\n  a = Array.from(new Set(xs))\n}}\n"
        );
        assert_parse(name, Entry::File, &input, &[no_new(&input, 0, advice)]);
    }
}
