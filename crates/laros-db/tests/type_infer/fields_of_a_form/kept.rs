//! "A `Field` is passed down as a prop and nothing else: never kept in state, a store, a record or a list, returned, or
//! sent" (API reference → 11.1 Forms).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T001;

use crate::lost_parts::{errors_of_all_stages, unmarked};
use crate::programs::assert_no_row_is_wrong;

const COMPONENT: &str = "ui/a.component.lr";
const LIB: &str = "lib/a.lr";
const STORE: &str = "lib/a.store.lr";

/// Checks that a `Field` at each `«…»` has the error that it's a prop, and that there's no other.
fn assert_errors(rows: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for (path, marked) in rows {
        let says: Vec<Message> = (marked.matches('«'))
            .map(|_| T001::FieldIsAProp {}.into())
            .collect();
        let (text, expected) = unmarked(path, marked, &says);
        let found = errors_of_all_stages(path, &text);
        if found != expected {
            wrong.push(format!("{marked}\n  has {found:#?}"));
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}

#[test]
fn a_field_is_kept_nowhere_and_never_returned() {
    assert_errors(&[
        (LIB, "record Kept { «Field<string>» title }\n"),
        (LIB, "record Kept { List<«Field<string>»> titles }\n"),
        (LIB, "union Kept = Nothing | Title(«Field<string>» title)\n"),
        (
            LIB,
            "function number f(«Field<string>» title) { return 1 }\n",
        ),
        (LIB, "function number f<T>(«Field<T>» title) { return 1 }\n"),
        (LIB, "function «Field<string>»? f() { return null }\n"),
        (
            LIB,
            "function void f(void show(«Field<string>» title)) {}\n",
        ),
        (STORE, "store Kept { mut «Field<string>»? title = null }\n"),
        (
            COMPONENT,
            "component Kept(Field<string> title) {\n  mut «Field<string>»? last = null\n  <input field=@{title} />\n}\n",
        ),
        (
            COMPONENT,
            "component Kept(Field<string> title) {\n  derived «Field<string>» same = title\n  <input field=@{title} />\n}\n",
        ),
        (
            COMPONENT,
            "component Kept(Field<string> title) {\n  function void show(«Field<string>» shown) {}\n  <input field=@{title} />\n}\n",
        ),
        // A prop that holds fields, or hands one out, is none itself.
        (
            COMPONENT,
            "component Kept(List<«Field<string>»> titles) { <p>None</p> }\n",
        ),
        (
            COMPONENT,
            "component Kept(void pick(«Field<string>» title)) { <p>None</p> }\n",
        ),
    ]);
}

#[test]
fn a_components_prop_is_a_field_and_a_variable_keeps_its_value() {
    assert_errors(&[
        (
            COMPONENT,
            "component Taken(Field<string> title) { <input field=@{title} /> }\n",
        ),
        (
            COMPONENT,
            "component Taken(string label, Field<string>? title) { <p>@{label}: @{title ?? nothing}</p> }\n",
        ),
        (
            COMPONENT,
            "component Taken<T>(Field<T> title) { <button disabled=@{!title.edited}>Save</button> }\n",
        ),
        (
            COMPONENT,
            "component Taken(Field<string> title) {\n  derived string same = title\n  derived List<string> all = [title, same]\n  <input field=@{title} />\n}\n",
        ),
        // The name of a field, which a check has, is no `Field`.
        (
            LIB,
            "record Kept { FieldName<Kept>? name; FieldCheck? check }\n",
        ),
    ]);
}
