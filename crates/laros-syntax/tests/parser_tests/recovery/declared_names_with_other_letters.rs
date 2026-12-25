//! "A name is made of the letters `a` to `z` and `A` to `Z`, digits and `_`" (Language specification
//! → Lexical structure → Names, rule 1), so a declared name with any other letter is one error, at
//! the name. Its first letter's case is no second one: the advice about that rewrites the name, and
//! this one has to be written anew.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at `name`, which starts at `start`.
fn no_name(start: usize, name: &str) -> Diag {
    diag(
        Code::S013,
        start..start + name.len(),
        name,
        &format!("`{name}` isn't a name: a name's letters are a to z and A to Z"),
        "Rename it with the letters a to z and A to Z.",
    )
}

/// Names whose first letter is right for a value, right for a type, or neither's.
const NAMES: [&str; 11] = [
    "A_É",
    "É_A",
    "MAX_ÉÉ_B",
    "ÀÉ",
    "X_日本",
    "É",
    "a_é",
    "é",
    "größe",
    "_É",
    "a1é2",
];

/// Every declaration, with `§` for its name, and the name in its place that's right.
const DECLARATIONS: [(Entry, &str, &str); 34] = [
    (
        Entry::File,
        "number § = 1\nrecord Below { string s }\n",
        "a",
    ),
    (
        Entry::File,
        "export string § = \"a\"\nrecord Below { string s }\n",
        "a",
    ),
    (
        Entry::File,
        "function void §() { }\nrecord Below { string s }\n",
        "a",
    ),
    (
        Entry::File,
        "function void g(number §) { }\nrecord Below { string s }\n",
        "a",
    ),
    (
        Entry::File,
        "function void g(number § = 1, string b) { }\n",
        "a",
    ),
    (Entry::File, "union U = §(string a) | Two\n", "A"),
    (
        Entry::File,
        "record § { string s }\nrecord Below { string s }\n",
        "A",
    ),
    (Entry::File, "record R { string §; string b }\n", "a"),
    (Entry::File, "record R {\n  string §\n  string b\n}\n", "a"),
    (Entry::File, "record R<§> { string s }\n", "A"),
    (
        Entry::File,
        "union § = B | C\nrecord Below { string s }\n",
        "A",
    ),
    (Entry::File, "union U = One(string §) | Two\n", "a"),
    (
        Entry::File,
        "newtype §(string)\nrecord Below { string s }\n",
        "A",
    ),
    (Entry::File, "interface § { function void g() }\n", "A"),
    (Entry::File, "interface I { function void §() }\n", "a"),
    (
        Entry::File,
        "component §() { <p>a</p> }\nrecord Below { string s }\n",
        "A",
    ),
    (Entry::File, "component C(string §) { <p>a</p> }\n", "a"),
    (Entry::File, "component C() { number § = 1 }\n", "a"),
    (Entry::File, "page §() { <p>a</p> }\n", "A"),
    (
        Entry::File,
        "layout §(Markup children) { <main>a</main> }\n",
        "A",
    ),
    (Entry::File, "store § { mut number n = 0 }\n", "A"),
    (Entry::File, "store S { mut number § = 0 }\n", "a"),
    (
        Entry::File,
        "tag §(string id)\nrecord Below { string s }\n",
        "A",
    ),
    (
        Entry::File,
        "tag T(string §)\nrecord Below { string s }\n",
        "a",
    ),
    (Entry::File, "theme § { color { a: \"x\" } }\n", "A"),
    (
        Entry::File,
        "collection § from \"a/*.md\" { string title }\n",
        "A",
    ),
    (Entry::Body, "number § = 1\nz = 1\n", "a"),
    (Entry::Body, "mut number § = 1\nz = 1\n", "a"),
    (Entry::Body, "function void §() { }\nz = 1\n", "a"),
    (Entry::Body, "function void g(number §) { }\nz = 1\n", "a"),
    (Entry::Body, "for (Todo § of l) { g() }\nz = 1\n", "a"),
    (Entry::Body, "x = l.map((Todo §) => 1)\nz = 1\n", "a"),
    (Entry::Body, "match (x) { Todo § => g() }\nz = 1\n", "a"),
    (
        Entry::Content,
        "@for (Todo § of l; key 1) { <p>a</p> }\n<i>z</i>\n",
        "a",
    ),
];

#[test]
fn a_declared_name_with_another_letter_is_one_error_whatever_its_first_letter() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text, right) in DECLARATIONS {
        for name in NAMES {
            all += 1;
            wrong.extend(differs((entry, text), name, right, |start| {
                no_name(start, name)
            }));
        }
    }
    assert_none(&wrong, all);
}

/// Reading such a name's first letter once ended the parser with a panic.
#[test]
fn every_name_with_another_letter_in_a_file_has_its_one_error() {
    for (input, names) in [
        ("number A_É = 1\n", &["A_É"][..]),
        ("number É_A = 1\n", &["É_A"]),
        ("number MAX_ÉÉ_B = 1\n", &["MAX_ÉÉ_B"]),
        ("export string ÀÉ = \"a\"\n", &["ÀÉ"]),
        ("function void f() { number A_É = 1 }\n", &["A_É"]),
        (
            "function void g(number A_É) {\n  mut number B_É = 1\n}\n",
            &["A_É", "B_É"],
        ),
        ("component C() { number X_日本 = 1 }\n", &["X_日本"]),
        ("record A_É {\n  number B_É\n}\n", &["A_É", "B_É"]),
    ] {
        let expected: Vec<Diag> = names
            .iter()
            .map(|name| no_name(at(input, name, 0).start, name))
            .collect();
        assert_eq!(check(Entry::File, input).diags, expected, "{input:?}");
    }
}

#[test]
fn the_tree_of_declared_names_with_other_letters() {
    let input = concat!(
        "number MAX_ÉÉ_B = 1\n",
        "record A_É {\n",
        "  number B_É\n",
        "}\n",
        "function void g(number C_É) {\n",
        "  mut number X_日本 = 1\n",
        "}\n",
        "number b = 2\n",
    );
    assert_parse(
        "declared_names_with_other_letters",
        Entry::File,
        input,
        &["MAX_ÉÉ_B", "A_É", "B_É", "C_É", "X_日本"]
            .map(|name| no_name(at(input, name, 0).start, name)),
    );
}
