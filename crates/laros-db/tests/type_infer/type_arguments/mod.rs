//! What the type parameters of a call, a value and a tag become (Compiler → Type checking → Generic calls, and
//! inference). And what a function may do with a value whose type is its own type parameter.

mod amounts_without_an_order;
mod chosen_impls;
mod in_a_generic_function;
mod in_calls;
mod in_records_and_cases;
mod in_tags;
mod left_off_at_the_end;
mod read_by_its_place;
mod that_nothing_says;

use crate::programs::{Around, Says, does_not_fit};

/// A function that has a value of each kind, and the generic functions and types that the rows use.
const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
record Admin { string name; number level }
union Account = type User | type Admin
union Plan = Free | Pro
record Size { number width }
impl Comparable for Size { function number compare(Size other) { return self.width - other.width } }
record Page<T> { List<T> items; T? first = null }
union Found<T> = Hit(T value) | Miss
function T pair<T>(T a, T b) { return a }
function List<T> firstN<T>(List<T> items, number count = 10) { return items.take(count) }
function T? largest<T>(List<T> items) where T is Comparable { return items.first }
function List<R> changed<T, R>(List<T> items, R change(T item)) { return items.map(change) }
function void show(User user, Admin admin, Account account, User? maybe, Plan plan, List<User> users, List<number> scores, List<string> names, List<Size> sizes) {
  ",
    after: "\n}\n",
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

/// The same for the list `value` of users where a list of accounts goes.
fn users_for_accounts(value: &'static str) -> Says {
    let message = laros_diagnostics::messages::T010::ItemsIntoCases {
        found: "List<User>",
        expected: "List<Account>",
        value,
        item: "User",
        name: "u",
        r#union: "Account",
    };
    laros_diagnostics::Message::from(message).into()
}
