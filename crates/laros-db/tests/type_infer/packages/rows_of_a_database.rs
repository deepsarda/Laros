//! What a call in `db/` hands back, held as a type of yours where the package says what it is (API reference → 7.3 → A
//! database call's value, when you compile; Language specification → Types → How a database call's value is read). It's
//! read by the JSON form of your type, so a text becomes a newtype there. A row that the package types as `unknown` is
//! in `values_of_no_known_shape`.

use laros_diagnostics::messages::T010;

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

use super::calls_in_a_database_file::DB;

pub(super) const CUSTOMERS: InProject<'static> = InProject {
    path: "db/customers.lr",
    before: "\
import Store from \"row-store\"
tag Customers
newtype CustomerId(string)
newtype GroupId(string)
newtype Score(number)
union Plan = Free | Paid
record Customer { CustomerId id; Instant joined; Money<Inr> credit; Plan plan; Set<GroupId> groups; number visits = 0 }
record Contact { CustomerId id; Pii<string>? email }
record Reachable { CustomerId id; string email = \"\"; string? phone }
record Scored { Score id }
record Balanced { Money<Inr> balance }
record Mailed { string email }
record Called { string phone }
Store store = Store(\"customers.db\")
@reads(Customers)",
    ..DB
};

/// The types on the way to `store.customers()?`.
const ALL: [&str; 3] = [
    "store: Store",
    "store.customers(): Result<List<Store.Customer>, JsError>",
    "store.customers()?: List<Store.Customer>",
];

/// A `string` into a newtype of one and into a case, a `Date` into an `Instant`, `{ minor, currency }` into an amount,
/// an array into a set, and what may be missing into a field that's nullable or has a default.
#[test]
fn a_row_is_read_into_the_types_of_your_record() {
    CUSTOMERS.assert_types(&[
        (
            "function List<Customer> load() { return store.customers()? }",
            &ALL,
        ),
        (
            "function List<Contact> load() { return store.customers()? }",
            &ALL,
        ),
        (
            "function List<Reachable> load() { return store.customers()? }",
            &ALL,
        ),
        (
            "function Customer? load(CustomerId id) { return store.customer(id.value)? }",
            &[
                "store: Store",
                "id: CustomerId",
                "id.value: string",
                "store.customer(id.value): Result<Store.Customer?, JsError>",
                "store.customer(id.value)?: Store.Customer?",
            ],
        ),
        (
            "function CustomerId load() { return store.newId()? }",
            &[
                "store: Store",
                "store.newId(): Result<string, JsError>",
                "store.newId()?: string",
            ],
        ),
        (
            "function number load() { mut number sum = 0\n for (Customer customer of store.customers()?) { sum += customer.visits }\n return sum }",
            &[
                &["0: number"],
                &ALL[..],
                &[
                    "sum: number",
                    "customer: Customer",
                    "customer.visits: number",
                    "sum: number",
                ],
            ]
            .concat(),
        ),
        // "Nothing expects a type before the `.`", so the rows are read where the function gives them back.
        (
            "function List<Customer> load() { return store.customers().filter((Store.Customer c) => c.balance > 0)? }",
            &[
                "store: Store",
                "store.customers(): List<Store.Customer>",
                "c: Store.Customer",
                "c.balance: number",
                "0: number",
                "c.balance > 0: boolean",
                "(Store.Customer c) => c.balance > 0: (Store.Customer) => boolean",
                "store.customers().filter((Store.Customer c) => c.balance > 0): Result<List<Store.Customer>, JsError>",
                "store.customers().filter((Store.Customer c) => c.balance > 0)?: List<Store.Customer>",
            ],
        ),
        // Held as the package's own type, nothing is read.
        (
            "function number load() { List<Store.Customer> rows = store.customers()?\n return rows.length }",
            &[
                &ALL[..],
                &["rows: List<Store.Customer>", "rows.length: number"],
            ]
            .concat(),
        ),
    ]);
}

#[test]
fn a_field_that_can_never_be_read_is_an_error() {
    let from = "Store.Customer";
    let differs = |field, found, to, expected| -> Says {
        T010::FieldDiffers {
            from,
            field,
            found,
            to,
            expected,
        }
        .into()
    };
    let right = "function List<Customer> load() { return store.customers()? }";
    CUSTOMERS.assert_mistakes(vec![
        (
            "function List<Scored> load() { return «store.customers()?» }",
            differs("id", "string", "Scored", "Score"),
            right,
        ),
        (
            "function List<Balanced> load() { return «store.customers()?» }",
            differs("balance", "number", "Balanced", "Money<Inr>"),
            right,
        ),
        // "A value read from your database never belongs to the caller."
        (
            "function Owned<CustomerId> load() { return «store.newId()?» }",
            does_not_fit("string", "Owned<CustomerId>").into(),
            "function CustomerId load() { return store.newId()? }",
        ),
        // `null` is read only into a field that may be `null` or has a default.
        (
            "function List<Mailed> load() { return «store.customers()?» }",
            differs("email", "string?", "Mailed", "string"),
            "function List<Reachable> load() { return store.customers()? }",
        ),
        (
            "function List<Called> load() { return «store.customers()?» }",
            T010::FieldNotReceived {
                to: "Called",
                field: "phone",
                from,
            }
            .into(),
            "function List<Reachable> load() { return store.customers()? }",
        ),
    ]);
}
