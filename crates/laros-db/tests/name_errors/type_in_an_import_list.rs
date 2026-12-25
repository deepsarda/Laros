//! TypeScript's imports of types alone: `import { type A } from "./b"`, `import type { A }` and
//! `import type A`. Laros imports a type by its name alone, so the word is one error, and each
//! name after it counts as imported. Every other name of the file is looked up as ever.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, no_type, unknown};

const TYPES: (&str, &str) = (
    "lib/b.lr",
    concat!(
        "export record A { string id }\n",
        "export record B { string id }\n",
        "export record C { string id }\n",
    ),
);

/// The word `type` before `name` in the braces.
fn type_before(name: &str) -> Expected {
    error(
        Code::S156,
        "Laros has no `type`",
        &format!("Write the name alone, like {{ {name} }}."),
    )
}

/// The words `import type`, where `import {names}` is meant.
fn import_type(names: &str) -> Expected {
    error(
        Code::S156,
        "Laros has no `import type`",
        &format!("Write `import` alone, like import {names} from \"…\"."),
    )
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
        &[type_before("A"), no_type("Nope"), no_type("B")],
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
        &[type_before("A"), no_type("Nope")],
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
        &[type_before("A"), type_before("C"), no_type("C")],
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
                    "component P() { «<Card />» }\n",
                ),
            ),
        ],
        &[
            import_type("{ A, B as Bee }"),
            no_type("Nope"),
            no_type("C"),
            unknown("foo", None),
            unknown("Card", None),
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
        &[
            import_type("Chart"),
            import_type("* as d3"),
            no_type("Nope"),
        ],
    );
}

/// The word is the mistake of how the import is written, and what it names is checked as ever.
#[test]
fn a_misspelled_name_after_type_is_still_no_export() {
    let no_export = |name: &str, fix: &str| {
        error(
            Code::F028,
            &format!("lib/b.lr declares no {name}"),
            &format!("It shares A, B and C.{fix}"),
        )
    };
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
            import_type("{ Zed }"),
            no_export("Zed", ""),
            no_export("Zoo", ""),
            type_before("Zoo"),
        ],
    );
}

#[test]
fn an_import_named_type_is_imported_by_its_name() {
    assert_no_errors(&[
        ("lib/b.lr", "export function void type() { }\n"),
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
