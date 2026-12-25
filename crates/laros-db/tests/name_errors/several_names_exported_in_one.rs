//! `export number a = 1, b = 2`: "a declaration declares one name, and this one declares several" is its
//! one error, "and every name counts as declared", with "`export` on each line where the file takes one"
//! (Language specification → Declarations → The order of parts). So every name is there for the file that
//! imports it, as it is once the advice is followed. Of names with no `export`, each is as private as
//! ever.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F029, S156, S182},
};

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

fn several(fix: impl Into<Arg>) -> Expected {
    error(S182 { fix })
}

fn no_const(fix: impl Into<Arg>) -> Expected {
    error(S156 { word: "const", fix })
}

fn no_let(fix: impl Into<Arg>) -> Expected {
    error(S156 { word: "let", fix })
}

fn private(name: &str, shared: &str) -> Expected {
    error(F029 {
        name,
        file: "lib/a.server.lr",
        fix: NoteId::OrImportShared.with([
            Arg::from(NoteId::MarkExportForServerFiles),
            NoteId::NamesAfterColon.with([shared]),
        ]),
    })
}

#[test]
fn each_name_of_several_exported_in_one_can_be_imported() {
    let functions = NoteId::WriteEachDeclaration.with([
        "export function number a(number n) { … }",
        "export function number b(number n) { … }",
    ]);
    for (written, expected) in [
        (
            "export «number a = 1, b = 2»\n",
            several(
                NoteId::WriteEachDeclaration.with(["export number a = 1", "export number b = 2"]),
            ),
        ),
        (
            "export «int a = 1, b = 2»\n",
            several(
                NoteId::WriteEachDeclaration.with(["export number a = 1", "export number b = 2"]),
            ),
        ),
        (
            "export «String a = \"x\", b = \"y\"»\n",
            several(
                NoteId::WriteEachDeclaration
                    .with(["export string a = \"x\"", "export string b = \"y\""]),
            ),
        ),
        (
            "export «const a = 1, b = 2»\n",
            no_const(
                NoteId::WriteEachDeclaration.with(["export number a = 1", "export number b = 2"]),
            ),
        ),
        (
            "export «let a: number = 1, b: number = 2»\n",
            no_let(
                NoteId::WriteEachDeclaration.with(["export number a = 1", "export number b = 2"]),
            ),
        ),
        (
            "export «const a = (n: number) => n, b = (n: number) => n»\n",
            no_const(functions),
        ),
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
                &[expected.clone(), unknown("wrong1", None)],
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
    let functions = NoteId::WriteEachDeclaration.with([
        "function number a(number n) { … }",
        "function number b(number n) { … }",
    ]);
    assert_errors(
        &[
            (
                "lib/a.server.lr",
                concat!(
                    "«const a = (n: number) => n, b = (n: number) => n»\n",
                    "export function number c() { return 1 }\n",
                ),
            ),
            (
                "lib/b.server.lr",
                "import { «a», «b», c } from \"./a.server\"\nfunction void f() { log.info(a, b, c) }\n",
            ),
        ],
        &[no_const(functions), private("a", "c"), private("b", "c")],
    );
    let numbers = NoteId::WriteEachDeclaration.with(["export number a = 1", "export number b = 2"]);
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
        &[several(numbers), private("c", "a, b")],
    );
}
