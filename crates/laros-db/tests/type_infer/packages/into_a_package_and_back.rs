//! What the result keeps for a value that goes into a package or comes out of one: "each crossing that changes the type
//! is recorded", with the type that it's held as or given as. "Where the type stays the same, the type of the expression
//! says how it crosses, and nothing is recorded" (Compiler → Type checking → At a package's and a binding file's
//! boundary).

use laros_db::LarosDb;
use laros_diagnostics::BodyPart;
use laros_hir::ExprId;
use laros_types::{BodyTypes, print_ty};

use crate::binding_files::functions_that_a_package_hands_out::WORK;
use crate::matches::what_a_pattern_keeps::patterns;
use crate::rows_in_a_project::InProject;

use super::records_from_a_package::BILLING;
use super::records_given_to_a_package::PAYING;
use super::rows_of_a_database::CUSTOMERS;
use super::values_of_no_known_shape::RAW;

fn crossings(_: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let crossings = types.crossings.iter();
    crossings
        .map(|(id, ty)| (*id, print_ty(ty).into_string()))
        .collect()
}

fn assert_crossings(project: &InProject<'_>, rows: &[(&str, &[&str])]) {
    project.assert_kept(BodyPart::Block, crossings, rows);
}

#[test]
fn a_value_that_comes_back_crosses_into_the_type_that_it_is_held_as() {
    assert_crossings(
        &BILLING,
        &[(
            "function Result<number, JsError> bill() { Customer customer = «stripe.customers.create({})?»\n return Ok(customer.balance) }",
            &["Customer"],
        )],
    );
    assert_crossings(
        &RAW,
        &[
            (
                "function Result<number, JsError> draw(Chart chart) { Point point = «chart.raw(\"a\")?»\n return Ok(point.at) }",
                &["Point"],
            ),
            (
                "function number draw() { return twice(«anything») }",
                &["number"],
            ),
        ],
    );
}

#[test]
fn a_value_of_a_database_crosses_into_the_type_that_it_is_held_as() {
    assert_crossings(
        &CUSTOMERS,
        &[
            (
                "function List<Customer> load() { return «store.customers()?» }",
                &["List<Customer>"],
            ),
            (
                "function Customer? load(CustomerId id) { return «store.customer(id.value)?» }",
                &["Customer?"],
            ),
            (
                "function CustomerId load() { return «store.newId()?» }",
                &["CustomerId"],
            ),
            // At the place where the type changes, and not at the call.
            (
                "function List<Customer> load() { List<Store.Customer> rows = store.customers()?\n return «rows» }",
                &["List<Customer>"],
            ),
        ],
    );
}

/// What a pattern holds is decoded by the pattern's type.
#[test]
fn a_pattern_that_holds_a_value_as_a_type_of_yours_has_that_type() {
    let call = "Result<List<Store.Customer>, JsError>";
    let (ok, err) = (
        &*format!("{call}, as Result.Ok"),
        &*format!("{call}, as Result.Err"),
    );
    CUSTOMERS.assert_kept(
        BodyPart::Block,
        patterns,
        &[
            (
                "function List<Customer> load() { return match (store.customers()) { «Ok(«List<Customer> found»)» => found; «Err(«_»)» => [] } }",
                &[ok, "List<Customer>", err, "JsError"],
            ),
            // A bare name holds what the package gave.
            (
                "function number load() { return match (store.customers()) { «Ok(«found»)» => found.length; «Err(«_»)» => 0 } }",
                &[ok, "List<Store.Customer>", err, "JsError"],
            ),
        ],
    );
}

/// "Going in, a value is checked against the type the package declares."
#[test]
fn a_value_that_goes_in_crosses_into_the_type_of_the_package() {
    assert_crossings(
        &PAYING,
        &[
            (
                "function Result<Stripe.Customer, JsError> pay(Signup signup) { return stripe.customers.create(«signup») }",
                &["Stripe.CustomerCreateParams"],
            ),
            // Stripe's `line_items` may be left out, so its place is a `T?`.
            (
                "function Result<Stripe.Checkout.Session, JsError> pay(List<Line> lines) { return stripe.checkout.sessions.create({ line_items: «lines» }) }",
                &["List<Stripe.Checkout.SessionCreateParams.LineItem>?"],
            ),
            (
                "function Result<Stripe.Checkout.Session, JsError> pay(Line line) { return stripe.checkout.sessions.create({ line_items: [«line»] }) }",
                &["Stripe.Checkout.SessionCreateParams.LineItem"],
            ),
            (
                "function Stripe.TransferCreateParams pay(Payout payout) { return «payout» }",
                &["Stripe.TransferCreateParams"],
            ),
        ],
    );
}

/// The function itself throws, and the type that holds it gives a `Result`: that's made where it crosses.
#[test]
fn a_function_that_can_fail_crosses_into_the_type_that_says_so() {
    assert_crossings(
        &WORK,
        &[
            (
                "function Result<void, JsError> work(Socket socket) { () => Result<void, JsError> stop = «socket.on(\"message\", show)?»\n return stop() }",
                &["() => Result<void, JsError>"],
            ),
            (
                "function MayStop work(Socket socket) { return MayStop { stop: «socket.close» } }",
                &["() => Result<void, JsError>"],
            ),
            (
                "function List<Result<string, JsError>> work(List<string> names) { return names.map(«slug») }",
                &["(string) => Result<string, JsError>"],
            ),
            // The package gets its own function back.
            (
                "function Result<void, JsError> work(Socket socket) { return run(socket.stop) }",
                &[],
            ),
        ],
    );
}

/// The whole list crosses, once, with the item that the loop writes.
#[test]
fn the_list_of_a_loop_crosses_into_a_list_of_what_the_loop_holds() {
    assert_crossings(
        &CUSTOMERS,
        &[
            (
                "function number load() { mut number sum = 0\n for (Customer one of «store.customers()?») { sum += one.visits }\n return sum }",
                &["List<Customer>"],
            ),
            (
                "function number load() { mut number sum = 0\n for (Store.Customer one of store.customers()?) { sum += one.balance }\n return sum }",
                &[],
            ),
        ],
    );
    assert_crossings(
        &RAW,
        &[(
            "function Result<number, JsError> draw(Chart chart) { mut number sum = 0\n for (Point point of «chart.points()?») { sum += point.at }\n return Ok(sum) }",
            &["List<Point>"],
        )],
    );
}

#[test]
fn nothing_is_kept_of_a_value_whose_type_stays_the_same() {
    assert_crossings(
        &CUSTOMERS,
        &[
            ("function string load() { return store.newId()? }", &[]),
            (
                "function number load() { return store.count(\"customers\")? }",
                &[],
            ),
            (
                "function Store.Customer? load(string id) { return store.customer(id)? }",
                &[],
            ),
        ],
    );
    assert_crossings(
        &PAYING,
        &[(
            "function Result<Stripe.Customer, JsError> pay(string email) { return stripe.customers.create({ email: email }) }",
            &[],
        )],
    );
}
