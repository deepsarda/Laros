//! A declaration that lost its own name to an error, like `mut number = 0`, still stands in its
//! scope, and an unknown name there may be the one it lost. "While a declaration the name could
//! mean has lost its own name to an error …, an unknown name in its scope gets no error of its
//! own: the lost name's error is the one" (Compiler → 10. The front end → Scopes inside a body,
//! item 4). A name it couldn't mean, out of its scope or of another kind, is reported as ever.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, expected_found, no_type, unknown};

/// The error at a token where a declaration's name goes.
fn no_name(found: &str) -> Expected {
    expected_found("a name", found)
}

fn keyword(word: &str) -> Expected {
    error(
        Code::S095,
        &format!("`{word}` is a keyword of the language, so it can't be a name"),
        "Choose another name.",
    )
}

fn digit(written: &str) -> Expected {
    error(
        Code::S107,
        &format!("`{written}` isn't a name: a name can't start with a digit"),
        "Write a name that starts with a letter.",
    )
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
            "  mut number «=» 0\n",
            "  number m = n + 1\n",
            "  log.info(() => n)\n",
            "  return m + n\n",
            "}\n",
            "function number g() { return «n» }\n",
        ),
        &[no_name("="), unknown("n", None)],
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
            "  mut number «=» 0\n",
            "  return m\n",
            "}\n",
        ),
        &[unknown("n", None), no_name("=")],
    );
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function number f() {\n",
            "  if (true) { mut number «=» 0; n }\n",
            "  return «n»\n",
            "}\n",
        ),
        &[no_name("="), unknown("n", None)],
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
            "  mut number «=» 0\n",
            "  «Order» o = «Date».now(n)\n",
            "}\n",
        ),
        &[
            no_name("="),
            no_type("Order"),
            error(Code::F008, "Laros has no `Date`", "Use `time.now()`."),
        ],
    );
}

#[test]
fn a_parameter_without_its_name_silences_unknown_values_in_its_function() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function number f(number«,» number b) { return a + b }\n",
            "function number g() { return «a» }\n",
        ),
        &[no_name(","), unknown("a", None)],
    );
    assert_errors_in(
        "lib/a.component.lr",
        "component Card(string«,» number b) { <p>@{title} @{b}</p> }\n",
        &[no_name(",")],
    );
}

/// A default sees the parameters before it, an attribute's argument sees them all, and a cleanup
/// the constants of its effect's block, so a name lost there may be the one they read.
#[test]
fn a_parameter_or_a_constant_without_its_name_silences_what_reads_it_from_the_signature() {
    assert_errors_in(
        "lib/a.lr",
        "function void f(number«,» number b = other) { }\nfunction void g(number c = «other») { }\n",
        &[no_name(","), unknown("other", None)],
    );
    assert_errors_in(
        "lib/a.component.lr",
        concat!(
            "component C(number n) {\n",
            "  effect { number «=» 1; log.info(other) } cleanup { log.info(other) }\n",
            "  effect { log.info(«other») } cleanup { log.info(«other») }\n",
            "  <p>x</p>\n",
            "}\n",
        ),
        &[no_name("="), unknown("other", None), unknown("other", None)],
    );
}

#[test]
fn a_type_parameter_without_its_name_silences_unknown_types_in_its_declaration() {
    for (list, expected) in [
        ("<«if»>", keyword("if")),
        ("<«5»>", digit("5")),
        (
            "<A, «,»>",
            error(
                Code::S020,
                "expected a type parameter, found `,`",
                "Remove `,`, or write a type parameter in its place.",
            ),
        ),
        ("<«>»", no_name(">")),
    ] {
        let src =
            format!("function T a{list}(T x) {{ T y = x; return «nope» }}\nrecord R {{ «T» x }}\n");
        assert_errors_in(
            "lib/a.lr",
            &src,
            &[expected, unknown("nope", None), no_type("T")],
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
            "record «{» string id }\n",
            "function Todo f(Todo t) { return Toda { id: \"1\" } }\n",
            "function void g() { «nope» }\n",
            "component C() { «<Card />» }\n",
        ),
        &[no_name("{"), unknown("nope", None), unknown("Card", None)],
    );
}

#[test]
fn a_function_without_its_name_silences_unknown_values_in_its_scope() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "function number «(»number a) { return a }\n",
            "function number g(«Todo» t) { return f(1) }\n",
        ),
        &[no_name("("), no_type("Todo")],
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
            "  function number «(»number a) { return a }\n",
            "  <p>@{f(2)}</p>\n",
            "}\n",
            "function number h() { return «f»(3) }\n",
        ),
        &[no_name("("), unknown("f", None)],
    );
}

/// An import brings in names of every kind and spelling.
#[test]
fn an_import_without_its_names_silences_every_unknown_name_of_the_file() {
    let imported_name = "an imported name";
    for (import, expected) in [
        ("import { «if» } from \"./b\"", keyword("if")),
        (
            "import { «5» } from \"./b\"",
            expected_found(imported_name, "5"),
        ),
        (
            "import «from» \"./b\"",
            expected_found(imported_name, "from"),
        ),
        ("import { A as «}» from \"./b\"", no_name("}")),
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
        "import { A } «\"»./b\"\nfunction void f(A a) { «nope» }\n",
        &[expected_found("`from`", "\""), unknown("nope", None)],
    );
    // JavaScript's import of a default and of names: the ones it writes are what's lost.
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "import «React, { useState }» from \"react\"\n",
            "function void f() { React.x; useState(); «other»() }\n",
        ),
        &[
            error(
                Code::S181,
                "an import has one form, and this has two at once",
                "Write two imports: `import React from \"react\"` and `import { useState } from \"react\"`.",
            )
            .rewritten_with(
                " from \"react\"",
                "React from \"react\"\nimport { useState } from \"react\"",
            ),
            unknown("other", None),
        ],
    );
}

/// The setup statement of a package whose import lost its name isn't one on a name of your own.
#[test]
fn a_setup_statement_on_a_name_an_import_lost_has_no_error() {
    assert_errors_in(
        "lib/a.component.lr",
        concat!(
            "import { «5» } from \"chart.js\"\n",
            "Chart.register(1)\n",
            "chart.register(1)\n",
        ),
        &[expected_found("an imported name", "5")],
    );
}

/// "The alternatives of an or-pattern must bind the same names", and nothing says whether the
/// one with a lost name does.
#[test]
fn a_pattern_without_its_name_silences_unknown_values_in_its_arm() {
    assert_errors_in(
        "lib/a.lr",
        concat!(
            "union Shape = Circle(number r) | Square(number r) | Rect(number a)\n",
            "function number f(Shape s) {\n",
            "  return match (s) {\n",
            "    Square(r) | Rect(number«)» => r + q\n",
            "    Circle(c) => c + «q»\n",
            "  }\n",
            "}\n",
        ),
        &[no_name(")"), unknown("q", None)],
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
            "  mut string «=» \"\"\n",
            "  <p>x</p>\n",
            "}\n",
        ),
        &[no_name("=")],
    );
}

#[test]
fn a_loop_without_its_variable_silences_unknown_values_in_its_body() {
    assert_errors_in(
        "lib/a.component.lr",
        concat!(
            "component C(List<string> words) {\n",
            "  for («5» of words) { <p>@{q}</p> }\n",
            "  <p>@{«q»}</p>\n",
            "}\n",
        ),
        &[expected_found("a type", "5"), unknown("q", None)],
    );
}

/// "One word left over on a line is part of that line's one error, and isn't looked up as a name:
/// in `number x = 30 items`, the error for a second statement on the line is the only one"
/// (Compiler → 10. The front end → The parser → Recovery). Nor is a unit apart from its number,
/// which has an error of its own. The same word on a line of its own is a name like any other.
#[test]
fn a_word_left_over_on_a_line_isnt_looked_up() {
    let second = |word: &str| {
        error(
            Code::S067,
            &format!(
                "`{word}` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does"
            ),
            &format!("Put `{word}` on a line of its own, or write `;` before it."),
        )
    };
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
            second("items"),
            error(
                Code::S171,
                "a unit touches its number, and `30 s` has a blank between them",
                "Write `30s`.",
            )
            .rewritten_as("30s"),
            second("y"),
            unknown("s", None),
        ],
    );
}

/// `High <` at a statement's start opens type arguments, so a comparison there is one error, at
/// what can't be a type. "One mistake gives one message": `High` was never meant as a type, so it
/// isn't told there's none of that name.
#[test]
fn a_comparison_at_a_statement_start_is_its_one_error() {
    assert_errors_in(
        "lib/a.lr",
        "function void f() {\n  High < «task.priority»\n}\n",
        &[error(
            Code::S073,
            "`task.priority` isn't a type: at the start of a statement, `High <` opens type arguments, never a comparison",
            "Write the comparison where its value is used: after `=`, in a condition, or as an argument.",
        )],
    );
}

/// What stands where the name goes isn't one, and the value after it is a value all the same: the
/// names in it that are declared are looked up, and so are their members. An unknown one may be
/// the name that's lost.
#[test]
fn the_value_of_a_declaration_whose_name_is_no_name_is_looked_up() {
    let no_name = |written: &str, why: &str| {
        error(
            Code::S107,
            &format!("`{written}` isn't a name: {why}"),
            "Write a name that starts with a letter.",
        )
    };
    let wildcard = "on its own it's the wildcard in patterns";
    let digit = "a name can't start with a digit";
    let no_member = |name: &str| {
        error(
            Code::F044,
            &format!("lib/b.lr declares no {name}"),
            "It shares total.",
        )
    };
    assert_errors(
        &[
            ("lib/b.lr", "export number total = 1\n"),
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
            no_name("_", wildcard),
            no_member("nope"),
            no_name("_", wildcard),
            no_member("zilch"),
            no_name("1a", digit),
        ],
    );
}
