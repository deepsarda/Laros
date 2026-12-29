//! The tag of a generic component: a call with its attributes as named arguments.

use laros_diagnostics::messages::{T010, T023};

use super::mismatch;
use crate::programs::{Around, assert_rows};

const IN_A_COMPONENT: Around = Around {
    path: "ui/a.component.lr",
    item: "Home",
    before: "\
record User { string name }
record Admin { string name; number level }
union Account = type User | type Admin
component Rows<T>(List<T> items, Markup row(T item), string title = \"All\") { <h2>@{title}</h2> }
component Choice<T>(T first, T other) { <p>Choose</p> }
component Names<T>(List<T> items) { <p>Names</p> }
component Home(List<User> users, Admin admin, Account account) {
  ",
    after: "\n}\n",
};

#[test]
fn a_generic_component_gets_its_types_from_its_attributes_in_any_order() {
    assert_rows(
        IN_A_COMPONENT,
        &[
            (
                "<Rows items=@{users} row=@{(User u) => <b>@{u.name}</b>} />",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.name: string",
                    "<b>@{u.name}</b>: Markup",
                    "(User u) => <b>@{u.name}</b>: (User) => Markup",
                ],
            ),
            (
                "<Rows row=@{(User u) => <b>@{u.name}</b>} title=\"People\" items=@{users} />",
                &[
                    "u: User",
                    "u.name: string",
                    "<b>@{u.name}</b>: Markup",
                    "(User u) => <b>@{u.name}</b>: (User) => Markup",
                    "users: List<User>",
                ],
            ),
            (
                "<Rows items=@{[]} row=@{(User u) => <b>@{u.name}</b>} />",
                &[
                    "[]: List<User>",
                    "u: User",
                    "u.name: string",
                    "<b>@{u.name}</b>: Markup",
                    "(User u) => <b>@{u.name}</b>: (User) => Markup",
                ],
            ),
            (
                "<Choice first=@{admin} other=@{account} />",
                &["admin: Admin", "account: Account"],
            ),
            (
                "<Choice first=@{account} other=@{admin} />",
                &["account: Account", "admin: Admin"],
            ),
        ],
        vec![
            (
                "<Rows items=@{«3»} row=@{(User u) => <b>@{u.name}</b>} />",
                vec![mismatch("number", "List<User>")],
            ),
            (
                "<«Rows» items=@{users} />",
                vec![
                    T023::MissingProp {
                        component: "Rows",
                        prop: "row",
                    }
                    .into(),
                ],
            ),
            // A tag can't have `< >`, so the error is the one that `[]` has everywhere.
            (
                "<Names items=@{«[]»} />",
                vec![T010::UnreadableEmptyList {}.into()],
            ),
        ],
    );
}
