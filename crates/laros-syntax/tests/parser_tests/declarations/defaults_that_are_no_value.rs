//! A default of `null`: "only a nullable type accepts `null`" (Language specification → Types → Nullable
//! types, rule 1). JavaScript's `undefined`, Go's `nil` and Python's `None` may be names of the program's
//! own.

use crate::{Entry, check};

/// Where a parameter or a field may have a default.
const PLACES: [(Entry, &str); 12] = [
    (
        Entry::File,
        "function void f(§) { g() }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "function void f(number n, §, string s = \"b\") { g() }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "record R { string s }\nimpl R {\n  function void f(§) { g() }\n}\n",
    ),
    (
        Entry::File,
        "interface I {\n  function void f(§)\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "component A(§) { <p>a</p> }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "component A(\n  string s,\n  §,\n) { <p>a</p> }\n",
    ),
    (Entry::File, "page A(§) { <p>a</p> }\n"),
    (Entry::File, "record R { § }\nrecord Below { string s }\n"),
    (
        Entry::File,
        "record R {\n  string s\n  §\n  number n = 1\n}\n",
    ),
    (Entry::File, "§\nrecord Below { string s }\n"),
    (Entry::Body, "§\nx = 1\n"),
    (Entry::File, "component A() {\n  §\n  <p>a</p>\n}\n"),
];

#[test]
fn a_nullable_type_with_a_default_of_null_has_no_error() {
    for (entry, place) in PLACES {
        for ty in [
            "string?",
            "List<string>?",
            "Map<string, User>?",
            "User?",
            "ui.Todo?",
            "(() => void)?",
            "((number) => string?)?",
        ] {
            for value in ["null", "b", "if (b) null else c"] {
                let input = place.replace('§', &format!("{ty} a = {value}"));
                assert_eq!(check(entry, &input).diags, [], "{input:?}");
            }
        }
        for whole in [
            "Choice a = None",
            "Choice? a = None",
            "number a = undefined2",
            "string a = nil",
        ] {
            let input = place.replace('§', whole);
            assert_eq!(check(entry, &input).diags, [], "{input:?}");
        }
    }
}
