//! The tag of a generic component: a call with its attributes as named arguments.

use laros_diagnostics::messages::{T010, T013, T023};

use super::mismatch;
use crate::programs::{
    Around, Program, Says, assert_no_row_is_wrong, assert_rows, types_of_generic_tags,
};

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

fn no_one_type(first: &'static str, second: &'static str) -> Says {
    T013::NoOneTypeInATag {
        tag: "Choice",
        param: "T",
        first,
        second,
    }
    .into()
}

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
            (
                "<«Choice» first=@{\"a\"} other=@{3} />",
                vec![no_one_type("string", "number")],
            ),
            // A tag can't have `< >`, so the error is the one that `[]` has everywhere.
            (
                "<Names items=@{«[]»} />",
                vec![T010::UnreadableEmptyList {}.into()],
            ),
        ],
    );
}

#[test]
fn each_tag_of_a_generic_component_keeps_what_its_type_parameters_became() {
    let rows: &[(&str, &[&str])] = &[
        (
            "<Rows items=@{users} row=@{(User u) => <b>@{u.name}</b>} />",
            &["Rows <User>"],
        ),
        (
            "<Rows items=@{[]} row=@{(User u) => <b>@{u.name}</b>} />",
            &["Rows <User>"],
        ),
        (
            "<Choice first=@{admin} other=@{account} />",
            &["Choice <Account>"],
        ),
        // In the order of `< >`, not of the attributes.
        (
            "<Both value=@{3} name=@{\"a\"} />",
            &["Both <string, number>"],
        ),
        // A text without `@{…}` around it is a `string` too.
        ("<Both value=@{3} name=\"a\" />", &["Both <string, number>"]),
        (
            "<Choice first=\"a\" other=\"b @{admin.level}\" />",
            &["Choice <string>"],
        ),
        // Each tag has its own, also one inside another, or in a lambda.
        (
            "<div><Choice first=@{1} other=@{2} /> <Choice first=@{\"a\"} other=@{\"b\"} /></div>",
            &["Choice <number>", "Choice <string>"],
        ),
        (
            "<Rows items=@{users} row=@{(User u) => <Choice first=@{u.name} other=\"b\" />} />",
            &["Rows <User>", "Choice <string>"],
        ),
        (
            "<div>@for (User u of users; key u.name) { <Names items=@{[u]} /> }</div>",
            &["Names <User>"],
        ),
        // The type parameter of the component around it.
        ("<Names items=@{own} />", &["Names <T>"]),
        ("<Choice first=@{own} other=@{[]} />", &["Choice <List<T>>"]),
        ("<div><Title text=\"a\" /></div>", &[]),
    ];
    let mut wrong = Vec::new();
    for (row, expected) in rows {
        let source = format!(
            "\
record User {{ string name }}
record Admin {{ string name; number level }}
union Account = type User | type Admin
component Rows<T>(List<T> items, Markup row(T item)) {{ <h2>All</h2> }}
component Choice<T>(T first, T other) {{ <p>Choose</p> }}
component Names<T>(List<T> items) {{ <p>Names</p> }}
component Both<K, V>(K name, V value) {{ <p>Both</p> }}
component Title(string text) {{ <h1>@{{text}}</h1> }}
component Home<T>(List<User> users, Admin admin, Account account, List<T> own) {{
  {row}
}}
"
        );
        let program = Program {
            path: "ui/a.component.lr",
            item: "Home",
            source: &source,
            beside: &[],
        };
        match types_of_generic_tags(program) {
            Ok(found) if found == *expected => {}
            Ok(found) => wrong.push(format!("{row}\n  has {found:#?}")),
            Err(errors) => wrong.push(format!("{row}\n  is right, and has:\n{errors}")),
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}
