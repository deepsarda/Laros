//! A declaration of several names, as other languages write it, behind a header whose `{` or `(` is
//! missing, or inside something that nothing closes. The declaration once ended at its comma, and the
//! next one started there and held nothing: a node of no bytes in the tree.

use laros_test_support::fuzz::{Input, assert_passes};

use crate::check_input;

/// What stands before the declaration, and is unfinished.
const BEFORE: [(&str, &str); 19] = [
    ("file", "function f()"),
    ("file", "function void f()"),
    ("file", "component C()"),
    ("file", "page P()"),
    ("file", "layout M"),
    ("file", "layout m"),
    ("file", "record R"),
    ("file", "store S"),
    ("file", "C(@{"),
    ("body", "function void f()"),
    ("body", "if (a)"),
    ("body", "for (b of c)"),
    ("file", "component C() {\n "),
    ("file", "function void f() {\n "),
    ("body", "() => {"),
    ("body", "if (a) {\n "),
    ("body", "f("),
    ("body", "x = ["),
    ("content", "<p>@{"),
];

const FIRST: [&str; 6] = [
    "number h",
    "const h",
    "number h = 1",
    "string h = \"\"",
    "mut number h = 0",
    "List<string> h = []",
];

/// What stands behind the comma.
const REST: [&str; 6] = [
    "",
    " a\n",
    "\n",
    "\na",
    "\na = 2\n",
    "\na, b = 3\nnumber z = 4\n",
];

#[test]
fn several_names_declared_in_something_unfinished_leave_no_empty_node() {
    for (entry, before) in BEFORE {
        for first in FIRST {
            let files = REST.map(|rest| (entry.to_owned(), format!("{before} {first},{rest}")));
            let files = files.to_vec();
            assert_passes(&Input { files }, check_input);
        }
    }
}

/// The texts that random runs found, cut down.
#[test]
fn the_name_behind_a_comma_never_starts_an_empty_declaration() {
    for (entry, text) in [
        ("file", "function f() number h,\na"),
        ("file", "component C() number h = 1,\nz = 2\n"),
        ("file", "layout m string c=\"\",\nz"),
        ("file", "mponent C()number h,\na"),
        ("file", "C(@{string f,\nz="),
        ("body", "()=>{const v,\nz"),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
    }
}
