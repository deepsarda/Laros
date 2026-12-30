//! What a query of a binding file hands back, held as a type of yours in `db/` (Language specification → Types → How a
//! database call's value is read; API reference → 7.3 → A database call's value, when you compile). The type that the
//! binding file writes is checked against yours field by field, "so a field that can never fit is an error before
//! anything runs".

use laros_diagnostics::messages::T010;

use crate::programs::Says;

use super::DB;

/// The types on the way to `customers(conn)?`.
const CUSTOMERS: [&str; 3] = [
    "conn: Database",
    "customers(conn): Result<List<CustomerRow>, JsError>",
    "customers(conn)?: List<CustomerRow>",
];

const ORDERS: [&str; 3] = [
    "conn: Database",
    "orders(conn): Result<List<OrderRow>, JsError>",
    "orders(conn)?: List<OrderRow>",
];

/// A `string` into a newtype of one, a `Date` into an `Instant`, `{ minor, currency }` into an amount, a member that may
/// be missing into a field with a default, a `string` into a union without data, and an object with a `$` into one whose
/// cases hold data.
#[test]
fn a_row_is_read_into_your_record() {
    DB.assert_types(&[
        (
            "@reads(Shop) function List<Customer> load() { return customers(conn)? }",
            &CUSTOMERS,
        ),
        (
            "@reads(Shop) function List<Order> load() { return orders(conn)? }",
            &ORDERS,
        ),
        (
            "@reads(Shop) function Customer? load(CustomerId id) { return customer(conn, id.value)? }",
            &[
                "conn: Database",
                "id: CustomerId",
                "id.value: string",
                "customer(conn, id.value): Result<CustomerRow?, JsError>",
                "customer(conn, id.value)?: CustomerRow?",
            ],
        ),
        // "The filtered list is a `List<TodoRow>` until the `return`, and it's decoded there."
        (
            "@reads(Shop) function List<Customer> load() { return customers(conn).filter((CustomerRow c) => c.balance > 0)? }",
            &[
                "conn: Database",
                "customers(conn): List<CustomerRow>",
                "c: CustomerRow",
                "c.balance: number",
                "0: number",
                "c.balance > 0: boolean",
                "(CustomerRow c) => c.balance > 0: (CustomerRow) => boolean",
                "customers(conn).filter((CustomerRow c) => c.balance > 0): Result<List<CustomerRow>, JsError>",
                "customers(conn).filter((CustomerRow c) => c.balance > 0)?: List<CustomerRow>",
            ],
        ),
        // "Held as the package's own type, by its name, it's that type, and nothing is decoded there."
        (
            "@reads(Shop) function number load() { List<CustomerRow> rows = customers(conn)?\n return rows.length }",
            &[
                &CUSTOMERS[..],
                &["rows: List<CustomerRow>", "rows.length: number"],
            ]
            .concat(),
        ),
    ]);
}

#[test]
fn a_field_that_can_never_be_read_is_an_error() {
    let of_customer = |field, found, to, expected| -> Says {
        T010::FieldDiffers {
            from: "CustomerRow",
            field,
            found,
            to,
            expected,
        }
        .into()
    };
    let of_order = |field, found, to, expected| -> Says {
        T010::FieldDiffers {
            from: "OrderRow",
            field,
            found,
            to,
            expected,
        }
        .into()
    };
    let customers = "@reads(Shop) function List<Customer> load() { return customers(conn)? }";
    let orders = "@reads(Shop) function List<Order> load() { return orders(conn)? }";
    DB.assert_mistakes(vec![
        // The row has too few fields.
        (
            "record Called { string id; string phone }\n@reads(Shop) function List<Called> load() { return «customers(conn)?» }",
            T010::FieldNotReceived {
                to: "Called",
                field: "phone",
                from: "CustomerRow",
            }
            .into(),
            "record Called { string id; string name }\n@reads(Shop) function List<Called> load() { return customers(conn)? }",
        ),
        // A `string` isn't read as a newtype of a number.
        (
            "record Scored { Score id }\n@reads(Shop) function List<Scored> load() { return «customers(conn)?» }",
            of_customer("id", "string", "Scored", "Score"),
            customers,
        ),
        // `null` is only read into a field that may be `null`, or has a default.
        (
            "record Mailed { string email }\n@reads(Shop) function List<Mailed> load() { return «customers(conn)?» }",
            of_customer("email", "string?", "Mailed", "string"),
            "record Mailed { string email = \"\" }\n@reads(Shop) function List<Mailed> load() { return customers(conn)? }",
        ),
        // "A `Money` reads only from `{ minor, currency }`."
        (
            "record Balanced { Money<Inr> balance }\n@reads(Shop) function List<Balanced> load() { return «customers(conn)?» }",
            of_customer("balance", "number", "Balanced", "Money<Inr>"),
            customers,
        ),
        // A union whose cases hold data is read from an object with a `$`, and not from a text.
        (
            "record Planned { State plan }\n@reads(Shop) function List<Planned> load() { return «orders(conn)?» }",
            of_order("plan", "string", "Planned", "State"),
            orders,
        ),
        // One row that may be missing.
        (
            "@reads(Shop) function Customer load(string id) { return «customer(conn, id)?» }",
            T010::MaybeNull {
                found: "CustomerRow?",
            }
            .into(),
            "@reads(Shop) function Customer? load(string id) { return customer(conn, id)? }",
        ),
    ]);
}
