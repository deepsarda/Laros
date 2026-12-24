//! "A target can't step through a nullable, so it has no `?.`: test the value first" (Language
//! specification → Statements → Assignment, rule 6): what's written there "would quietly do nothing"
//! where there's no value (API reference → 1.7 Nullable values, records and newtypes, Setting through
//! `?.`, which has the message). In a value's place, where no assignment goes, the error is another one
//! (`assignments_to_what_cant_be_assigned`).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over `target`, at its `nth` place, whose last `?.` stands after `owner`.
fn through(input: &str, target: &str, nth: usize, owner: &str) -> Diag {
    through_at(at(input, target, nth).start, target, owner)
}

fn through_at(start: usize, target: &str, owner: &str) -> Diag {
    diag(
        Code::S155,
        start..start + target.len(),
        target,
        &format!(
            "`{target}` can't be assigned to: where `{owner}` is `null`, there's nothing to change"
        ),
        &format!("Test the value first, like `if ({owner} != null)`, and write `.` there."),
    )
}

/// Each target, what's before its last `?.`, and the target with a `.` there.
const TARGETS: [(&str, &str, &str); 14] = [
    ("a?.b", "a", "a.b"),
    ("a?.b.c", "a", "a.b.c"),
    ("a.b?.c", "a.b", "a.b.c"),
    ("a?.b[0]", "a", "a.b[0]"),
    ("a[0]?.b", "a[0]", "a[0].b"),
    ("a[b]?.c[0].d", "a[b]", "a[b].c[0].d"),
    ("a[b?.c]?.d", "a[b?.c]", "a[b?.c].d"),
    ("a?.b[c?.d]", "a", "a.b[c?.d]"),
    ("a?.b[\"c\"]", "a", "a.b[\"c\"]"),
    (
        "chart.data.datasets.first?.data",
        "chart.data.datasets.first",
        "chart.data.datasets.first.data",
    ),
    ("f()?.b", "f()", "a.b"),
    ("a.b(1)?.c", "a.b(1)", "a.b.c"),
    ("a?.b?.c", "a?.b", "a.b.c"),
    ("a?.b?.c.d", "a?.b", "a.b.c.d"),
];

/// Where an assignment may stand, with its target in the `§`.
const PLACES: [(Entry, &str); 14] = [
    (Entry::Body, "§ = x\nz()\n"),
    (Entry::Body, "§ += 1\nz()\n"),
    (Entry::Body, "§ -= x.y\nz()\n"),
    (Entry::Body, "§ *= 2\nz()\n"),
    (Entry::Body, "§ /= 2\nz()\n"),
    (Entry::Body, "§ %= 2; z()\n"),
    (Entry::Body, "§ = {\n  \"k\": 1,\n}\nz()\n"),
    (Entry::Body, "if (c) { § = x } else { z() }\nz()\n"),
    (Entry::Body, "for (T t of l) {\n  § = t\n}\nz()\n"),
    (Entry::Body, "run(() => § = x)\nz()\n"),
    (Entry::Body, "run(() => {\n  § = x\n  y()\n})\nz()\n"),
    (
        Entry::Body,
        "match (m) {\n  A => { § = x }\n  B => z()\n}\n",
    ),
    (
        Entry::Content,
        "<button on:click=@{() => § = 1}>x</button>\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "function void f() {\n  § = x\n}\nrecord Below { string s }\n",
    ),
];

#[test]
fn a_target_through_a_question_dot_is_one_error_wherever_an_assignment_goes() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in PLACES {
        for (target, owner, right) in TARGETS {
            all += 1;
            wrong.extend(differs((entry, text), target, right, |start| {
                through_at(start, target, owner)
            }));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_targets_through_a_question_dot() {
    let input = concat!(
        "a?.b = x\n",
        "a?.b.c = x\n",
        "a.b?.c += 1\n",
        "a?.b[0] = x\n",
        "a?.b?.c = x\n",
        "a <!-- one -->\n",
        "  ?.b = x\n",
    );
    assert_parse(
        "assignments_through_a_question_dot",
        Entry::Body,
        input,
        &[
            through(input, "a?.b", 0, "a"),
            through(input, "a?.b.c", 0, "a"),
            through(input, "a.b?.c", 0, "a.b"),
            through(input, "a?.b[0]", 0, "a"),
            through(input, "a?.b?.c", 0, "a?.b"),
            diag(
                Code::S155,
                at(input, "a <!-- one -->\n  ?.b", 0),
                "a <!-- one -->\n  ?.b",
                "`a ?.b` can't be assigned to: where `a` is `null`, there's nothing to change",
                "Test the value first, like `if (a != null)`, and write `.` there.",
            ),
        ],
    );
}

/// An index is a value of its own, and so is what's assigned: a `?.` there steps to no target.
#[test]
fn a_question_dot_in_an_index_or_in_the_value_is_no_error() {
    assert_parse(
        "question_dots_beside_a_target",
        Entry::Body,
        concat!(
            "a[b?.c] = x\n",
            "a[b?.c].d = x\n",
            "a[b?.c ?? 0][d] += 1\n",
            "a[f(b?.c)] = x\n",
            "a = b?.c\n",
            "a.b = c?.d.e\n",
            "a?.b\n",
            "a?.b(c)\n",
        ),
        &[],
    );
}
