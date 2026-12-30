//! An `Owned<T>` is "written only as the type of a parameter, a local constant or a return value, in server code"
//! (Language specification → Types → Labels → Owned values). "It's never a record field, a union case or a type argument"
//! (API reference → 5.3 Limits and permissions on an endpoint → `Owned<T>`).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T001;

use crate::marked_rows::{Around, assert_one_error_each, assert_rows};

const SERVER: Around<'_> = Around {
    path: "lib/orders.server.lr",
    above: "newtype UserId(string)\nrecord Page<T> { List<T> items }\n",
    beside: &[],
};

/// Each place where none stands, with a `§` for the type.
const NOT_THERE: [&str; 11] = [
    "record Order { § customer }",
    "newtype Customer(§)",
    "union Paid = By(§ customer) | Open",
    "union Customer = type § | Nobody",
    "function void remind(List<§> customers) {}",
    "function void remind(Map<string, §> customers) {}",
    "function Result<§, NotFound> customer() { return Err(NotFound) }",
    "function void remind(Page<§> customers) {}",
    "function number count() { List<§> customers = []; return customers.length }",
    "record Order { List<§> customers }",
    "function void remind(Pii<§> customer) {}",
];

#[test]
fn an_owned_value_is_no_part_of_another_one() {
    let says = || Message::from(T001::OwnedIsAPart {});
    let wrong = NOT_THERE.map(|place| (place.replace('§', "«Owned<UserId>»"), says()));
    assert_one_error_each(SERVER, &wrong);
    // One error, at all of it.
    let row = "record Order { «Owned<UserId>?» customer }";
    assert_one_error_each(SERVER, &[(row.to_owned(), says())]);
    // What the help says: "Write the type in its `< >` alone".
    let right = NOT_THERE.map(|place| place.replace('§', "UserId"));
    assert_rows(
        SERVER,
        right.iter().map(|row| (row.as_str(), vec![])).collect(),
    );
}

#[test]
fn a_parameter_a_variable_and_a_result_can_be_an_owned_value() {
    let rows = [
        "function void remind(Owned<UserId> customer) {}",
        "function Owned<UserId> same(Owned<UserId> customer) { return customer }",
        "function void remind(UserId id) { Owned<UserId> customer = id.asOwner(\"the order names its customer\"); remind(customer) }",
        "function void each(void remind(Owned<UserId> customer)) {}",
    ];
    assert_rows(SERVER, rows.map(|row| (row, vec![])).into());
}

#[test]
fn nothing_follows_from_an_owned_value_in_a_wrong_place() {
    let row = "\
record Order { «Owned<UserId>» customer }
function string show(Order o) { return o.customer.value }
function Order made() { return Order { customer: UserId(\"u_1\") } }";
    assert_rows(SERVER, vec![(row, vec![T001::OwnedIsAPart {}.into()])]);
    // Without it, no value of this record could be made.
    let row = "record Loop { «Owned<Loop>» next }";
    assert_rows(SERVER, vec![(row, vec![T001::OwnedIsAPart {}.into()])]);
}
