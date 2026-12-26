//! In `let a = 1, b = 2` "every name counts as declared" (Language specification → Declarations →
//! The order of parts). So the one error is the only one, however the names are used, and a name
//! that nothing declares is reported as ever, also in a value there.

use laros_diagnostics::messages::S182;

use crate::{
    Expected, assert_declares, assert_errors, error, no_foreign_type, unknown, unknown_or_text,
};

const PATH: &str = "lib/a.lr";

/// The whole of each mistake, a type in it that isn't Laros's, and uses of the names.
const SEVERAL: [(&str, Option<&str>, &str); 9] = [
    ("«let a = 1, b = 2»", None, "«a», «b»"),
    (
        "«const a = 1, b = 2, c = 3, d = 4»",
        None,
        "«b», «c», «d», «a»",
    ),
    ("«var a, b»", None, "«a», «b»"),
    ("«let a: number, b: string = \"b\"»", None, "«a», «b»"),
    // A later value may read an earlier name.
    ("«const a = 1, b = a»", None, "«a», «b»"),
    ("«const a = (x: number) => x, b = a(1)»", None, "«a»(«b»)"),
    ("«number a = 1, b = 2»", None, "«a», «b»"),
    ("««int» a = 1, b = 2»", Some("int"), "«a», «b»"),
    // With no value behind the first name, the type has no error of its own.
    ("«String a, b = \"x\"»", None, "«a», «b»"),
];

fn one_at_a_time() -> Expected {
    error(S182 {})
}

#[test]
fn every_one_of_several_variables_is_declared() {
    for text in [
        "§\nfunction void go() { log.info(¤, «wrong1») }\n",
        "function void go() {\n  §\n  log.info(¤, «wrong1»)\n}\n",
        "function void f(() => void g) { g() }\nfunction void go() {\n  f(() => {\n    §\n    log.info(¤, «wrong1»)\n  })\n}\n",
    ] {
        for (written, foreign, uses) in SEVERAL {
            let mut expected = vec![one_at_a_time()];
            expected.extend(foreign.map(no_foreign_type));
            expected.push(unknown_or_text("wrong1"));
            assert_declares((PATH, text), (written, ""), uses, &expected);
        }
    }
}

#[test]
fn every_one_of_several_variables_can_be_imported() {
    let reader = "import { a, b } from \"./a\"\nfunction void f() { log.info(a, b, «wrong1») }\n";
    assert_errors(
        &[(PATH, "«let a = 1, b = 2»\n"), ("lib/b.lr", reader)],
        &[one_at_a_time(), unknown_or_text("wrong1")],
    );
}

#[test]
fn an_unknown_name_in_the_value_of_one_of_several_variables_is_reported() {
    let text =
        "function void go() {\n  «let first = «wrong1», second = first»\n  log.info(second)\n}\n";
    assert_errors(&[(PATH, text)], &[one_at_a_time(), unknown("wrong1", None)]);
}
