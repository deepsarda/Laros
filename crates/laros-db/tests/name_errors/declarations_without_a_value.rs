//! A declaration that stops after its name, `Hello there`, may be no declaration at all: what's
//! missing after the name is its one error, and a type in it that's declared nowhere adds none
//! ("One mistake gives one message": Compiler → 16. Diagnostics, hover and the graph dump). One
//! with a value is a declaration, so its unknown type is reported.

use laros_diagnostics::words::Place;

use crate::{Expected, assert_errors, no_sign, no_type, no_value, no_value_at_the_top, of_word};

/// The error of the row that `let`, `const` or `var` has.
fn not_needed(word: &str) -> Expected {
    of_word(word, Place::Statement)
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
            no_value_at_the_top("Hello there", None),
            no_value_at_the_top("List<Hello> all", Some("[]")),
            no_value("Hello a", None),
            no_value("List<Hello> b", Some("[]")),
            no_value("Hello? c", Some("null")),
            no_value("Hello<World> d", None),
            no_value("Hello.World e", None),
            no_value("(Hello) => World g", None),
            no_value("mut Hello h", None),
            no_value("mut Hello m", None),
            no_value("derived Hello n", None),
            no_value("Hello o", None),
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
            no_value("Hello d", None),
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
        ("mount Hello a«» 1", no_sign("=", "a").rewritten_as(" =")),
        (
            "mount List<Hello> a«» 1",
            no_sign("=", "a").rewritten_as(" ="),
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
            ("mount Hello «a»", no_value("mount Hello a", None)),
            (
                "mount List<Hello> «a»",
                no_value("mount List<Hello> a", Some("[]")),
            ),
            ("mount Hello? «a»", no_value("mount Hello? a", Some("null"))),
        ] {
            let file = format!("component C() {{{}}}\n", body.replace('§', declaration));
            println!("{file}");
            assert_errors(&[("lib/a.component.lr", &file)], &[expected]);
        }
    }
}

/// The word in front is its one error, and only one with a value has another for its unknown type.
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
            not_needed("let"),
            not_needed("const"),
            not_needed("var"),
            not_needed("let"),
            no_type("Hello"),
            not_needed("let"),
            not_needed("let"),
            not_needed("let"),
            no_type("Hello"),
        ],
    );
}
