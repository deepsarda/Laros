//! "A name is made of the letters `a` to `z` and `A` to `Z`, digits and `_`" (Language specification
//! → Lexical structure → Names, rule 1), so a declared name with any other letter is one error, at
//! the name. Its first letter's case is no second one: the advice about that rewrites the name, and
//! this one has to be written anew.

use laros_diagnostics::messages::S013;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `name`, which starts at `start`.
fn no_name(start: usize, name: &str) -> Diag {
    let at = start..start + name.len();
    diag(S013::OtherLetters { found: name }, at, name)
}

/// Names whose first letter is right for a value, right for a type, or neither's. Reading the first letter of
/// `A_É` once ended the parser with a panic.
const NAMES: [&str; 5] = ["größe", "A_É", "É_A", "X_日本", "é"];

/// Declarations with `§` for a name, and the name in its place that's right.
const DECLARATIONS: [(Entry, &str, &str); 8] = [
    (
        Entry::File,
        "export string § = \"a\"\nrecord Below { string s }\n",
        "a",
    ),
    (
        Entry::File,
        "function void g(number § = 1, string b) { }\n",
        "a",
    ),
    (Entry::File, "record § {\n  string a\n  string b\n}\n", "A"),
    (Entry::File, "record R {\n  string §\n  string b\n}\n", "a"),
    (Entry::File, "union U = §(string a) | Two\n", "A"),
    (
        Entry::File,
        "component §() { <p>a</p> }\nrecord Below { string s }\n",
        "A",
    ),
    (Entry::Body, "for (Todo § of l) { g() }\nz = 1\n", "a"),
    (Entry::File, "tokens { color { a: 4px, §: 8px } }\n", "b"),
];

#[test]
fn a_declared_name_with_another_letter_is_one_error_whatever_its_first_letter() {
    let mut wrong = Vec::new();
    for (entry, text, right) in DECLARATIONS {
        for name in NAMES {
            wrong.extend(differs((entry, text), name, right, |start| {
                no_name(start, name)
            }));
        }
    }
    assert_none(&wrong, DECLARATIONS.len() * NAMES.len());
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
