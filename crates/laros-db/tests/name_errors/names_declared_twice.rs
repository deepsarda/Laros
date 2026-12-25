//! "A parameter, a local, a loop variable or a name bound by a pattern can't take a name that's
//! declared around it, all the way out to the file's top-level names and imports" (Language
//! specification → Declarations → Scope, rule 3). The second declaration's error is the one: a
//! use in its scope may mean either, so `lib.nope()` there says nothing about what `lib` imports.
//! Outside that scope it's looked up as ever.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F005, F044, F049},
};

use crate::{Expected, assert_errors, error};

const LIB: (&str, &str) = (
    "lib/b.lr",
    "function void make() { }\nnewtype UserId(string)\n",
);

fn declared(name: &str, first: impl Into<Arg>) -> Expected {
    error(F005 { name, first })
}

fn lib_again() -> Expected {
    declared("lib", NoteId::ImportedFrom.with(["./b", "lib/a.lr:1"]))
}

fn no_nope() -> Expected {
    error(F044::OtherNames {
        file: "lib/b.lr",
        name: "nope",
        names: NoteId::BareNames.with(["make", "UserId"]),
    })
}

/// Asserts the errors of a file that imports [`LIB`] whole, as `lib`, before `marked`.
#[track_caller]
fn assert_errors_beside_lib(marked: &str, expected: &[Expected]) {
    let src = format!("import * as lib from \"./b\"\n{marked}");
    assert_errors(&[LIB, ("lib/a.lr", &src)], expected);
}

#[test]
fn a_parameter_named_like_an_import_is_the_one_error_in_its_function() {
    assert_errors_beside_lib(
        concat!(
            "function void f(string «lib») { log.info(lib); lib.nope() }\n",
            "function void g() { lib.make(); lib.«nope»() }\n",
        ),
        &[lib_again(), no_nope()],
    );
    assert_errors_beside_lib(
        concat!(
            "function void f(List<string> l) {\n",
            "  log.info(l.map((string «lib») => lib.nope()))\n",
            "  log.info(l.map((string x) => lib.«nope»()))\n",
            "}\n",
        ),
        &[lib_again(), no_nope()],
    );
}

#[test]
fn a_local_named_like_an_import_is_the_one_error_to_the_end_of_its_block() {
    assert_errors_beside_lib(
        concat!(
            "function void f() {\n",
            "  if (true) {\n",
            "    number «lib» = 1\n",
            "    log.info(lib)\n",
            "    lib.nope()\n",
            "    if (true) { lib.nope() }\n",
            "  }\n",
            "  lib.«nope»()\n",
            "}\n",
        ),
        &[lib_again(), no_nope()],
    );
}

#[test]
fn a_loop_variable_named_like_an_import_is_the_one_error_in_its_loop() {
    assert_errors_beside_lib(
        concat!(
            "function void f(List<string> l) {\n",
            "  for (string «lib» of l) { lib.nope() }\n",
            "  lib.«nope»()\n",
            "}\n",
        ),
        &[lib_again(), no_nope()],
    );
}

#[test]
fn a_patterns_name_like_an_import_is_the_one_error_in_its_arm() {
    assert_errors_beside_lib(
        concat!(
            "union U = A(string x) | B(string x)\n",
            "function void f(U u) {\n",
            "  match (u) {\n",
            "    A(«lib») => lib.nope()\n",
            "    B(x) => lib.«nope»()\n",
            "  }\n",
            "  match (u) { «lib» => lib.nope() }\n",
            "}\n",
        ),
        &[lib_again(), no_nope(), lib_again()],
    );
}

/// The patterns of one arm bind one set of names, so the name is declared once, at the first.
#[test]
fn a_name_in_each_pattern_of_an_arm_is_one_error() {
    assert_errors_beside_lib(
        concat!(
            "union U = A(string x) | B(string x)\n",
            "function void f(U u) {\n",
            "  match (u) { A(«lib») | B(lib) => lib.nope() }\n",
            "  match (u) { A(x) | B(x) => log.info(x) }\n",
            "}\n",
        ),
        &[lib_again()],
    );
}

#[test]
fn a_file_level_name_like_an_import_is_the_one_error_all_through_the_file() {
    for (path, declaration) in [
        ("lib/a.lr", "function void «lib»() { }\n"),
        ("lib/a.lr", "number «lib» = 1\n"),
        ("lib/a.server.lr", "metric number «lib»\n"),
    ] {
        let src = format!(
            "import * as lib from \"./b\"\n{declaration}function void f() {{ lib.nope(); lib.make() }}\n"
        );
        let again = declared(
            "lib",
            NoteId::ImportedFrom.with([Arg::from("./b"), Arg::from(format!("{path}:1"))]),
        );
        assert_errors(&[LIB, (path, &src)], &[again]);
    }
}

/// `lib.UserId` is a type, which no local can be, so it's the import's, and its own mistake.
#[test]
fn a_type_reached_through_the_import_is_an_error_of_its_own() {
    assert_errors_beside_lib(
        concat!(
            "function void f() {\n",
            "  number «lib» = 1\n",
            "  «lib.UserId» x = 1\n",
            "}\n",
        ),
        &[
            lib_again(),
            error(F049 {
                name: "lib.UserId",
                fix: NoteId::ImportItFrom.with(["UserId", "./b"]),
            }),
        ],
    );
}

#[test]
fn a_name_declared_twice_with_no_import_is_the_one_error_too() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "number tax = 1\n",
                "function void f(number a, string «a») { log.info(a) }\n",
                "function void g(List<string> a) { for (string «a» of a) { log.info(a) } }\n",
                "function void h() { number «tax» = 2; log.info(tax) }\n",
            ),
        )],
        &[
            declared("a", NoteId::ParameterOf.with(["f"])),
            declared("a", NoteId::ParameterOf.with(["g"])),
            declared(
                "tax",
                NoteId::DeclaredAt.with([Arg::from(NoteId::AConstant), Arg::from("lib/a.lr:1")]),
            ),
        ],
    );
}
