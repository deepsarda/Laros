//! A function among the fields of a record, as a class has its methods. "`class User { … }`" is "`record User {
//! … }` for its data, and `impl User { … }` for its methods" (Language specification → Declarations), so
//! it's one error at the function's header, and the record keeps the fields around it.

use laros_diagnostics::messages::S109;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over `header`, up to the name `label`.
fn no_function_in(record: &str, header: &str, start: usize) -> Diag {
    let message = S109::Function {
        name: "label",
        record,
    };
    diag(message, start..start + header.len(), header)
}

#[test]
fn the_tree_of_a_record_with_a_function_between_its_fields() {
    let input = concat!(
        "record User {\n",
        "  string name\n",
        "  function string label() { return self.name }\n",
        "  number age\n",
        "}\n",
    );
    let header = "function string label";
    let error = no_function_in("User", header, at(input, header, 0).start);
    assert_parse("a_function_in_a_record", Entry::File, input, &[error]);
}

/// Each way to write its header, up to its name, and what follows that.
const FUNCTIONS: [(&str, &str); 6] = [
    ("function string label", "() { return self.name }"),
    ("function string label", "()"),
    ("string label", "() { return self.name }"),
    ("List<string> label", "(number n) { return [] }"),
    ("public string label", "()\n  {\n    return name;\n  }"),
    ("label", "(): string { return this.name; }"),
];

#[test]
fn the_fields_around_a_function_in_a_record_stay() {
    let places = [
        "record User {\n  string name\n  §\n  number age\n}\nnumber n = 1\n",
        "record User { string name; §; number age }\nnumber n = 1\n",
        "record User {\n  §\n}\nnumber n = 1\n",
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (header, rest) in FUNCTIONS {
            let function = format!("{header}{rest}");
            let error = |start| no_function_in("User", header, start);
            wrong.extend(differs(
                (Entry::File, place),
                &function,
                "boolean ok",
                error,
            ));
        }
    }
    assert_none(&wrong, places.len() * FUNCTIONS.len());
}

/// Nothing says that a getter has to go into an `impl`. It's an error all the same, and none of it gets lost.
#[test]
fn a_getter_in_a_record_is_an_error() {
    let input = "record User {\n  string name\n  get label() { return this.name; }\n}\n";
    assert_ne!(check(Entry::File, input).diags, []);
}
