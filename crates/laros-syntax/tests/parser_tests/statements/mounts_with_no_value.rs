//! `mount Chart c` with nothing after it: "A `mount` always declares a named, typed value" (Language
//! specification → Declarations → ref, mount and effect, rule 3), and "Every form but `ref` and `effect`
//! has an initializer" (Declarations → Values). So it's one error at its name, as after any other
//! declaration's, and what stands below it is no value.

use super::no_value;
use crate::around::{assert_none, differs};
use crate::{Entry, assert_errors, at, check};

/// Types for which no value is plain.
const NO_PLAIN_VALUE: [&str; 4] = ["Hello", "charts.Chart", "Box<string>", "dom.Range"];

/// Types that have an empty value, and that value.
const WITH_A_PLAIN_VALUE: [(&str, &str); 9] = [
    ("Hello?", "null"),
    ("charts.Chart?", "null"),
    ("List<User>", "[]"),
    ("List<User>?", "null"),
    ("Map<string, User>", "{}"),
    ("Set<string>", "Set()"),
    ("string", "\"\""),
    ("number", "0"),
    ("boolean", "false"),
];

/// What may stand below the line of a `mount`, or after it.
const PLACES: [&str; 14] = [
    "component A() {\n  §\n  <p>x</p>\n}\n",
    "component A() {\n  <p>x</p>\n  §\n}\n",
    "component A() {\n  §\n\n  <p>x</p>\n}\n",
    "component A() {\n  §;\n  <p>x</p>\n}\n",
    "component A() {\n  §; mut number n = 1\n  <p>x</p>\n}\n",
    "component A() { § }\n",
    "component A() {\n  §\n  mount Chart d = f()\n  <p>x</p>\n}\n",
    "component A() {\n  §\n  mut number n = 1\n  <p>@{n}</p>\n}\n",
    "component A() {\n  §\n  derived number n = 1\n  <p>@{n}</p>\n}\n",
    "component A() {\n  §\n  User d = f()\n  <p>x</p>\n}\n",
    "component A() {\n  §\n  effect { g() }\n  <p>x</p>\n}\n",
    "component A() {\n  §\n  function void f() { g() }\n  <p>x</p>\n}\n",
    "component A() {\n  §\n  if (b) { <p>x</p> }\n}\n",
    "page A() {\n  §\n  <p>x</p>\n}\nrecord Below { string s }\n",
];

#[test]
fn a_mount_with_no_value_is_one_error_at_its_name() {
    let mut wrong = Vec::new();
    let rows: Vec<(&str, Option<&str>)> = NO_PLAIN_VALUE
        .map(|ty| (ty, None))
        .into_iter()
        .chain(WITH_A_PLAIN_VALUE.map(|(ty, value)| (ty, Some(value))))
        .collect();
    for place in PLACES {
        for &(ty, value) in &rows {
            let written = format!("mount {ty} c");
            let right = format!("mount {ty} c = f()");
            wrong.extend(differs((Entry::File, place), &written, &right, |start| {
                no_value(start + written.len(), &written, value)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

#[test]
fn the_errors_of_mounts_with_no_value() {
    let input = concat!(
        "component A() {\n",
        "  mount Hello c\n",
        "  mount List<User> c\n",
        "  mount Chart d = make(e) cleanup { d.destroy() }\n",
        "  <p>x</p>\n",
        "}\n",
        "record Below { string s }\n",
    );
    let without = |declared: &str, value| no_value(at(input, declared, 0).end, declared, value);
    assert_errors(
        Entry::File,
        input,
        &[
            without("mount Hello c", None),
            without("mount List<User> c", Some("[]")),
        ],
    );
}

#[test]
fn a_mount_with_its_value_has_no_error() {
    let values = [
        "mount Chart c = f()",
        "mount Chart c = Chart(e)",
        "mount Chart? c = null",
        "mount charts.Chart c = charts.make(e, 1)",
        "mount List<Chart> c = []",
        "mount Map<string, Chart> c = {}",
        "mount number c = 0",
        "mount Chart c =\n    f()",
        "mount Chart c = f() cleanup { c.destroy() }",
        "mount Chart? c = if (b) f() else null",
        "mount () => void c = () => g()",
    ];
    for place in PLACES {
        for value in values {
            let input = place.replace('§', value);
            assert_eq!(check(Entry::File, &input).diags, [], "{input:?}");
        }
    }
    // The word is a name too.
    let input = "mount = 1\nnumber mount = 2\nx = mount + 1\nmount.f()\nmount(1)\n";
    assert_eq!(check(Entry::Body, input).diags, []);
}
