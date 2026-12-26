//! Two ways to declare a value that other languages' habits lead to: `number a: number`, whose type
//! is written twice, and `number a := 1`, with an operator Laros doesn't have. "A type and a name
//! written as in another language are one error, the same one wherever a type and a name can stand"
//! (Language specification → Declarations → Scope), and what's declared stays.

use laros_diagnostics::{messages::S104, words::Place::Between};

use crate::around::{assert_none, differs};
use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag, of_word};

/// The error over `right`, a type and a name, and the type `behind` it, which starts at `start`. The quick fix
/// takes the second type out.
fn written_twice(start: usize, right: &str, behind: &str) -> Diag {
    let end = start + right.len();
    let whole = start..end + behind.len();
    diag(
        S104::Twice { right },
        whole.clone(),
        &format!("{right}{behind}"),
    )
    .safe_over(end..whole.end, "")
}

/// The two may differ, and the second may be written as TypeScript writes it. A `mut` in front of the first
/// is no part of the error.
#[test]
fn a_type_before_the_name_and_after_it_is_one_error_wherever_a_value_is_declared() {
    let mut wrong = Vec::new();
    let places = [
        (Entry::Body, "§ = 1\ny = 2\n"),
        (Entry::Body, "mut § = v(1)\ny = 2\n"),
        (Entry::Body, "f((§, string s) => { g(s) })\ny = 2\n"),
        (Entry::File, "§ = 1\nrecord R { string s }\n"),
        (
            Entry::File,
            "store S {\n  mut § = 1\n  string s = \"\"\n}\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "function void f(string s, § = 1) { g(s) }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "component C(§, string s) {\n  <p>@{s}</p>\n}\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "record P {\n  § = 1\n  string s\n}\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "union U = One(§, string s) | Two\nrecord R { string s }\n",
        ),
    ];
    let types = [
        ("number a", ": number"),
        ("number a", ": string"),
        ("List<string> a", ": string[]"),
        ("Todo a", ": any"),
    ];
    for place in places {
        for (right, behind) in types {
            wrong.extend(differs(
                place,
                &format!("{right}{behind}"),
                right,
                |start| written_twice(start, right, behind),
            ));
        }
    }
    assert_none(&wrong, places.len() * types.len());
}

/// The whole tree: the first type is the declaration's, and the second one follows the `:` that
/// has no place there.
#[test]
fn a_declaration_keeps_the_first_of_its_two_types() {
    let input = concat!(
        "number a: string = 1\n",
        "function void f(number b: number) {\n  mut number c := 2 }\n",
        "d := 3\n",
        "record R { string s }\n",
    );
    let twice = |right: &str, behind: &str| {
        let start = at(input, &format!("{right}{behind}"), 0).start;
        written_twice(start, right, behind)
    };
    let no_operator = |nth| of_word(":=", Between, at(input, ":=", nth));
    assert_parse(
        "types_written_twice",
        Entry::File,
        input,
        &[
            twice("number a", ": string"),
            twice("number b", ": number"),
            no_operator(0).safe("="),
            no_operator(1),
        ],
    );
}

#[test]
fn a_colon_and_an_equals_sign_after_a_declared_name_are_one_error() {
    for (entry, file) in [
        (Entry::Body, "number a § 1\ny = 2\n"),
        (Entry::Body, "mut number a § 1\ny = 2\n"),
        (Entry::Body, "string a § \"x\"\ny = 2\n"),
        (Entry::Body, "List<string> a § f(1)\ny = 2\n"),
        (Entry::File, "number a § 1\nrecord R { string s }\n"),
        (
            Entry::File,
            "record P { number a § 1; string s }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "function void f(string s, number a § 1) { g(s) }\nrecord R { string s }\n",
        ),
    ] {
        let input = file.replace('§', ":=");
        let expected = of_word(":=", Between, at(&input, ":=", 0)).safe("=");
        assert_reads_as(entry, &input, &file.replace('§', "="), &[":"], &[expected]);
    }
}

/// With no type before the name, somebody has to write one, so `laros fix` leaves it.
#[test]
fn a_colon_and_an_equals_sign_after_a_name_with_no_type_are_one_error() {
    let written = [
        ("x := 1", "number x = 1"),
        ("x := \"a\"", "string x = \"a\""),
        ("x := true", "boolean x = true"),
        ("x := [1, 2]", "List<number> x = [1, 2]"),
        ("x := [\"a\"]", "List<string> x = [\"a\"]"),
        ("x := f()", "string x = f()"),
        ("x := []", "List<string> x = []"),
    ];
    let places = [
        (Entry::Body, "§\ny = 2\n"),
        (Entry::Body, "if (a) { § }\ny = 2\n"),
        (Entry::File, "§\nrecord R { string s }\n"),
        (
            Entry::File,
            "function void f() {\n  §\n  g(x)\n}\nnumber a = 1\n",
        ),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (slip, right) in written {
            wrong.extend(differs(place, slip, right, |start| {
                let at = start + "x ".len();
                of_word(":=", Between, at..at + 2)
            }));
        }
    }
    assert_none(&wrong, places.len() * written.len());
}
