//! A `return` in a body of markup whose value goes on below its line, as React's is usually laid out:
//! `return (`, the value, and `)`. "To show nothing in some case, put the markup in an if" (Language
//! specification → Declarations → Components, pages and layouts, rule 8): where its lines break changes
//! nothing about what's wrong. "Remove `return`." alone would leave the `&&`.

use super::returns_in_a_body_of_markup::{NOTHING, no_return};
use crate::around::assert_none;
use crate::markup::{bare, borrowed};
use crate::{Diag, Entry, at, check};

/// Bodies with a `return` in the `§`.
const FILES: [(&str, &str); 3] = [
    (
        "a component",
        "component A(boolean a) {\n  §\n}\nnumber n = 1\n",
    ),
    (
        "a page",
        "page Home() {\n  <p>c</p>\n  §\n}\nnumber n = 1\n",
    ),
    (
        "a layout",
        "layout Frame(Markup children) {\n  §\n}\nrecord R { string s }\n",
    ),
];

const ONLY_THE_WORD: &str = "Remove `return`.";
const IN_BRACES: &str = "Remove `return`, and put the markup in braces, like: { <p>…</p> }.";

/// Operators before markup, with the advice that each has on one line.
const OPERATORS: [(&str, &str); 2] = [("&&", NOTHING), ("??", IN_BRACES)];

/// What stands before the operator.
const TESTS: [&str; 6] = ["a", "!a", "(a || b)", "a.length > 0", "a.b == 1", "f(a, 1)"];

const MARKUPS: [&str; 2] = ["<p>x</p>", "<p class=\"c\">@{x}</p>"];

/// Where the lines of a value break: a test in the `T`, its operator in the `O` and markup in the `M`.
const LAYOUTS: [&str; 14] = [
    "T O M",
    "(T O M)",
    "(\n    T O M\n  )",
    // The operator ends a line, or starts one.
    "(T O\n    M)",
    "(\n    T O\n    M\n  )",
    "(\n    T\n    O M\n  )",
    // More parentheses, and none.
    "((\n    T O M\n  ))",
    "(\n    T O (\n      M\n    )\n  )",
    "T O (\n    M\n  )",
    "T O\n    M",
    // Comments and a blank line.
    "( <!-- c -->\n    T O M\n    <!-- d -->\n  )",
    "(\n    <!-- a <b>c</b> -->\n    T O M\n  )",
    "(\n    T O <!-- c -->\n    M\n  )",
    "(\n\n    T O M\n\n  )",
];

/// `file` with a `return` of `value`, and its errors.
fn errors_of(file: &str, value: &str) -> (String, Vec<Diag>) {
    let input = file.replace('§', &format!("return {value}"));
    let diags = check(Entry::File, &input).diags;
    (input, diags)
}

#[test]
fn a_returned_test_before_markup_has_the_same_advice_wherever_its_lines_break() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (whose, file) in FILES {
        for new_line in ["\n", "\r\n"] {
            let file = file.replace('\n', new_line);
            let start = file.find('§').expect("a place");
            for (operator, fix) in OPERATORS {
                let expected = [no_return(start, whose, fix)];
                for test in TESTS {
                    for markup in MARKUPS {
                        for layout in LAYOUTS {
                            let value = layout.replace('\n', new_line);
                            let value = value.replace('T', test).replace('O', operator);
                            let value = value.replace('M', markup);
                            for end in ["", ";"] {
                                all += 1;
                                let (input, diags) = errors_of(&file, &format!("{value}{end}"));
                                if diags != expected {
                                    wrong.push(format!("{input:?}\n  {diags:?}"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// A `-` at a line's start begins a statement, but in parentheses the value goes on with it.
#[test]
fn a_returned_test_goes_on_below_with_a_minus_in_parentheses() {
    let mut wrong = Vec::new();
    let values = [
        "(\n    n\n    - 1 > 0 && <p>x</p>\n  )",
        "(\n    n\n    - m > 0\n    && <p>x</p>\n  )",
        "(n\n    - 1 > 0 && (\n      <p>x</p>\n    ))",
    ];
    for (whose, file) in FILES {
        let start = file.find('§').expect("a place");
        for value in values {
            let (input, diags) = errors_of(file, value);
            if diags != [no_return(start, whose, NOTHING)] {
                wrong.push(format!("{input:?}\n  {diags:?}"));
            }
        }
    }
    assert_none(&wrong, FILES.len() * values.len());
}

/// Markup alone, with the operators only in it or in a comment. `laros fix` removes the word.
#[test]
fn returned_markup_over_several_lines_only_loses_its_return_whatever_stands_in_it() {
    let markups = [
        "(\n    <p>x</p>\n  )",
        "(\n    <div>\n      <p>x && y ?? w</p>\n    </div>\n  )",
        "(\n    <div>\n      @{a && b}\n    </div>\n  )",
        // Real braces, and the element between them is markup.
        "(\n    <div>\\{a && <p>x</p>\\}</div>\n  )",
        "(\n    <div>\n      \\{a ?? (\n        <p>x</p>\n      )\\}\n    </div>\n  )",
        "(\n    <div\n      hidden=@{a && b}\n    >\n      x\n    </div>\n  )",
        "(\n    <p title=\"a && b\">x</p>\n  )",
        "(\n    <ul>\n      @if (a && b) { <li>x</li> }\n    </ul>\n  )",
        "(\n    <!-- a && <p>x</p> -->\n    <p>y</p>\n  )",
        "<div>\n    @{a ?? b}\n  </div>",
    ];
    let mut wrong = Vec::new();
    for (whose, file) in FILES {
        let start = file.find('§').expect("a place");
        for markup in markups {
            let (input, diags) = errors_of(file, markup);
            if diags != [no_return(start, whose, ONLY_THE_WORD).safe("")] {
                wrong.push(format!("{input:?}\n  {diags:?}"));
            }
        }
    }
    assert_none(&wrong, FILES.len() * markups.len());
}

/// React's own form has two mistakes, and each has its error: "a bare `{` or `}` in text is an error"
/// (Language specification → Markup → Text, rule 1). On one line the first is shown (docs/errors.md → One
/// error for a line).
#[test]
fn returned_markup_with_a_test_in_bare_braces_has_an_error_for_each_mistake() {
    let condition = "{a && <p>x</p>}";
    let markups = [
        "(\n    <div>{a && <p>x</p>}</div>\n  )",
        "(\n    <div>\n      {a ?? (\n        <p>x</p>\n      )}\n    </div>\n  )",
        "<div>{a && <p>x</p>}</div>",
    ];
    let mut wrong = Vec::new();
    for (whose, file) in FILES {
        let start = file.find('§').expect("a place");
        for markup in markups {
            let input = file.replace('§', &format!("return {markup}"));
            let checked = check(Entry::File, &input);
            let braces = if markup.contains(condition) {
                borrowed("{… && …}", &input, at(&input, condition, 0))
            } else {
                let brace = at(&input, "{a", 0).start;
                bare(&input, brace..brace + 1)
            };
            let both = [no_return(start, whose, ONLY_THE_WORD).safe(""), braces];
            let lines = if markup.contains('\n') { 2 } else { 1 };
            if checked.diags != both[..lines] || checked.found != both {
                wrong.push(format!(
                    "{input:?}\n  {:?}\n  {:?}",
                    checked.diags, checked.found
                ));
            }
        }
    }
    assert_none(&wrong, FILES.len() * markups.len());
}

/// A test before markup in a call's arguments chooses what the call gets, and not what the `return`
/// shows.
#[test]
fn a_returned_call_with_a_test_before_markup_in_it_only_loses_its_return() {
    let calls = [
        "f(a && <p>x</p>)",
        "(\n    f(a && <p>x</p>)\n  )",
        "(\n    f(\n      a && <p>x</p>\n    )\n  )",
        "xs.map((Todo t) => t.b && <li>x</li>)",
        "(\n    xs.map((Todo t) => t.b && <li>x</li>)\n  )",
        "(\n    xs.map((Todo t) =>\n      t.b && <li>x</li>\n    )\n  )",
    ];
    let mut wrong = Vec::new();
    for (whose, file) in FILES {
        let start = file.find('§').expect("a place");
        for call in calls {
            let (input, diags) = errors_of(file, call);
            if diags != [no_return(start, whose, ONLY_THE_WORD)] {
                wrong.push(format!("{input:?}\n  {diags:?}"));
            }
        }
    }
    assert_none(&wrong, FILES.len() * calls.len());
}

/// The body's `}` ends what's returned, though its `(` is still open. So a test before markup in the next
/// declaration is no part of it.
#[test]
fn a_return_whose_parenthesis_is_never_closed_isnt_told_of_a_test_in_the_next_declaration() {
    let start = "component A() {\n  ".len();
    for value in ["<p>x</p>", "y", "f(y)"] {
        for (with_a_test, without) in [
            (
                "component B(boolean b) {\n  b && <p>y</p>\n}\n",
                "component B(boolean b) {\n  <p>y</p>\n}\n",
            ),
            // Here no brace stands before the test.
            ("Markup m = b && <p>y</p>\n", "Markup m = <p>y</p>\n"),
        ] {
            assert_eq!(check(Entry::File, with_a_test).diags, []);
            let above = |below: &str| {
                let input = format!("component A() {{\n  return (\n    {value}\n}}\n{below}");
                check(Entry::File, &input).diags
            };
            let diags = above(with_a_test);
            let told = no_return(start, "a component", ONLY_THE_WORD);
            assert_eq!(diags[0].at, told.at, "{value:?}, {with_a_test:?}");
            assert_eq!(diags[0].fix, told.fix, "{value:?}, {with_a_test:?}");
            assert_eq!(diags, above(without), "{value:?}, {with_a_test:?}");
        }
    }
}
