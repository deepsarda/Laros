//! `items[]`: an index has a value, `Index = "[" Expression "]"` (Language specification →
//! Expressions → Grammar). With none, that's the one error, right behind the `[`, and what stands around
//! it reads as it does with an index written.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error right behind the `[` that ends at `end`.
fn no_index(end: usize) -> Diag {
    diag(
        Code::S089,
        end..end,
        "",
        "a value is missing: an index goes between `[` and `]`, and there's none here",
        "Write the index, like `items[0]`.",
    )
}

/// Where a value may stand that has an index.
const PLACES: [(Entry, &str); 18] = [
    (Entry::Body, "x = §\nz()\n"),
    (Entry::Body, "string s = §\nz()\n"),
    (Entry::Body, "§ = 1\nz()\n"),
    (Entry::Body, "§ += 1\nz()\n"),
    (Entry::Body, "x = § + 1\nz()\n"),
    (Entry::Body, "x = -§\nz()\n"),
    (Entry::Body, "f(§)\nz()\n"),
    (Entry::Body, "f(1, §, 2)\nz()\n"),
    (Entry::Body, "x = [§, 1]\nz()\n"),
    (Entry::Body, "x = a[§]\nz()\n"),
    (Entry::Body, "if (§ == 1) { a() }\nz()\n"),
    (Entry::Body, "for (T t of §) { a() }\nz()\n"),
    (Entry::Body, "string s = \"a @{§} b\"\nz()\n"),
    (Entry::Body, "run((T t) => §)\nz()\n"),
    (Entry::Body, "return §\n"),
    (Entry::Content, "<p>@{§}</p>\n<i>z</i>\n"),
    (Entry::Content, "<p class=@{§}>a</p>\n<i>z</i>\n"),
    (
        Entry::File,
        "function void f() {\n  g(§)\n}\nrecord Below { string s }\n",
    ),
];

#[test]
fn an_index_with_nothing_in_it_is_one_error_wherever_it_stands() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in PLACES {
        for (written, right) in [
            ("items[]", "items[0]"),
            ("items[ ]", "items[0]"),
            ("a[b(1)][]", "a[b(1)][0]"),
            ("items[0][]", "items[0][0]"),
            ("items[].name", "items[0].name"),
            ("items[][0]", "items[0][0]"),
        ] {
            all += 1;
            let empty = written.find("[]").or(written.find("[ ]"));
            let end = empty.expect("an index with nothing in it") + 1;
            wrong.extend(differs((entry, text), written, right, |start| {
                no_index(start + end)
            }));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_indexes_with_nothing_in_them() {
    let input = concat!(
        "x = items[]\n",
        "items[] = 1\n",
        "x = items[\n]\n",
        "x = items[ <!-- which? --> ].name\n",
        "z()\n",
    );
    assert_parse(
        "indexes_with_nothing_in_them",
        Entry::Body,
        input,
        &[0, 1, 2, 3].map(|nth| no_index(at(input, "[", nth).end)),
    );
}
