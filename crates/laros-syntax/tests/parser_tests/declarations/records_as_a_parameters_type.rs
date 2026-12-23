//! A parameter whose type is written out in braces, `{ id: string } user`, has a type and a name:
//! it isn't taken apart, and it lacks only the record's declaration. "A type is a name" in Laros, so
//! that's one error over the type, with the record to declare (Language specification →
//! Declarations → Scope, the table of types and names written as in another language).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// A type with no name, the part of it that's a record, and what to write for each.
struct Unnamed {
    written: &'static str,
    record: &'static str,
    declared: &'static str,
    right: &'static str,
}

const fn unnamed(
    written: &'static str,
    record: &'static str,
    declared: &'static str,
    right: &'static str,
) -> Unnamed {
    Unnamed {
        written,
        record,
        declared,
        right,
    }
}

const ID: &str = "{ id: string }";

#[rustfmt::skip]
const TYPES: [Unnamed; 6] = [
    unnamed(ID, ID, "record Value { string id }", "Value"),
    unnamed("{ id: string }[]", ID, "record Value { string id }", "List<Value>"),
    unnamed("{ id: string } | null", ID, "record Value { string id }", "Value?"),
    unnamed("{ id: string; age?: number }", "{ id: string; age?: number }", "record Value { string id; number? age }", "Value"),
    unnamed("{ id: string, tags: string[] }", "{ id: string, tags: string[] }", "record Value { string id; List<string> tags }", "Value"),
    unnamed("[string, number]", "[string, number]", "record Value { string first; number second }", "Value"),
];

/// The error over the type, which starts at `start`.
fn no_record(start: usize, ty: &Unnamed) -> Diag {
    let Unnamed {
        written,
        record,
        declared,
        right,
    } = ty;
    diag(
        Code::S172,
        start..start + written.len(),
        written,
        &format!("`{record}` isn't a type: a record is declared, and has a name"),
        &format!(
            "Declare it at the file's top level, like `{declared}`, and write `{right}` here."
        ),
    )
}

#[test]
fn a_parameter_whose_type_is_written_out_is_one_error_over_the_type() {
    let places = [
        "function void f(§ user) { g() }\nnumber n = 1\n",
        "function void f(number a, § user) { g() }\nnumber n = 1\n",
        "function void f(§ user, number a = 1) {\n  g()\n}\nnumber n = 1\n",
        "function void f(\n  § user,\n  number a,\n) {\n  g()\n}\nnumber n = 1\n",
        "function void f(\n  number a,\n  § user\n) {\n  g()\n}\nnumber n = 1\n",
        "component Card(\n  § user,\n) { <p>a</p> }\nnumber n = 1\n",
        "component Card(§ user) { <p>a</p> }\nnumber n = 1\n",
        "component Card(number a, § user) { <p>a</p> }\nnumber n = 1\n",
        "store S {\n  function void f(§ user) { g() }\n  number n = 1\n}\n",
        "function void f() {\n  l.map((§ user) => 1)\n  g()\n}\n",
        "function void f() {\n  l.map((§ user, number i) => { g(i) })\n  g()\n}\n",
    ];
    let mut wrong = Vec::new();
    for file in places {
        for ty in &TYPES {
            wrong.extend(differs(
                (Entry::File, file),
                ty.written,
                ty.right,
                |start| no_record(start, ty),
            ));
        }
    }
    assert_none(&wrong, places.len() * TYPES.len());
}

#[test]
fn the_trees_of_parameters_whose_type_is_written_out() {
    let input = concat!(
        "function void f({ id: string } user) { g(user) }\n",
        "function void h({ id: string }[] users, number n) { g(users) }\n",
        "record R { string s }\n",
    );
    let [one, many, ..] = &TYPES;
    assert_parse(
        "parameters_whose_type_is_written_out",
        Entry::File,
        input,
        &[
            no_record(at(input, one.written, 0).start, one),
            no_record(at(input, many.written, 0).start, many),
        ],
    );
}
