//! A union's members on lines of their own with no `=` above them, as an enum lists its cases: one
//! error at the first, whose advice is the whole union, `union Shape = Circle | Square` (Language
//! specification → Types → Unions: `UnionDecl = "union" type_identifier … "=" … UnionMember`). What
//! stands below the members is as written.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `first`, which starts at `start`.
fn no_equals(start: usize, first: &str, union: &str) -> Diag {
    diag(
        Code::S020,
        start..start + first.len(),
        first,
        &format!("expected `=`, found `{first}`"),
        &format!("Write `{union}`."),
    )
}

/// What may stand below a union's last member.
const BELOW: [&str; 9] = [
    "§\n",
    "§\nrecord R { string s }\n",
    "§\nfunction void f() { }\n",
    "§\nnumber a = 1\n",
    "§\nstring? b = null\n",
    "§\nTodo t = make()\n",
    "§\n\n@trace function void f() { }\n",
    "§ <!-- a note -->\nexport record R { string s }\n",
    "number a = 1\nexport §\nunion Color = Red | Green\n",
];

#[test]
fn members_on_lines_below_a_unions_name_are_one_error_and_what_is_below_stays() {
    let unions = [
        (
            "union Shape\n  Circle\n  Square",
            "union Shape = Circle | Square",
        ),
        ("union Shape\n  Circle", "union Shape = Circle"),
        (
            "union Shape\nCircle\nSquare\nTriangle",
            "union Shape = Circle | Square | Triangle",
        ),
        (
            "union Shape\n  Circle(number r)\n  Square(number a)",
            "union Shape = Circle(number r) | Square(number a)",
        ),
        (
            "union Shape\n\n  Circle\n\n  Square",
            "union Shape = Circle | Square",
        ),
        (
            "union Shape\n  Circle,\n  Square,",
            "union Shape = Circle | Square",
        ),
        (
            "union Shape\n  Circle,\n  Square",
            "union Shape = Circle | Square",
        ),
    ];
    let mut wrong = Vec::new();
    for place in BELOW {
        for (written, right) in unions {
            wrong.extend(differs((Entry::File, place), written, right, |start| {
                let first = written.find("Circle").expect("the first member");
                no_equals(start + first, "Circle", right)
            }));
        }
    }
    assert_none(&wrong, BELOW.len() * unions.len());
}

/// Braces around the members, as an enum has, and a `:` before them stand where the `=` goes.
#[test]
fn braces_or_a_colon_where_a_unions_equals_sign_goes_are_one_error_at_them() {
    let unions = [
        ("union Shape { Circle, Square }", "{"),
        ("union Shape {\n  Circle,\n  Square,\n}", "{"),
        ("union Shape: Circle | Square", ":"),
    ];
    let right = "union Shape = Circle | Square";
    let mut wrong = Vec::new();
    for place in BELOW {
        for (written, found) in unions {
            wrong.extend(differs((Entry::File, place), written, right, |start| {
                let found_at = written.find(found).expect("what stands for the `=`");
                no_equals(start + found_at, found, right)
            }));
        }
    }
    assert_none(&wrong, BELOW.len() * unions.len());
}

/// With a `|` before each member only the `=` is missing, so that's the advice.
#[test]
fn members_with_a_bar_each_below_a_unions_name_lack_the_equals_sign_alone() {
    let mut wrong = Vec::new();
    for place in BELOW {
        let written = "union Shape\n  | Circle\n  | Square";
        let right = "union Shape =\n  | Circle\n  | Square";
        wrong.extend(differs((Entry::File, place), written, right, |start| {
            let bar = start + written.find('|').expect("the first bar");
            diag(
                Code::S020,
                bar..bar + 1,
                "|",
                "expected `=`, found `|`",
                "Add `=` here.",
            )
        }));
    }
    assert_none(&wrong, BELOW.len());
}

/// The whole tree, with a union written on one line, which lacks its `=` alone.
#[test]
fn a_unions_members_below_its_name_are_its_members() {
    let input = concat!(
        "union Shape\n",
        "  Circle(number r)\n",
        "  Square\n",
        "record R { string s }\n",
        "union Color Red | Green\n",
    );
    assert_parse(
        "unions_with_no_equals_sign",
        Entry::File,
        input,
        &[
            no_equals(
                at(input, "Circle", 0).start,
                "Circle",
                "union Shape = Circle(number r) | Square",
            ),
            diag(
                Code::S020,
                at(input, "Red", 0),
                "Red",
                "expected `=`, found `Red`",
                "Add `=` here.",
            ),
        ],
    );
}
