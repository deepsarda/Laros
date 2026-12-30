//! A declaration that lost its own name to an error, like `mut number = 0`, still stands in its
//! scope, and an unknown name there may be the one it lost. "While a declaration the name could
//! mean has lost its own name to an error …, an unknown name in its scope gets no error of its
//! own: the lost name's error is the one" (Compiler → 10. The front end → Scopes inside a body,
//! item 4). A name it couldn't mean, out of its scope or of another kind, is reported as ever.

use laros_diagnostics::{
    NoteId,
    messages::{S007, S013, S020, S021, S067, S095, S160, S171, S181, T029},
};

use super::names_in_other_files::assert_shown;
use crate::{
    Expected, assert_errors, error, no_function_name, no_name_after, no_type, not_in_file,
    not_laros, only_a_type, unknown, unknown_component, unknown_function, unknown_or_text,
};

fn keyword(word: &str) -> Expected {
    error(S095 { name: word })
}

fn digit(written: &str) -> Expected {
    error(S013::StartsWithADigit {
        found: written,
        example: "item2",
    })
}

#[track_caller]
fn assert_errors_in(path: &str, marked: &str, expected: &[Expected]) {
    assert_errors(
        &[
            (
                "lib/b.lr",
                "record A { string id }\nrecord C { string id }\n",
            ),
            (path, marked),
        ],
        expected,
    );
}

#[test]
fn a_local_without_its_name_silences_unknown_values_to_the_end_of_its_block() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function number f() {\n",
            "  mut number«» = 0\n",
            "  number m = n + 1\n",
            "  log.info(() => n)\n",
            "  return m + n\n",
            "}\n",
            "function number g() { return «n» }\n",
        ),
        &[only_a_type("variable"), unknown_or_text("n")],
    );
    assert_errors_in(
        "lib/a.lr",
        "function void f() { mut number «if» = 0; n }\n",
        &[keyword("if")],
    );
    assert_errors_in(
        "lib/a.lr",
        "function void f() { mut number «5x» = 0; n }\n",
        &[digit("5x")],
    );
}

/// "A name declared in a block is visible from its declaration to the end of the block", so
/// neither a name above it nor one past its block can be the one it lost.
#[test]
fn a_local_without_its_name_silences_nothing_above_it_or_outside_its_block() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function number f() {\n",
            "  number m = «n»\n",
            "  mut number«» = 0\n",
            "  return m\n",
            "}\n",
        ),
        &[unknown("n", None), only_a_type("variable")],
    );
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function number f() {\n",
            "  if (true) { mut number«» = 0; n }\n",
            "  return «n»\n",
            "}\n",
        ),
        &[only_a_type("variable"), unknown_or_text("n")],
    );
}

/// A local's name starts with a lowercase letter, so neither a type nor a capitalized name of
/// JavaScript's can be the one it lost.
#[test]
fn a_local_without_its_name_silences_no_type_and_no_capitalized_name() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function void f() {\n",
            "  mut number«» = 0\n",
            "  «Order» o = «Date.now»(n)\n",
            "}\n",
        ),
        &[
            only_a_type("variable"),
            no_type("Order"),
            not_laros("Date.now"),
        ],
    );
}

#[test]
fn a_parameter_without_its_name_silences_unknown_values_in_its_function() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function number f(number«», number b) { return total + b }\n",
            "function number g() { return «total» }\n",
        ),
        &[only_a_type("parameter"), unknown_or_text("total")],
    );
    assert_errors_in(
        "lib/a.component.lr",
        "component Card(string«», number b) { <p>@{title} @{b}</p> }\n",
        &[only_a_type("parameter")],
    );
}

/// A default sees the parameters before it, an attribute's argument sees them all, and a cleanup
/// the constants of its effect's block, so a name lost there may be the one they read.
#[test]
fn a_parameter_or_a_constant_without_its_name_silences_what_reads_it_from_the_signature() {
    assert_errors_in(
        "lib/a.lr",
        "function void f(number«», number b = other) { }\nfunction void g(number c = «other») { }\n",
        &[only_a_type("parameter"), unknown("other", None)],
    );
    assert_errors_in(
        "lib/a.component.lr",
        concat!(
            "component C(number n) {\n",
            "  effect { number«» = 1; log.info(other) } cleanup { log.info(other) }\n",
            "  effect { log.info(«other») } cleanup { log.info(«other») }\n",
            "  <p>x</p>\n",
            "}\n",
        ),
        &[
            only_a_type("variable"),
            unknown_or_text("other"),
            unknown_or_text("other"),
        ],
    );
}

#[test]
fn a_type_parameter_without_its_name_silences_unknown_types_in_its_declaration() {
    for (list, expected) in [("<«if»>", keyword("if")), ("<«5»>", digit("5"))] {
        let src =
            format!("function T a{list}(T x) {{ T y = x; return «nope» }}\nrecord R {{ «T» x }}\n");
        assert_errors_in(
            "lib/a.lr",
            &src,
            &[expected, unknown_or_text("nope"), no_type("T")],
        );
    }
}

/// A type's name starts with a capital letter and a value's doesn't, so a lost record silences
/// the types alone.
#[test]
fn a_record_without_its_name_silences_unknown_types_in_its_file() {
    assert_errors_in(
        "lib/a.component.lr",
        concat!(
            "record«» { string id }\n",
            "function Todo f(Todo t) { return Toda { id: \"1\" } }\n",
            "function void g() { «nope» }\n",
            "component C() { <«Card» /> }\n",
        ),
        &[
            error(S020::Name {
                kind: "record",
                example: "record Todo { string title }",
            }),
            unknown("nope", None),
            unknown_component("Card"),
        ],
    );
}

#[test]
fn a_function_without_its_name_silences_unknown_values_in_its_scope() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function number«» (number a) { return a }\n",
            "function number g(«Todo» t) { return f(1) }\n",
        ),
        &[no_function_name(), no_type("Todo")],
    );
    assert_errors_in(
        "lib/a.lr",
        "function void «if»() { }\nfunction void g() { foo() }\n",
        &[keyword("if")],
    );
    // One of a component's body is seen in that body alone, above it by its functions.
    assert_errors_in(
        "lib/a.component.lr",
        concat!(
            "component C() {\n",
            "  function number g() { return f(1) }\n",
            "  function number«» (number a) { return a }\n",
            "  <p>@{f(2)}</p>\n",
            "}\n",
            "function number h() { return «f»(3) }\n",
        ),
        &[no_function_name(), unknown_function("f")],
    );
}

/// An import brings in names of every kind and spelling.
#[test]
fn an_import_without_its_names_silences_every_unknown_name_of_the_file() {
    for (import, expected) in [
        ("import { «if» } from \"./b\"", keyword("if")),
        ("import {«» 5 } from \"./b\"", no_name_after("{")),
        ("import {«» } from \"./b\"", no_name_after("{")),
        (
            "import { \"$t\"«» } from \"some-package\"",
            error(S020::Word {
                word: "as",
                place: NoteId::AfterThisText,
            }),
        ),
        ("import«» from \"./b\"", no_name_after("import")),
        ("import { A as«» } from \"./b\"", no_name_after("as")),
        ("import * as «5» from \"./b\"", digit("5")),
    ] {
        let src = format!(
            "{import}\nfunction void f(Todo t) {{ foo(nope) }}\ncomponent C() {{ <Card /> }}\n"
        );
        assert_errors_in("lib/a.component.lr", &src, &[expected]);
    }
}

/// With its names written, a broken import has lost none, so an unknown name is its own error.
#[test]
fn an_import_that_keeps_its_names_silences_nothing() {
    assert_errors_in(
        "lib/a.lr",
        "import { A }«» \"./b\"\nfunction void f(A a) { «nope» }\n",
        &[
            error(S020::Word {
                word: "from",
                place: NoteId::Here,
            })
            .rewritten_as(" from"),
            unknown("nope", None),
        ],
    );
    // An error in the path is its only one.
    for (import, expected) in [
        (
            "import { A } from «\"»./b",
            error(S007::MissingQuote {})
                .inserting("\"", "\nfunction")
                .that_some_mean(),
        ),
        ("import { A } from \"./«@{b}»\"", error(S160::Path {})),
    ] {
        let src = format!("{import}\nfunction void f(A a) {{ «nope» }}\n");
        assert_errors_in("lib/a.lr", &src, &[expected, unknown("nope", None)]);
    }
    // JavaScript's import of a default and of names: the default is what's lost.
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "import «React, { useState }» from \"preact/compat\"\n",
            "function void f() { React.x; useState(); «other»() }\n",
        ),
        &[
            error(S181 {}).rewritten_as("React from \"preact/compat\"\nimport { useState }"),
            unknown_function("other"),
        ],
    );
    assert_errors_in(
        "ui/a.component.lr",
        concat!(
            "import «Chart, { Line }» from \"chart.js\"\n",
            "component Report() { <div><Chart /><«Line» /></div> }\n",
        ),
        &[
            error(S181 {}).rewritten_as("Chart from \"chart.js\"\nimport { Line }"),
            error(T029::FromAPackage {
                tag: "Line",
                from: "chart.js",
            }),
        ],
    );
}

/// The setup statement of a package whose import lost its name isn't one on a name of your own.
#[test]
fn a_setup_statement_on_a_name_an_import_lost_has_no_error() {
    assert_errors_in(
        "lib/a.component.lr",
        concat!(
            "import {«» 5 } from \"chart.js\"\n",
            "Chart.register(1)\n",
            "chart.register(1)\n",
        ),
        &[no_name_after("{")],
    );
}

/// "The alternatives of an or-pattern must bind the same names", and nothing says whether the
/// one with a lost name does. `number` alone would be a case, but `number?` can only be a type.
#[test]
fn a_pattern_without_its_name_silences_unknown_values_in_its_arm() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "union Shape = Circle(number r) | Square(number r) | Rect(number a)\n",
            "function number f(Shape s) {\n",
            "  return match (s) {\n",
            "    Square(r) | Rect(number?«») => r + q\n",
            "    Circle(c) => c + «q»\n",
            "  }\n",
            "}\n",
        ),
        &[no_name_after("?"), unknown("q", None)],
    );
}

/// A page's `head` "may use any value its body declares", so a name lost below it counts there.
#[test]
fn a_value_without_its_name_silences_unknown_values_in_the_head_above_it() {
    assert_errors_in(
        "routes/page.lr",
        concat!(
            "page P() {\n",
            "  head { title: heading }\n",
            "  mut string«» = \"\"\n",
            "  <p>x</p>\n",
            "}\n",
        ),
        &[only_a_type("variable")],
    );
}

/// "One word left over on a line is part of that line's one error, and isn't looked up as a name:
/// in `number x = 30 items`, the error for a second statement on the line is the only one"
/// (Compiler → 10. The front end → The parser → Recovery). Nor is a unit apart from its number,
/// which has an error of its own. The same word on a line of its own is a name like any other.
#[test]
fn a_word_left_over_on_a_line_isnt_looked_up() {
    let second = || error(S067::TwoThings {}).rewritten_in_front(" ", "\n  ");
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function void f() {\n",
            "  number x = 30 «items»\n",
            "  number z = «30 s»\n",
            "  log.info(x) «y»\n",
            "  «s»\n",
            "}\n",
        ),
        &[
            second(),
            error(S171 { right: "30s" }).rewritten_as("30s"),
            second(),
            unknown("s", None),
        ],
    );
}

/// `High <` at a statement's start opens type arguments, so a comparison there is one error, at
/// the `<` that nothing closes. "One mistake gives one message": `High` was never meant as a type, so people
/// aren't told there's none of that name.
#[test]
fn a_comparison_at_a_statement_start_is_its_one_error() {
    let text = "function void f() {\n  High «<» task.priority\n}\n";
    assert_shown(&[("lib/a.lr", text)], &[error(S021::Types {})]);
}

/// What stands where the name goes isn't one, and the value after it is a value all the same: the
/// names in it that are declared are looked up, and so are their members. An unknown one may be
/// the name that's lost.
#[test]
fn the_value_of_a_declaration_whose_name_is_no_name_is_looked_up() {
    let no_member = |name: &str| not_in_file("lib/b.lr", name, &["total"]);
    assert_errors(
        &[
            ("lib/b.lr", "number total = 1\n"),
            (
                "lib/a.lr",
                concat!(
                    "import * as lib from \"./b\"\n",
                    "number «_» = lib.«nope» + quux\n",
                    "function number f(number k) {\n",
                    "  number «_» = lib.«zilch» + k\n",
                    "  string «1a» = lib.total + quux\n",
                    "  return k\n",
                    "}\n",
                ),
            ),
        ],
        &[
            error(S013::Underscore {}),
            no_member("nope"),
            error(S013::Underscore {}),
            no_member("zilch"),
            digit("1a"),
        ],
    );
}
