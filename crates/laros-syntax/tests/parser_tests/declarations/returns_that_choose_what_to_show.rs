//! A `return` in a body of markup that chooses what to show, as React writes it. "`return done ?
//! <p>…</p> : <b>…</b>` is one error too, with the `if` that says the same" (Language specification →
//! Declarations → Components, pages and layouts, rule 8). A side that's `null` shows nothing, so the
//! `if` has the other side alone, and its test is turned round where the first one is `null`. An
//! advice that says the opposite of the code is worse than none, so each is written out here.

use super::returns_in_a_body_of_markup::{BODIES, NOTHING, no_return};
use super::what_a_choice_shows::assert_shows_the_same;
use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at};

/// What stands after a `return`, and the `if` that shows the same.
type Choice<'a> = (&'a str, &'a str);

/// The advice in the body of a `for`, where the word stopped the loop at its first item (rule 8).
const IN_A_LOOP: &str = "Remove `return`: without it, every item shows. To show only one, find it \
                         first, like items.find(…).";

/// Asserts that a `return` of each of `choices` is one error that writes its `if`, in each of `files`,
/// and in the first of them however the `return` is laid out. The `if` parses there with no error, and
/// [shows what the choice does](assert_shows_the_same).
#[track_caller]
pub(super) fn assert_writes_the_if(files: &[(&str, &str)], choices: &[Choice<'_>]) {
    assert_writes_the_if_and(files, choices, "");
}

/// [`assert_writes_the_if`], where `more` stands behind the `if` in each advice.
#[track_caller]
pub(super) fn assert_writes_the_if_and(files: &[(&str, &str)], choices: &[Choice<'_>], more: &str) {
    let layouts: [fn(&str) -> String; 4] = [
        |choice| format!("return {choice}"),
        |choice| format!("return {choice};"),
        |choice| format!("return ({choice})"),
        |choice| format!("return (\n    {choice}\n  );"),
    ];
    for (choice, meant) in choices {
        assert_shows_the_same(choice, meant);
    }
    let mut wrong = Vec::new();
    for (nth, (whose, file)) in files.iter().enumerate() {
        let layouts = if nth == 0 {
            &layouts[..]
        } else {
            &layouts[..1]
        };
        for (choice, meant) in choices {
            let fix = if file.contains("for (") {
                IN_A_LOOP.to_owned()
            } else {
                format!("Write {meant}.{more}")
            };
            for layout in layouts {
                let written = layout(choice);
                wrong.extend(differs((Entry::File, file), &written, meant, |start| {
                    no_return(start, whose, &fix)
                }));
            }
        }
    }
    let all = (files.len() + layouts.len() - 1) * choices.len();
    assert_none(&wrong, all);
}

/// The bodies with no loop around the `return`.
pub(super) fn bodies_without_a_for() -> Vec<(&'static str, &'static str)> {
    let mut bodies = BODIES.to_vec();
    bodies.retain(|(_, file)| !file.contains("for ("));
    bodies
}

#[test]
fn a_choice_whose_second_side_is_null_writes_the_if_with_its_test_as_it_is() {
    assert_writes_the_if(
        &BODIES,
        &[
            ("a ? <p>x</p> : null", "if (a) { <p>x</p> }"),
            ("!a ? <p>x</p> : null", "if (!a) { <p>x</p> }"),
            ("n == 0 ? <p>x</p> : null", "if (n == 0) { <p>x</p> }"),
            ("n > 0 ? <p>x</p> : null", "if (n > 0) { <p>x</p> }"),
            ("a && b ? <p>x</p> : null", "if (a && b) { <p>x</p> }"),
            (
                "a is Admin ? <p>x</p> : null",
                "if (a is Admin) { <p>x</p> }",
            ),
        ],
    );
}

#[test]
fn a_choice_between_two_markups_writes_both_sides_whatever_the_test() {
    assert_writes_the_if(
        &BODIES,
        &[
            (
                "a && b ? <p>x</p> : <b>y</b>",
                "if (a && b) { <p>x</p> } else { <b>y</b> }",
            ),
            (
                "!a ? <p>x</p> : <b>y</b>",
                "if (!a) { <p>x</p> } else { <b>y</b> }",
            ),
            (
                "n > 0 ? <p>x</p> : <b>y</b>",
                "if (n > 0) { <p>x</p> } else { <b>y</b> }",
            ),
            (
                "a is Admin ? <p>x</p> : <b>y</b>",
                "if (a is Admin) { <p>x</p> } else { <b>y</b> }",
            ),
            (
                "f(1) ? <p>x</p> : <b>y</b>",
                "if (f(1)) { <p>x</p> } else { <b>y</b> }",
            ),
            ("f(1) ? <p>x</p> : null", "if (f(1)) { <p>x</p> }"),
        ],
    );
}

#[test]
fn a_choice_whose_first_side_is_null_writes_the_if_with_its_test_turned_round() {
    assert_writes_the_if(
        &BODIES,
        &[
            // A value on its own.
            ("a ? null : <p>x</p>", "if (!a) { <p>x</p> }"),
            ("a.b ? null : <p>x</p>", "if (!a.b) { <p>x</p> }"),
            ("f(1) ? null : <p>x</p>", "if (!f(1)) { <p>x</p> }"),
            ("(a) ? null : <p>x</p>", "if (!a) { <p>x</p> }"),
            // What's turned round already.
            ("!a ? null : <p>x</p>", "if (a) { <p>x</p> }"),
            ("!(a && b) ? null : <p>x</p>", "if (a && b) { <p>x</p> }"),
            ("!(n > 0) ? null : <p>x</p>", "if (n > 0) { <p>x</p> }"),
            // The two comparisons that are each other's opposite.
            ("n == 0 ? null : <p>x</p>", "if (n != 0) { <p>x</p> }"),
            ("n != 0 ? null : <p>x</p>", "if (n == 0) { <p>x</p> }"),
            (
                "n + 1 == m ? null : <p>x</p>",
                "if (n + 1 != m) { <p>x</p> }",
            ),
            ("a == null ? null : <p>x</p>", "if (a != null) { <p>x</p> }"),
            // An ordering keeps its operator: a `NaN` is neither above 0 nor at most 0.
            ("n > 0 ? null : <p>x</p>", "if (!(n > 0)) { <p>x</p> }"),
            ("n < 0 ? null : <p>x</p>", "if (!(n < 0)) { <p>x</p> }"),
            ("n >= 0 ? null : <p>x</p>", "if (!(n >= 0)) { <p>x</p> }"),
            ("n <= 0 ? null : <p>x</p>", "if (!(n <= 0)) { <p>x</p> }"),
            // "`x is not Admin` is `!(x is Admin)`" (Expressions → is, rule 1).
            (
                "a is Admin ? null : <p>x</p>",
                "if (!(a is Admin)) { <p>x</p> }",
            ),
            (
                "!(a is Admin) ? null : <p>x</p>",
                "if (a is Admin) { <p>x</p> }",
            ),
        ],
    );
}

/// A `!` before the first of several tests, or a turned comparison in one of them, would leave the
/// others as they were.
#[test]
fn a_test_of_several_parts_is_turned_round_as_a_whole() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            ("a && b ? null : <p>x</p>", "if (!(a && b)) { <p>x</p> }"),
            ("a || b ? null : <p>x</p>", "if (!(a || b)) { <p>x</p> }"),
            ("(a && b) ? null : <p>x</p>", "if (!(a && b)) { <p>x</p> }"),
            ("!a && b ? null : <p>x</p>", "if (!(!a && b)) { <p>x</p> }"),
            (
                "a && n == 1 ? null : <p>x</p>",
                "if (!(a && n == 1)) { <p>x</p> }",
            ),
            (
                "n == 1 || n == 2 ? null : <p>x</p>",
                "if (!(n == 1 || n == 2)) { <p>x</p> }",
            ),
            // An operator in a string compares nothing.
            (
                "s == \"a != b\" ? null : <p>x</p>",
                "if (!(s == \"a != b\")) { <p>x</p> }",
            ),
        ],
    );
}

#[test]
fn a_chain_of_choices_writes_one_if_after_another() {
    assert_writes_the_if(
        &BODIES,
        &[
            (
                "a ? <p>x</p> : n == 1 ? <p>y</p> : <b>z</b>",
                "if (a) { <p>x</p> } else if (n == 1) { <p>y</p> } else { <b>z</b> }",
            ),
            (
                "a ? <p>x</p> : b ? <p>y</p> : n > 1 ? <b>z</b> : <i>w</i>",
                "if (a) { <p>x</p> } else if (b) { <p>y</p> } else if (n > 1) { <b>z</b> } else { <i>w</i> }",
            ),
            (
                "a ? <p>x</p> : (n == 1 ? <p>y</p> : <b>z</b>)",
                "if (a) { <p>x</p> } else if (n == 1) { <p>y</p> } else { <b>z</b> }",
            ),
            // One in the first side stands in its block.
            (
                "a ? (n == 1 ? <p>x</p> : <p>y</p>) : <b>z</b>",
                "if (a) { if (n == 1) { <p>x</p> } else { <p>y</p> } } else { <b>z</b> }",
            ),
        ],
    );
}

/// A message stays short: what's left of a longer chain is a `…`.
#[test]
fn a_chain_of_more_than_three_choices_writes_three_ifs_and_leaves_out_the_rest() {
    let file = "component Card(boolean a) {\n  §\n}\nnumber n = 1\n";
    let choice = "a ? <p>x</p> : b ? <p>y</p> : c ? <b>z</b> : d ? <i>w</i> : <i>v</i>";
    let three = "if (a) { <p>x</p> } else if (b) { <p>y</p> } else if (c) { <b>z</b> }";
    let whole = format!("{three} else if (d) {{ <i>w</i> }} else {{ <i>v</i> }}");
    let fix = format!("Write {three} else {{ … }}.");
    let written = format!("return {choice}");
    assert_shows_the_same(choice, &whole);
    let wrong = differs((Entry::File, file), &written, &whole, |start| {
        no_return(start, "a component", &fix)
    });
    assert_eq!(wrong, None);
}

#[test]
fn a_chain_with_a_null_in_it_writes_nothing_for_that_side() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            (
                "a ? <p>x</p> : n == 1 ? <p>y</p> : null",
                "if (a) { <p>x</p> } else if (n == 1) { <p>y</p> }",
            ),
            (
                "a ? <p>x</p> : n == 1 ? null : <b>z</b>",
                "if (a) { <p>x</p> } else if (n != 1) { <b>z</b> }",
            ),
            (
                "a ? null : n == 1 ? <p>y</p> : <b>z</b>",
                "if (!a) { if (n == 1) { <p>y</p> } else { <b>z</b> } }",
            ),
            (
                "a ? null : b ? null : <b>z</b>",
                "if (!a) { if (!b) { <b>z</b> } }",
            ),
            // A choice between `null` and `null` is a `null`.
            ("a ? <p>x</p> : b ? null : null", "if (a) { <p>x</p> }"),
            ("a ? (b ? null : null) : <p>x</p>", "if (!a) { <p>x</p> }"),
        ],
    );
}

/// Whatever the test is, it shows nothing, as `return null` does.
#[test]
fn a_choice_between_null_and_null_is_the_one_error_of_a_return_of_null() {
    let mut wrong = Vec::new();
    let returns = [
        "return a ? null : null",
        "return a ? null : null;",
        "return (a ? null : null)",
        "return a && b ? null : null",
    ];
    for (whose, file) in BODIES {
        for written in returns {
            wrong.extend(differs((Entry::File, file), written, "<p>a</p>", |start| {
                no_return(start, whose, NOTHING)
            }));
        }
    }
    assert_none(&wrong, BODIES.len() * returns.len());
}

#[test]
fn an_if_with_values_writes_the_same_if_with_blocks() {
    assert_writes_the_if(
        &BODIES,
        &[
            (
                "if (a) <p>x</p> else <b>y</b>",
                "if (a) { <p>x</p> } else { <b>y</b> }",
            ),
            (
                "if (n > 0) (<p>x</p>) else (<b>y</b>)",
                "if (n > 0) { <p>x</p> } else { <b>y</b> }",
            ),
            (
                "if (a) <p>x</p> else if (n == 1) <p>y</p> else <b>z</b>",
                "if (a) { <p>x</p> } else if (n == 1) { <p>y</p> } else { <b>z</b> }",
            ),
            ("if (a) <p>x</p> else null", "if (a) { <p>x</p> }"),
            ("if (a) null else <p>x</p>", "if (!a) { <p>x</p> }"),
            ("if (n == 0) null else <p>x</p>", "if (n != 0) { <p>x</p> }"),
        ],
    );
}

/// JavaScript's `===` is part of the one mistake, where the advice writes the test with `==`.
#[test]
fn a_test_with_an_operator_of_javascript_is_written_with_laross() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            ("n === 0 ? <p>x</p> : null", "if (n == 0) { <p>x</p> }"),
            ("n === 0 ? null : <p>x</p>", "if (n != 0) { <p>x</p> }"),
            ("n !== 0 ? null : <p>x</p>", "if (n == 0) { <p>x</p> }"),
        ],
    );
}

/// "A branch without braces needs them once the word is gone."
#[test]
fn a_return_that_chooses_in_a_branch_without_braces_writes_the_if_in_braces() {
    let mut wrong = Vec::new();
    let choices = [
        ("a ? null : <p>x</p>", "if (!a) { <p>x</p> }"),
        ("a ? <p>x</p> : null", "if (a) { <p>x</p> }"),
        (
            "a ? <p>x</p> : <b>y</b>",
            "if (a) { <p>x</p> } else { <b>y</b> }",
        ),
        (
            "if (a) <p>x</p> else <b>y</b>",
            "if (a) { <p>x</p> } else { <b>y</b> }",
        ),
    ];
    let file = "component Card(boolean b) {\n  §\n}\nnumber n = 1\n";
    for (choice, meant) in choices {
        assert_shows_the_same(choice, meant);
        for before in ["if (b) ", "if (b) { <p>c</p> } else "] {
            let written = format!("{before}return {choice}");
            let right = format!("{before}{{ {meant} }}");
            let fix = format!("Write {{ {meant} }}.");
            wrong.extend(differs((Entry::File, file), &written, &right, |start| {
                no_return(start + before.len(), "a component", &fix)
            }));
        }
    }
    assert_none(&wrong, choices.len() * 2);
}

#[test]
fn the_trees_of_returns_that_choose_what_to_show() {
    let input = concat!(
        "component Card(boolean a, number n) {\n",
        "  return a ? null : <p>x</p>\n",
        "}\n",
        "page Home() {\n",
        "  return (\n",
        "    a ? <p>x</p> : n == 1 ? <p>y</p> : <b>z</b>\n",
        "  );\n",
        "}\n",
        "layout Frame(Markup children) {\n",
        "  return if (a) <p>x</p> else <b>y</b>\n",
        "}\n",
    );
    let error =
        |nth: usize, whose: &str, fix: &str| no_return(at(input, "return", nth).start, whose, fix);
    let checked = assert_parse(
        "returns_that_choose_what_to_show",
        Entry::File,
        input,
        &[
            error(0, "a component", "Write if (!a) { <p>x</p> }."),
            error(
                1,
                "a page",
                "Write if (a) { <p>x</p> } else if (n == 1) { <p>y</p> } else { <b>z</b> }.",
            ),
            error(
                2,
                "a layout",
                "Write if (a) { <p>x</p> } else { <b>y</b> }.",
            ),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}
