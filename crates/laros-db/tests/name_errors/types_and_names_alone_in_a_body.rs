//! A line of a body that shows markup and is a type and a name is a declaration that "stops after its
//! name" (Language specification → Declarations → Values), so the name counts as declared: what
//! reads it below has no error, and the missing value is the one there is. A type that Laros doesn't have,
//! like `int`, comes first on its line.

use crate::{assert_declares, assert_errors, no_foreign_type, no_value};

/// Bodies with `§` for the declaration of `a`, and `¤` where what's below reads it.
const BODIES: [&str; 4] = [
    "component A() {\n  §\n  <p class=@{¤}>@{¤}</p>\n}\n",
    "page Home() {\n  <p>x</p>\n  §\n  <p>@{¤}</p>\n}\n",
    "component A(boolean z) {\n  if (z) {\n    §\n    <p>@{¤}</p>\n  }\n}\n",
    "component A(string s) {\n  match (s) {\n    \"x\" => {\n      §\n      <p>@{¤}</p>\n    }\n    _ => <p>y</p>\n  }\n}\n",
];

/// The path of a file that takes the declaration of `body`.
fn file_of(body: &str) -> &'static str {
    if body.starts_with("page") {
        "routes/page.lr"
    } else {
        "ui/a.component.lr"
    }
}

#[test]
fn a_name_after_a_type_alone_is_declared_for_what_reads_it() {
    for body in BODIES {
        for (written, error) in [
            ("«int» a", no_foreign_type("int")),
            ("«bool» a", no_foreign_type("bool")),
            ("string «a»", no_value("string a", Some("\"\""))),
            ("number? «a»", no_value("number? a", Some("null"))),
        ] {
            let expected = [error];
            assert_declares((file_of(body), body), (written, ""), "«a»", &expected);
        }
    }
}

#[test]
fn a_name_after_a_type_of_yours_alone_is_declared_too() {
    for body in BODIES {
        let source = body.replace('§', "Todo «a»").replace('¤', "a");
        println!("{source}");
        let todo = "record Todo { string s }\n";
        let path = file_of(body);
        assert_errors(
            &[(path, &format!("{source}{todo}"))],
            &[no_value("Todo a", None)],
        );
        assert_errors(
            &[
                (
                    path,
                    &format!("import {{ Todo }} from \"~/ui/b\"\n{source}"),
                ),
                ("ui/b.lr", todo),
            ],
            &[no_value("Todo a", None)],
        );
    }
}
