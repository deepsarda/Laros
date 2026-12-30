//! "Narrowing to a new case … lets you read that case's fields by name", and where a test is false, a union narrows "when
//! exactly one case is left" (Language specification → Expressions → is, rules 4 and 6). Before that no field can be
//! read, not even one that every case has.

use laros_diagnostics::messages::T014;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const UNIONS: InProject<'static> = InProject {
    path: "lib/orders.lr",
    item: "work",
    before: "\
record Circle { number radius; string id }
record Square { number side; string id }
union Shape = type Circle | type Square
union Order = Paid(number sum, string id) | Open(string why, string id)
union Account = Mine(string id) | Yours(string id) | Nobody",
    after: "",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_field_that_every_case_has_needs_a_test_too() {
    let no_id = |r#type| -> Says { T014::FieldNotOnUnion { r#type, name: "id" }.into() };
    UNIONS.assert_mistakes(vec![
        (
            "function string work(Order order) { return «order.id» }",
            no_id("Order"),
            "function string work(Order order) { return match (order) { Paid(_, id) => id; Open(_, id) => id } }",
        ),
        (
            "function string work(Shape shape) { return «shape.id» }",
            no_id("Shape"),
            "function string work(Shape shape) { return if (shape is Circle) shape.id else shape.id }",
        ),
        // Two cases are left.
        (
            "function string work(Account account) {\n  if (account is Mine) { return account.id }\n  return «account.id»\n}",
            no_id("Account"),
            "function string work(Account account) {\n  if (account is Mine) { return account.id }\n  return if (account is Yours) account.id else \"\"\n}",
        ),
    ]);
}

#[test]
fn behind_a_test_a_field_of_the_other_case_is_not_there() {
    let not_in = |ty, name| -> Says { T014::NoSuchMember { ty, name }.into() };
    UNIONS.assert_mistakes(vec![
        (
            "function string work(Order order) { return if (order is Paid) «order.why» else \"\" }",
            not_in("Paid", "why"),
            "function string work(Order order) { return if (order is Paid) order.id else order.why }",
        ),
        (
            "function number work(Order order) {\n  if (order is Paid) { return 0 }\n  return «order.sum»\n}",
            not_in("Open", "sum"),
            "function number work(Order order) {\n  if (order is Paid) { return order.sum }\n  return order.id.length\n}",
        ),
        (
            "function number work(Shape shape) { return if (shape is Circle) «shape.side» else 0 }",
            not_in("Circle", "side"),
            "function number work(Shape shape) { return if (shape is Circle) shape.radius else shape.side }",
        ),
    ]);
}
