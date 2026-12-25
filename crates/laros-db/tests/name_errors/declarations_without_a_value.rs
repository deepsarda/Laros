//! A declaration that stops after its name, `Hello there`, may be no declaration at all: what's
//! missing after the name is its one error, and a type in it that's declared nowhere adds none
//! ("One mistake gives one message": Compiler → 16. Diagnostics, hover and the graph dump). One
//! with a value is a declaration, so its unknown type is reported.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S032, S085, S156},
};

use crate::{Expected, assert_errors, error, expected_found, no_type};

/// The error at the name of a declaration whose type has no value to show, like `Hello`.
fn no_value(name: &str) -> Expected {
    error(S085 { name })
}

fn has_no(word: &str, like: &str) -> Expected {
    error(S156 {
        word,
        fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from(like)]),
    })
}

#[test]
fn a_declaration_without_its_value_has_no_error_for_its_unknown_type() {
    assert_errors(
        &[(
            "lib/a.store.lr",
            concat!(
                "Hello «there»\n",
                "List<Hello> «all»\n",
                "function void f() {\n",
                "  Hello «a»\n",
                "  List<Hello> «b»\n",
                "  Hello? «c»\n",
                "  Hello<World> «d»\n",
                "  Hello.World «e»\n",
                "  (Hello) => World «g»\n",
                "  mut Hello «h»\n",
                "}\n",
                "store Saved {\n",
                "  mut Hello «m»\n",
                "  derived Hello «n»\n",
                "  Hello «o»\n",
                "}\n",
            ),
        )],
        &[
            no_value("there"),
            error(S032 {
                declaration: "all",
                start: "List<Hello> all",
                value: "[]",
            }),
            no_value("a"),
            error(S032 {
                declaration: "b",
                start: "List<Hello> b",
                value: "[]",
            }),
            error(S032 {
                declaration: "c",
                start: "Hello? c",
                value: "null",
            }),
            no_value("d"),
            no_value("e"),
            no_value("g"),
            no_value("h"),
            no_value("m"),
            no_value("n"),
            no_value("o"),
        ],
    );
}

#[test]
fn a_declaration_with_its_value_reports_its_unknown_type() {
    assert_errors(
        &[
            (
                "lib/a.lr",
                concat!(
                    "«Hello» there = 1\n",
                    "function void f() {\n",
                    "  «Hello» a = 1\n",
                    "  List<«Hello»> b = []\n",
                    "  mut «Hello»? c = null\n",
                    "  Hello «d»\n",
                    "  «Hello» e = 1\n",
                    "}\n",
                ),
            ),
            // The one declaration that needs no value: its field starts out empty.
            (
                "lib/a.component.lr",
                "component C() {\n  url mut «Hello»? q\n  <p>a</p>\n}\n",
            ),
        ],
        &[
            no_type("Hello"),
            no_type("Hello"),
            no_type("Hello"),
            no_type("Hello"),
            no_value("d"),
            no_type("Hello"),
            no_type("Hello"),
        ],
    );
}

/// "The type of a declaration that stops before its `=` … says so itself, and a name in it that's
/// found nowhere has no error of its own" (Compiler → 10. The front end → Bodies). A `ref` has no
/// `=` to miss.
#[test]
fn a_mount_without_its_equals_sign_has_no_error_for_its_unknown_type_and_a_ref_has() {
    let body = |declaration: &str| format!("component C() {{\n  {declaration}\n  <p>a</p>\n}}\n");
    for (declaration, expected) in [
        (
            "mount Hello a«» 1",
            expected_found(NoteId::Quoted.with(["="]), "1"),
        ),
        (
            "mount List<Hello> a«» 1",
            expected_found(NoteId::Quoted.with(["="]), "1"),
        ),
        ("mount «Hello» a = 1", no_type("Hello")),
        ("ref «Hello» a", no_type("Hello")),
    ] {
        println!("{declaration}");
        assert_errors(&[("lib/a.component.lr", &body(declaration))], &[expected]);
    }
}

/// With nothing after its name, what stands below it is no value.
#[test]
fn a_mount_with_nothing_after_its_name_has_no_error_for_its_unknown_type() {
    for body in [
        "\n  §\n  <p>a</p>\n",
        "\n  § <!-- why -->\n  <p>a</p>\n",
        "\n  <p>a</p>\n  §\n",
        " §; <p>a</p> ",
    ] {
        for (declaration, expected) in [
            ("mount Hello «a»", no_value("a")),
            (
                "mount List<Hello> «a»",
                error(S032 {
                    declaration: "a",
                    start: "mount List<Hello> a",
                    value: "[]",
                }),
            ),
            (
                "mount Hello? «a»",
                error(S032 {
                    declaration: "a",
                    start: "mount Hello? a",
                    value: "null",
                }),
            ),
        ] {
            let file = format!("component C() {{{}}}\n", body.replace('§', declaration));
            println!("{file}");
            assert_errors(&[("lib/a.component.lr", &file)], &[expected]);
        }
    }
}

/// The advice has a value, "since what the advice writes has to compile", and it's "`…` where the
/// type has none" that's empty (Declarations → Scope).
#[test]
fn a_declaration_of_another_language_without_its_value_is_one_error_too() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "«let» Hello there\n",
                "«const» Hello all\n",
                "«var» x: Hello\n",
                "«let» «Hello» y = 1\n",
                "function void f() {\n",
                "  «let» Hello a\n",
                "  «let» b: Hello\n",
                "  «let» c: «Hello» = 1\n",
                "  log.info(there); log.info(x); log.info(a); log.info(b)\n",
                "}\n",
            ),
        )],
        &[
            has_no("let", "Hello there = …"),
            has_no("const", "Hello all = …"),
            has_no("var", "Hello x = …"),
            has_no("let", "Hello y = 1"),
            no_type("Hello"),
            has_no("let", "mut Hello a = …"),
            has_no("let", "mut Hello b = …"),
            has_no("let", "mut Hello c = 1"),
            no_type("Hello"),
        ],
    );
}
