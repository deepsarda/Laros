//! `count = 0` directly in a store lacks its type, as it does in a component, and gets the same answer.
//! A store holds values and functions (Language specification → Declarations → Stores), so where a value of
//! that name is there already, a new one is given in a function.

use laros_diagnostics::messages::{F007, S118};

use crate::{Expected, assert_errors, assert_no_errors, error};

/// The store `Cart` with `lines` in it, and the component `Cart` with them.
fn as_store_and_component(lines: &str) -> [(&'static str, String); 2] {
    [
        (
            "ui/cart.store.lr",
            format!("store Cart {{\n  {lines}\n  mut number total = 0\n}}\n"),
        ),
        (
            "ui/cart.component.lr",
            format!(
                "component Cart() {{\n  {lines}\n  mut number total = 0\n  <p>@total</p>\n}}\n"
            ),
        ),
    ]
}

fn new_variable(name: &str, r#type: &str, value: &str) -> Expected {
    error(F007::NewVariable {
        name,
        r#type,
        value,
    })
}

#[test]
fn a_value_without_its_type_has_the_same_answer_in_a_store_and_in_a_component() {
    for (line, name, r#type, value) in [
        ("«count» = 0", "count", "number", "0"),
        ("«name» = \"Tea\"", "name", "string", "\"tea\""),
        ("«open» = true", "open", "boolean", "false"),
    ] {
        let expected = new_variable(name, r#type, value)
            .inserting(&format!("{} ", r#type), name)
            .that_some_mean();
        for (path, file) in as_store_and_component(line) {
            println!("{file}");
            assert_errors(&[(path, &file)], std::slice::from_ref(&expected));
        }
    }
}

/// An empty list doesn't show its type, so there's only advice.
#[test]
fn a_value_that_does_not_show_its_type_has_no_quick_fix() {
    for (path, file) in as_store_and_component("«items» = []") {
        println!("{file}");
        assert_errors(&[(path, &file)], &[new_variable("items", "number", "0")]);
    }
}

/// `mut`, since the function below gives it another value.
#[test]
fn a_value_that_a_function_changes_gets_a_mut_too() {
    let file = "store Cart {\n  «count» = 0\n  function void add() { count = 1 }\n}\n";
    let expected = new_variable("count", "number", "0")
        .inserting("mut number ", "count")
        .that_some_mean();
    assert_errors(&[("ui/cart.store.lr", file)], &[expected]);
}

#[test]
fn a_new_value_for_one_that_is_there_is_something_to_do() {
    for line in ["«total = 5»", "«total += 1»"] {
        println!("{line}");
        let file = format!("store Cart {{\n  mut number total = 0\n  {line}\n}}\n");
        assert_errors(&[("ui/cart.store.lr", &file)], &[error(S118::ToDo {})]);
    }
}

#[test]
fn a_new_value_in_a_stores_function_is_correct() {
    let file = "store Cart {\n  mut number total = 0\n  function void clear() {\n    total = 0\n  }\n  \
                function void add() { total += 1 }\n}\n";
    assert_no_errors(&[("ui/cart.store.lr", file)]);
}
