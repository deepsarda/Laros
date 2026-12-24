//! A `return` that chooses what to show, with a side of the choice in parentheses: `return a && b ? (c &&
//! <p>x</p>) : <b>y</b>`. After its `?` the parentheses look like a call's until the `:` tells, whatever
//! stands before the `?`. It's "one error too, with the `if` that says the same" (Language specification →
//! Declarations → Components, pages and layouts, rule 8).

use super::returns_in_a_body_of_markup::{NOTHING, no_return};
use super::returns_that_choose_what_to_show::assert_writes_the_if;
use crate::Entry;
use crate::around::{assert_none, differs};

/// Bodies of markup. The first has the whole component on one line.
const FILES: [(&str, &str); 4] = [
    (
        "a component",
        "component A(boolean a, boolean b) { § }\nnumber n = 1\n",
    ),
    (
        "a component",
        "component A(boolean a) {\n  <p>c</p>\n  §\n}\nrecord R { string s }\n",
    ),
    ("a page", "page Home() {\n  §\n}\nnumber n = 1\n"),
    (
        "a layout",
        "layout Frame(Markup children) {\n  §\n}\nnumber n = 1\n",
    ),
];

/// What a choice tests, as the `if` has it, and the opposite of it.
const TESTS: [(&str, &str); 11] = [
    // One value alone, before which nothing binds looser than the `?`.
    ("a", "!a"),
    ("!a", "a"),
    ("f(1)", "!f(1)"),
    ("a && b", "!(a && b)"),
    ("a || b", "!(a || b)"),
    ("!a && b", "!(!a && b)"),
    ("a && !b", "!(a && !b)"),
    ("a || !b", "!(a || !b)"),
    ("n > 0", "!(n > 0)"),
    ("n == 1", "n != 1"),
    ("a && n == 1", "!(a && n == 1)"),
];

/// Each of [`TESTS`] in the `§` of a choice, as it is and in parentheses, with the `if` that shows the same:
/// its test stands in the `§` of what's `meant`, or the opposite in the `¤`.
fn assert_writes_the_if_for_each_test(choice: &str, meant: &str) {
    for (test, opposite) in TESTS {
        let meant = meant.replace('§', test).replace('¤', opposite);
        for written in [test.to_owned(), format!("({test})")] {
            let choice = choice.replace('§', &written);
            assert_writes_the_if(&FILES, &[(choice.as_str(), meant.as_str())]);
        }
    }
}

#[test]
fn a_choice_with_a_test_before_markup_in_its_first_side_writes_one_if_in_the_other() {
    assert_writes_the_if(
        &FILES,
        &[(
            "a && b ? (b && <p>x</p>) : <b>y</b>",
            "if (a && b) { if (b) { <p>x</p> } } else { <b>y</b> }",
        )],
    );
    assert_writes_the_if_for_each_test(
        "§ ? (c && <p>x</p>) : <b>y</b>",
        "if (§) { if (c) { <p>x</p> } } else { <b>y</b> }",
    );
    assert_writes_the_if_for_each_test(
        "§ ? (c && <p>x</p>) : null",
        "if (§) { if (c) { <p>x</p> } }",
    );
}

#[test]
fn a_choice_with_markup_in_parentheses_on_either_side_writes_both_sides() {
    for choice in [
        "§ ? (<p>x</p>) : (<b>y</b>)",
        "§ ? (<p>x</p>) : <b>y</b>",
        "§ ? <p>x</p> : (<b>y</b>)",
        "§ ? (\n    <p>x</p>\n  ) : (\n    <b>y</b>\n  )",
    ] {
        assert_writes_the_if_for_each_test(choice, "if (§) { <p>x</p> } else { <b>y</b> }");
    }
}

#[test]
fn a_choice_with_another_in_parentheses_writes_that_ones_if_too() {
    assert_writes_the_if_for_each_test(
        "§ ? (c ? <p>x</p> : <i>z</i>) : <b>y</b>",
        "if (§) { if (c) { <p>x</p> } else { <i>z</i> } } else { <b>y</b> }",
    );
    assert_writes_the_if_for_each_test(
        "§ ? <p>x</p> : (c && <b>y</b>)",
        "if (§) { <p>x</p> } else if (c) { <b>y</b> }",
    );
    assert_writes_the_if_for_each_test(
        "§ ? (null) : (c && <p>x</p>)",
        "if (¤) { if (c) { <p>x</p> } }",
    );
}

/// With no `? :`, "to show nothing in some case, put the markup in an if".
#[test]
fn a_test_before_markup_alone_says_that_an_if_may_show_nothing() {
    let mut wrong = Vec::new();
    let returns = [
        "return § && <p>x</p>",
        "return § && <p>x</p>;",
        "return (§ && <p>x</p>)",
        "return § && (<p>x</p>)",
    ];
    for (whose, file) in FILES {
        for written in returns {
            for (test, _) in TESTS {
                let written = written.replace('§', test);
                wrong.extend(differs(
                    (Entry::File, file),
                    &written,
                    "if (a) { <p>x</p> }",
                    |start| no_return(start, whose, NOTHING),
                ));
            }
        }
    }
    assert_none(&wrong, FILES.len() * returns.len() * TESTS.len());
}
