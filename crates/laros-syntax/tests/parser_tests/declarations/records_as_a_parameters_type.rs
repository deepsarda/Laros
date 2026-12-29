//! A parameter whose type is written out in braces, `{ id: string } user`, has a type and a name:
//! it isn't taken apart, and it lacks only the record's declaration. "A type is a name" in Laros, so
//! that's one error over the fields (Language specification →
//! Declarations → Scope, the table of types and names written as in another language).

use laros_diagnostics::messages::S172;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Fields in place of a type, alone and with a sign behind them, which is part of the one mistake.
const FIELDS: [&str; 4] = [
    "{ id: string }",
    "{ string id }",
    "{ id: string; age?: number }",
    "{ id: string }[]",
];

/// The error over the fields in `written`, which starts at `start`.
fn no_record(start: usize, written: &str) -> Diag {
    let fields = written.trim_end_matches("[]");
    diag(S172 {}, start..start + fields.len(), fields)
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
        for written in FIELDS {
            wrong.extend(differs((Entry::File, file), written, "Value", |start| {
                no_record(start, written)
            }));
        }
    }
    assert_none(&wrong, places.len() * FIELDS.len());
}

#[test]
fn the_trees_of_parameters_whose_type_is_written_out() {
    let input = concat!(
        "function void f({ id: string } user) { g(user) }\n",
        "function void h({ id: string }[] users, number n) { g(users) }\n",
        "record R { string s }\n",
    );
    let error = |written: &str| no_record(at(input, written, 0).start, written);
    assert_parse(
        "parameters_whose_type_is_written_out",
        Entry::File,
        input,
        &[error("{ id: string }"), error("{ id: string }[]")],
    );
}

/// Behind the name they're the same mistake, and the next parameter is read as ever.
#[test]
fn the_tree_of_a_parameter_with_its_fields_behind_the_name() {
    let input = "function void f(user: { name: string }, number n) { g(user.name) }\n";
    let fields = "{ name: string }";
    assert_parse(
        "fields_behind_the_name_of_a_parameter",
        Entry::File,
        input,
        &[no_record(at(input, fields, 0).start, fields)],
    );
}
