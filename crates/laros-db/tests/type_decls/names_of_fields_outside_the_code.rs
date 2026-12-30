//! `@named` on a field: the name that it has in JSON, in a form and wherever else a value leaves the code (API
//! reference → 3.7 `json`).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{S020, T034};

use crate::marked_rows::{Around, assert_rows};

fn same(ty: &str, name: &str) -> Vec<Message> {
    vec![T034::SameFieldName { r#type: ty, name }.into()]
}

/// "Two fields of one record with one outside name, given or their own, are a compile error."
#[test]
fn two_fields_have_two_names_outside_the_code() {
    let around = Around {
        path: "lib/a.lr",
        ..Around::default()
    };
    assert_rows(
        around,
        vec![
            (
                "record User { string id; «@named(\"id\") string key» }",
                same("User", "id"),
            ),
            (
                "record User { @named(\"id\") string key; «string id» }",
                same("User", "id"),
            ),
            (
                "record User { @named(\"ID\") string id; string name; «@named(\"ID\") string key» }",
                same("User", "ID"),
            ),
            (
                "union Status = Open | Paid(string id, @named(\"id\") string «key»)",
                same("Paid", "id"),
            ),
            // A field that has no name yet is marked as a whole, so the error has a line.
            (
                "union A = Contact(string x, «@named(\"x\") string»«»)",
                [
                    same("Contact", "x"),
                    vec![S020::NameAfterAType { kind: "field" }.into()],
                ]
                .concat(),
            ),
            (
                "record Sms { @named(\"From\") string from; @named(\"Body\") string body }",
                vec![],
            ),
            // The name in the code is free again.
            (
                "record Pair { @named(\"b\") string a; @named(\"a\") string b }",
                vec![],
            ),
            // Each case has names of its own.
            (
                "union Status = Open(string id) | Paid(@named(\"id\") string key)",
                vec![],
            ),
        ],
    );
}
