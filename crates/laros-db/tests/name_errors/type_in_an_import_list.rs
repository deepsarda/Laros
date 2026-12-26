//! TypeScript's imports of types alone: `import { type A } from "./b"`, `import type { A }` and
//! `import type A`. Laros imports a type by its name alone, so the word is one error, and each
//! name after it counts as imported. Every other name of the file is looked up as ever.

use laros_diagnostics::words::Place;

use crate::names_in_other_files::Missing;
use crate::{
    Expected, assert_errors, assert_no_errors, no_type, not_in_file, of_word, unknown_component,
    unknown_function,
};

const TYPES: (&str, &str) = (
    "lib/b.lr",
    concat!(
        "record A { string id }\n",
        "record B { string id }\n",
        "record C { string id }\n",
    ),
);

/// The type `name`, which the import leaves out, though the file it names declares it.
fn left_out(name: &str) -> Expected {
    Missing::Type.told_of(name, &[TYPES.0])
}

/// The word `type` before a name in the braces.
fn type_before_a_name() -> Expected {
    of_word("type", Place::Import).rewritten_with(" ", "")
}

fn import_type() -> Expected {
    of_word("import type", Place::Import).rewritten_as("import")
}

#[test]
fn a_name_after_type_counts_as_imported_and_no_other_does() {
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                concat!(
                    "import { «type» A } from \"./b\"\n",
                    "function void f(A a, List<A> all, «Nope» n, «B» b) { }\n",
                ),
            ),
        ],
        &[
            type_before_a_name(),
            no_type("Nope"),
            left_out("B").inserting("B, ", "type A"),
        ],
    );
}

#[test]
fn the_names_beside_it_are_imported_as_ever() {
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                concat!(
                    "import { B, «type» A, C } from \"./b\"\n",
                    "function void f(A a, B b, C c, «Nope» n) { }\n",
                ),
            ),
        ],
        &[type_before_a_name(), no_type("Nope")],
    );
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                concat!(
                    "import { «type» A, B,\n  «type» C as See } from \"./b\"\n",
                    "function void f(A a, B b, See c, «C» d) { }\n",
                ),
            ),
        ],
        &[
            type_before_a_name(),
            type_before_a_name(),
            Missing::Type.called("C", "See", TYPES.0),
        ],
    );
}

#[test]
fn every_name_after_import_type_counts_as_imported_and_no_other_does() {
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.component.lr",
                concat!(
                    "«import type» { A, B as Bee } from \"./b\"\n",
                    "function void f(A a, Bee b, «Nope» n, «C» c) { «foo»(a) }\n",
                    "component P() { <«Card» /> }\n",
                ),
            ),
        ],
        &[
            import_type(),
            no_type("Nope"),
            left_out("C").inserting("C, ", "A, B as Bee"),
            unknown_function("foo"),
            unknown_component("Card"),
        ],
    );
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                concat!(
                    "«import type» Chart from \"chart.js\"\n",
                    "«import type» * as d3 from \"d3\"\n",
                    "function void f(Chart a, d3.Axis b, «Nope» n) { }\n",
                ),
            ),
        ],
        &[import_type(), import_type(), no_type("Nope")],
    );
}

/// The word is the mistake of how the import is written, and what it names is checked as ever.
#[test]
fn a_misspelled_name_after_type_is_still_no_export() {
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                concat!(
                    "«import type» { «Zed» } from \"./b\"\n",
                    "import { ««type» Zoo» } from \"./b\"\n",
                    "function void f(Zed a, Zoo b) { }\n",
                ),
            ),
        ],
        &[
            import_type(),
            not_in_file("lib/b.lr", "Zed", &["A", "B", "C"]),
            not_in_file("lib/b.lr", "Zoo", &["A", "B", "C"]),
            type_before_a_name(),
        ],
    );
}

#[test]
fn an_import_named_type_is_imported_by_its_name() {
    assert_no_errors(&[
        ("lib/b.lr", "function void type() { }\n"),
        (
            "lib/a.lr",
            concat!(
                "import { type } from \"./b\"\n",
                "import { type as kind } from \"./b\"\n",
                "function void f() { type(); kind() }\n",
            ),
        ),
        (
            "lib/c.lr",
            "import type from \"some-package\"\nfunction void f() { type() }\n",
        ),
    ]);
}
