//! TypeScript's imports of types alone: `import { type A } from "./b"`, `import type { A }` and
//! `import type A`. Laros imports a type by its name alone, so the word is one error, and each
//! name after it counts as imported. Every other name of the file is looked up as ever.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F028, S156},
};

use crate::names_in_other_files::Missing;
use crate::{Expected, assert_errors, assert_no_errors, error, no_type, unknown};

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

/// The word `type` before `name` in the braces.
fn type_before(name: &str) -> Expected {
    error(S156 {
        word: "type",
        fix: NoteId::WriteOneLike.with([
            Arg::from(NoteId::TheNameAlone),
            Arg::from(format!("{{ {name} }}")),
        ]),
    })
}

/// The words `import type`, where `import {names}` is meant.
fn import_type(names: &str) -> Expected {
    error(S156 {
        word: "import type",
        fix: NoteId::WriteOneLike.with([
            Arg::from(NoteId::ImportAlone),
            Arg::from(format!("import {names} from \"…\"")),
        ]),
    })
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
        &[type_before("A"), no_type("Nope"), left_out("B")],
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
        &[
            type_before("A"),
            type_before("C"),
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
            import_type("{ A, B as Bee }"),
            no_type("Nope"),
            left_out("C"),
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
            error(F028::OtherNames {
                name: "Zed",
                file: "lib/b.lr",
                names: NoteId::BareNames.with(["A", "B", "C"]),
            }),
            error(F028::OtherNames {
                name: "Zoo",
                file: "lib/b.lr",
                names: NoteId::BareNames.with(["A", "B", "C"]),
            }),
            type_before("Zoo"),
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
