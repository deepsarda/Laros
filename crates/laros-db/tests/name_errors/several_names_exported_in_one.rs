//! `export number a = 1, b = 2`: "You can only make one variable at a time" is its one error, "and every name
//! counts as declared" (Language specification → Declarations → The order of parts). So every name is there
//! for the file that imports it. Of names with no `export`, each is as private as ever.

use laros_diagnostics::messages::{F029, S182};

use crate::{Expected, assert_errors, assert_no_errors, error, unknown_or_text};

fn private(name: &str) -> Expected {
    error(F029::Export { name })
}

#[test]
fn each_name_of_several_exported_in_one_can_be_imported() {
    for written in [
        "export «number a = 1, b = 2»\n",
        "export «const a = 1, b = 2»\n",
        "export «let a: number = 1, b: number = 2»\n",
        "export «const a = (n: number) => n, b = (n: number) => n»\n",
    ] {
        for kind in ["server", "client"] {
            println!("{written} in a file of the {kind}'s");
            let reader = format!(
                "import {{ a, b }} from \"./a.{kind}\"\nfunction void f() {{ log.info(a, b, «wrong1») }}\n"
            );
            assert_errors(
                &[
                    (&format!("lib/a.{kind}.lr"), written),
                    (&format!("lib/b.{kind}.lr"), &reader),
                ],
                &[error(S182 {}), unknown_or_text("wrong1")],
            );
        }
    }
}

#[test]
fn a_declaration_for_each_exported_name_has_no_error() {
    for kind in ["server", "client"] {
        println!("in a file of the {kind}'s");
        assert_no_errors(&[
            (
                &format!("lib/a.{kind}.lr"),
                "export number a = 1\nexport function number b(number n) { return n }\n",
            ),
            (
                &format!("lib/b.{kind}.lr"),
                &format!(
                    "import {{ a, b }} from \"./a.{kind}\"\nfunction void f() {{ log.info(b(a)) }}\n"
                ),
            ),
        ]);
    }
}

#[test]
fn a_name_with_no_export_beside_several_exported_or_of_several_is_private() {
    assert_errors(
        &[
            (
                "lib/a.server.lr",
                concat!(
                    "«const a = (n: number) => n, b = 2»\n",
                    "export function number c() { return 1 }\n",
                ),
            ),
            (
                "lib/b.server.lr",
                "import { «a», «b», c } from \"./a.server\"\nfunction void f() { log.info(a, b, c) }\n",
            ),
        ],
        &[
            error(S182 {}),
            private("a"),
            error(F029::Value { name: "b" }),
        ],
    );
    assert_errors(
        &[
            (
                "lib/a.server.lr",
                "export «number a = 1, b = 2»\nfunction number c() { return 1 }\n",
            ),
            (
                "lib/b.server.lr",
                "import { a, b, «c» } from \"./a.server\"\nfunction void f() { log.info(a, b, c) }\n",
            ),
        ],
        &[error(S182 {}), private("c")],
    );
}
