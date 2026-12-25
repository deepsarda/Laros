//! A component names a store it reads in `uses` (Language specification → Declarations → Stores,
//! rule 3), so a wrong name there is offered the stores along with the types. `requires` names
//! what a visitor has to have, which no store is, and a parameter's type is no store either
//! (Compiler → 12. Diagnostics → A nearest name: "the names it could have meant, of the same
//! kind").

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, no_type, unknown};

const STORE: (&str, &str) = ("lib/cart.store.lr", "store Cart { mut number n = 0 }\n");
const IMPORT: &str = "import { Cart } from \"../lib/cart.store\"\n";

fn did_you_mean(name: &str, near: &str) -> Expected {
    error(
        Code::F034,
        &format!("no type named {name} is declared or imported"),
        &format!(
            "Check the spelling, or import it: import {{ {name} }} from \"…\". Did you mean {near}?"
        ),
    )
}

/// `header`, before a component's body, in a file that imports the store `Cart`.
#[track_caller]
fn assert_in_a_component(header: &str, expected: &[Expected]) {
    println!("{header}");
    let file = format!("{IMPORT}component A{header} {{ <p>a</p> }}\n");
    assert_errors(&[("components/a.component.lr", &file), STORE], expected);
}

#[test]
fn a_store_is_offered_in_a_uses_clause_and_in_no_requires_clause() {
    let (offered, none) = (did_you_mean("Crat", "Cart"), no_type("Crat"));
    assert_in_a_component("() uses «Crat»", std::slice::from_ref(&offered));
    assert_in_a_component("() uses «Crat»?", std::slice::from_ref(&offered));
    assert_in_a_component("() uses Cart, «Crat»", std::slice::from_ref(&offered));
    assert_in_a_component("() requires «Crat»", std::slice::from_ref(&none));
    assert_in_a_component("(«Crat» c)", std::slice::from_ref(&none));
    // One clause changes nothing for the other, or for the types before them.
    assert_in_a_component(
        "(«Crat» c) uses «Crat» requires «Crat»",
        &[none.clone(), offered.clone(), none.clone()],
    );
    assert_in_a_component(
        "(«Crat» c) requires «Crat» uses «Crat»",
        &[none.clone(), none, offered],
    );
}

/// "A name with the wrong first letter is one error, where it's declared", and a use of a name that has
/// its error in the clause adds none.
#[test]
fn a_store_in_lowercase_is_one_error_in_its_clause_and_none_in_the_body() {
    let (offered, none) = (did_you_mean("cart", "Cart"), no_type("cart"));
    for (clause, expected) in [
        ("uses «cart»", &offered),
        ("uses «cart»?", &offered),
        ("requires «cart»", &none),
    ] {
        println!("{clause}");
        let file = format!(
            "{IMPORT}component A() {clause} {{\n  number n = cart.n\n  <p>@{{cart.n}}</p>\n}}\n"
        );
        let files = [("components/a.component.lr", &*file), STORE];
        assert_errors(&files, std::slice::from_ref(expected));
    }
}

/// The correct form, and beside it the control: a name that no clause has is an error in the body.
#[test]
fn a_store_with_its_own_name_has_no_error_in_its_clause_or_the_body() {
    let in_the_body = |used: &str| {
        format!("{IMPORT}component A() uses Cart {{\n  number n = {used}.n\n  <p>a</p>\n}}\n")
    };
    let path = "components/a.component.lr";
    assert_errors(&[(path, &in_the_body("Cart")), STORE], &[]);
    let near = unknown("cart", Some("Cart"));
    assert_errors(&[(path, &in_the_body("«cart»")), STORE], &[near]);
}

#[test]
fn a_uses_clause_is_offered_a_store_or_a_type_of_the_file_and_no_function_or_component() {
    for (declared, near) in [
        ("store Cart { mut number n = 0 }", Some("Cart")),
        ("record Cart { number n }", Some("Cart")),
        ("component Cart() { <p>a</p> }", None),
        ("function number cart() { return 1 }", None),
    ] {
        println!("{declared}");
        let file = format!("{declared}\ncomponent A() uses «Crat» {{ <p>a</p> }}\n");
        let expected = near.map_or_else(|| no_type("Crat"), |near| did_you_mean("Crat", near));
        // The one kind of file that takes all four.
        assert_errors(&[("lib/a.test.lr", &file)], &[expected]);
    }
}

/// A function written in a body has clauses of its own.
#[test]
fn a_function_in_a_body_is_offered_a_store_in_its_uses_clause_alone() {
    let file = format!(
        "{IMPORT}component A() {{\n  {}\n  {}\n  <p>a</p>\n}}\n",
        "function void one() uses «Crat» { }", "function void two(«Crat» c) requires «Crat» { }",
    );
    assert_errors(
        &[("components/a.component.lr", &file), STORE],
        &[
            did_you_mean("Crat", "Cart"),
            no_type("Crat"),
            no_type("Crat"),
        ],
    );
}
