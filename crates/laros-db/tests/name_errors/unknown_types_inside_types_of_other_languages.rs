//! "A type's name from another language gets an error that says what Laros has for it", which "marks the
//! name alone", and what it holds is a type as ever: one that's declared nowhere is still "no type
//! named", with an error of its own at its place. "A type of yours with such a name is found first, as
//! ever" (Language specification → Declarations → Scope).

use laros_diagnostics::{NoteId, messages::S152};

use crate::generic_types_of_other_languages::errors_of_names;
use crate::{Expected, assert_errors, assert_no_errors, error, no_foreign_type, no_type};

const PATH: &str = "lib/a.lr";

/// `S152`, for a type written as TypeScript does.
fn as_in_typescript(written: &str, laros: &str) -> Expected {
    error(S152 {
        found: written,
        fix: NoteId::WriteType.with([laros]),
    })
}

/// Types of other languages around `§`, with each of their names marked.
const AROUND: [&str; 11] = [
    "«Array»<§>",
    "«Vec»<§>",
    "«HashSet»<§>",
    "«HashMap»<§, «int»>",
    "«Record»<string, §>",
    "«Readonly»<§>",
    "«Readonly»<§, «Vec»<«int»>>",
    "«Vec»<«Readonly»<§>>",
    "«Promise»<§>",
    "«React.FC»<§>",
    "«FC»<§>",
];

/// Where a type stands by itself, and inside another.
const PLACES: [&str; 5] = [
    "function void f(§ a) { }\n",
    "function § f() { return f() }\n",
    "record R { § a; string b }\n",
    "union U = A(§ a) | B\n",
    "function void f(List<Map<string, §>> l) { }\n",
];

#[test]
fn an_unknown_type_inside_one_of_another_language_has_an_error_of_its_own() {
    for around in AROUND {
        let marked = around.replace('§', "«Ordr»");
        for place in PLACES {
            let file = place.replace('§', &marked);
            println!("{file}");
            assert_errors(&[(PATH, &file)], &errors_of_names(&marked));
        }
    }
}

#[test]
fn a_declared_type_inside_one_of_another_language_has_no_error() {
    for around in AROUND {
        let marked = around.replace('§', "Order");
        for place in PLACES {
            let file = format!(
                "{}record Order {{ number n }}\n",
                place.replace('§', &marked)
            );
            println!("{file}");
            assert_errors(&[(PATH, &file)], &errors_of_names(&marked));
        }
    }
}

/// The parser refuses `Ordr[]` and `Ordr | null` whole, so that's the one error until it's mended.
#[test]
fn an_unknown_type_in_typescripts_marks_is_reported_once_the_marks_are_mended() {
    for (written, laros) in [("§[]", "List<§>"), ("§ | null", "§?")] {
        for place in PLACES {
            for name in ["Ordr", "Order"] {
                let [written, laros] = [written, laros].map(|text| text.replace('§', name));
                let declared = "record Order { number n }\n";
                let file = place.replace('§', &format!("«{written}»"));
                println!("{file}");
                assert_errors(
                    &[(PATH, &format!("{file}{declared}"))],
                    &[as_in_typescript(&written, &laros)],
                );
            }
            let mended = place.replace('§', &laros.replace('§', "«Ordr»"));
            assert_errors(&[(PATH, &mended)], &[no_type("Ordr")]);
            let right = place.replace('§', &laros.replace('§', "Order"));
            assert_no_errors(&[(PATH, &format!("{right}record Order {{ number n }}\n"))]);
        }
    }
}

/// A type of the file's own is found inside another language's too, and so is a type parameter.
#[test]
fn a_type_of_yours_with_the_name_of_one_of_reacts_is_found_inside_another_languages() {
    for name in [
        "ChangeEvent",
        "FormEvent",
        "ReactNode",
        "FC",
        "CSSProperties",
    ] {
        let own = [no_foreign_type("Array")];
        let declared = format!("record {name} {{ string s }}\n");
        assert_errors(
            &[(
                PATH,
                &format!("function void f(«Array»<{name}> a) {{ }}\n{declared}"),
            )],
            &own,
        );
        assert_errors(
            &[
                ("lib/b.lr", &declared),
                (
                    PATH,
                    &format!(
                        "import {{ {name} }} from \"./b\"\nfunction void f(«Array»<{name}> a) {{ }}\n"
                    ),
                ),
            ],
            &own,
        );
        assert_errors(
            &[(
                PATH,
                &format!("function void f<{name}>(«Array»<{name}> a) {{ }}\n"),
            )],
            &own,
        );
    }
}
