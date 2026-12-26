//! A declaration that lost its name silences the unknown names that could mean it, and no other
//! (Compiler → 10. The front end → Scopes inside a body, item 4). A value's name starts with a
//! lowercase letter and a type's with a capital, and each kind of declaration is seen from its
//! own part of the file (Language specification → Declarations → Scope).

use laros_diagnostics::{Arg, NoteId, messages::S095};

use crate::{
    Expected, assert_errors, error, expected_found, no_type, no_type_parameter, not_laros, unknown,
    unknown_component, unknown_function, unknown_or_text,
};

fn keyword(word: &str) -> Expected {
    error(S095 { name: word })
}

#[test]
fn a_type_spelled_in_lowercase_is_none_of_the_values_or_types_that_lost_their_names() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "function void f() {\n",
                "  mut number«» = 0\n",
                "  function void h(«order» o) { }\n",
                "}\n",
            ),
        )],
        &[
            expected_found(Arg::from(NoteId::AName), "="),
            no_type("order"),
        ],
    );
    assert_errors(
        &[(
            "lib/a.lr",
            "function void f<«if»>(«order» o, Order p) { }\n",
        )],
        &[keyword("if"), no_type("order")],
    );
    assert_errors(
        &[(
            "lib/a.lr",
            "record«» { number n }\nfunction void f(«order» o, Order p) { }\n",
        )],
        &[
            expected_found(Arg::from(NoteId::AName), "{"),
            no_type("order"),
        ],
    );
}

#[test]
fn a_component_is_none_of_the_type_parameters_that_lost_their_names() {
    assert_errors(
        &[(
            "components/a.component.lr",
            "component C<«if»>(Item i) { <p><«Card» /></p> }\n",
        )],
        &[keyword("if"), unknown_component("Card")],
    );
}

#[test]
fn a_name_of_javascripts_with_a_capital_is_no_function_that_lost_its_name() {
    assert_errors(
        &[(
            "lib/a.lr",
            "function void «if»() { }\nfunction void g() { «Date.now»(foo) }\n",
        )],
        &[keyword("if"), not_laros("Date.now")],
    );
}

/// A component's functions see each other in any order, and its values are seen only below
/// their declarations (Declarations → Scope, rule 2).
#[test]
fn a_function_or_a_value_that_lost_its_name_silences_no_value_above_it() {
    assert_errors(
        &[(
            "components/a.component.lr",
            concat!(
                "component C(number n) {\n",
                "  number x = «foo»(1)\n",
                "  function void g() { foo(1) }\n",
                "  function void«» (number a) { }\n",
                "  number y = foo(1)\n",
                "  <p>a</p>\n",
                "}\n",
            ),
        )],
        &[
            unknown_function("foo"),
            expected_found(Arg::from(NoteId::AName), "("),
        ],
    );
    assert_errors(
        &[(
            "components/a.component.lr",
            concat!(
                "component C(number n) {\n",
                "  number x = «foo»\n",
                "  function void g() { h(«foo») }\n",
                "  function void h(number a) { }\n",
                "  mut number«» = 1\n",
                "  number y = foo\n",
                "  <p>a</p>\n",
                "}\n",
            ),
        )],
        &[
            unknown("foo", None),
            unknown_or_text("foo"),
            expected_found(Arg::from(NoteId::AName), "="),
        ],
    );
}

/// "`head` may use any value its body declares", and where the body lost none, an unknown name
/// is an error.
#[test]
fn a_head_over_a_body_that_lost_no_name_silences_none() {
    assert_errors(
        &[(
            "routes/page.lr",
            concat!(
                "page P() {\n",
                "  head { title: «heading» }\n",
                "  number x = 1\n",
                "  <p>a</p>\n",
                "}\n",
            ),
        )],
        &[unknown("heading", None)],
    );
}

/// A type parameter ends with its function, whether the function stands in an `impl` or in a body. A single
/// letter that's none is told once in a head, and once in a body.
#[test]
fn a_type_parameter_is_no_type_of_the_function_below() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "record R { string s }\n",
                "impl R {\n",
                "  function void a<T>(T x) { T y = x }\n",
                "  function void b(«T» x) { «T» y = x }\n",
                "}\n",
                "function void f() {\n",
                "  function void c<T>(T x) { T y = x }\n",
                "  function void d(«T» x) { T y = x }\n",
                "}\n",
            ),
        )],
        &[
            no_type_parameter("T"),
            no_type_parameter("T"),
            no_type_parameter("T"),
        ],
    );
}
