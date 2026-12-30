//! A component names a store it reads in `uses` (Language specification → Declarations → Stores,
//! rule 3), so a wrong name there is offered the stores along with the types. `requires` names
//! what a visitor has to have, which no store is, and a parameter's type is no store either
//! (Compiler → 12. Diagnostics → A nearest name: "the names it could have meant, of the same
//! kind").

use crate::{Expected, assert_errors, no_type, no_type_near, unknown};

const STORE: (&str, &str) = ("lib/cart.store.lr", "store Cart { mut number n = 0 }\n");
const IMPORT: &str = "import { Cart } from \"../lib/cart.store\"\n";

/// `header`, before a component's body, in a file that imports the store `Cart`.
#[track_caller]
fn assert_in_a_component(header: &str, expected: &[Expected]) {
    println!("{header}");
    let file = format!("{IMPORT}component A{header} {{ <p>a</p> }}\n");
    assert_errors(&[("components/a.component.lr", &file), STORE], expected);
}

/// The same before the body of a page, which can have a `requires` too.
#[track_caller]
fn assert_in_a_page(header: &str, expected: &[Expected]) {
    println!("{header}");
    let file = format!("{IMPORT}page A{header} {{ <p>a</p> }}\n");
    assert_errors(&[("routes/page.lr", &file), STORE], expected);
}

#[test]
fn a_store_is_offered_in_a_uses_clause_and_in_no_requires_clause() {
    let (offered, none) = (no_type_near("Crat", "Cart"), no_type("Crat"));
    assert_in_a_component("() uses «Crat»", std::slice::from_ref(&offered));
    assert_in_a_component("() uses «Crat»?", std::slice::from_ref(&offered));
    assert_in_a_component("() uses Cart, «Crat»", std::slice::from_ref(&offered));
    assert_in_a_page("() requires «Crat»", std::slice::from_ref(&none));
    assert_in_a_component("(«Crat» c)", std::slice::from_ref(&none));
    // One clause changes nothing for the other, or for the types before them.
    assert_in_a_page(
        "(«Crat» c) uses «Crat» requires «Crat»",
        &[none.clone(), offered.clone(), none.clone()],
    );
    assert_in_a_page(
        "(«Crat» c) requires «Crat» uses «Crat»",
        &[none.clone(), none, offered],
    );
}

/// Every use has to change, so each is told.
#[test]
fn a_store_in_lowercase_is_an_error_in_its_clause_and_at_each_use_in_the_body() {
    let used = || unknown("cart", Some("Cart"));
    let offered = [no_type_near("cart", "Cart"), used(), used()];
    let none = [no_type("cart"), used(), used()];
    let (component, page) = ("components/a.component.lr", "routes/page.lr");
    for (path, header, expected) in [
        (component, "component A() uses «cart»", &offered),
        (component, "component A() uses «cart»?", &offered),
        (page, "page A() requires «cart»", &none),
    ] {
        println!("{header}");
        let file =
            format!("{IMPORT}{header} {{\n  number n = «cart».n\n  <p>@{{«cart».n}}</p>\n}}\n");
        let files = [(path, &*file), STORE];
        assert_errors(&files, expected);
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
        let expected = near.map_or_else(|| no_type("Crat"), |near| no_type_near("Crat", near));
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
            no_type_near("Crat", "Cart"),
            no_type("Crat"),
            no_type("Crat"),
        ],
    );
}
