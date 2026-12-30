//! A package's saved file that can't be read, for example after a merge conflict: "an error at each import of the
//! package, which asks for `laros add` again. Until then nothing is known of the package, as if its types weren't
//! saved" (Compiler → 17. The command line and the driver → The saved file, as data).

use laros_diagnostics::messages::F062;

use crate::{Expected, assert_errors, assert_no_errors, error};

/// Saved by `laros add`, with one function.
const SAVED: &str = r#"{
  "exports": { ".": { "open": { "value": { "named": { "name": "open" } } } }, "./colors": {} },
  "types": { "open": { "calls": [{ "params": [], "returns": "number" }] } }
}"#;

/// The same file as git leaves it when two branches changed the function.
const CONFLICT: &str = r#"{
  "exports": { ".": { "open": { "value": { "named": { "name": "open" } } } }, "./colors": {} },
<<<<<<< HEAD
  "types": { "open": { "calls": [{ "params": [], "returns": "number" }] } }
=======
  "types": { "open": { "calls": [{ "params": [], "returns": "string" }] } }
>>>>>>> charts
}"#;

fn unreadable(package: &str) -> Expected {
    error(F062 { package })
}

/// The names are declared all the same, so what uses one has no error, whatever the package has.
#[test]
fn each_import_of_the_package_has_the_error_and_nothing_else_does() {
    assert_errors(
        &[
            (
                "lib/a.component.lr",
                concat!(
                    "import { open, Chart, Chart as Drawn } from «\"charts\"»\n",
                    "import kit from «\"charts\"»\n",
                    "import * as all from «\"charts\"»\n",
                    "import { darker } from «\"charts/colors\"»\n",
                    "kit.register(1)\n",
                    "function void f(Chart c, Drawn d, all.Bar b) { open(c, d, kit.of(b), all.x, darker) }\n",
                ),
            ),
            (
                "lib/b.lr",
                "import { open } from «\"charts\"»\nfunction void g() { open() }\n",
            ),
            // One that uses another package, which can be read.
            (
                "lib/c.lr",
                "import { open } from \"maps\"\nfunction void h() { open() }\n",
            ),
            (".laros/npm/charts.json", CONFLICT),
            (".laros/npm/maps.json", SAVED),
        ],
        &["charts"; 5].map(unreadable),
    );
}

#[test]
fn a_package_with_a_scope_is_named_with_it() {
    assert_errors(
        &[
            (
                "lib/a.lr",
                concat!(
                    "import { open } from «\"@acme/charts\"»\n",
                    "import { darker } from «\"@acme/charts/colors\"»\n",
                    "function void f() { open(darker) }\n",
                ),
            ),
            (".laros/npm/@acme/charts.json", CONFLICT),
        ],
        &["@acme/charts"; 2].map(unreadable),
    );
}

/// The file mended, and a package that nobody has saved.
#[test]
fn a_file_that_can_be_read_and_one_that_is_not_there_have_no_error() {
    let using = (
        "lib/a.lr",
        "import { open } from \"charts\"\nfunction void f() { open() }\n",
    );
    assert_no_errors(&[using, (".laros/npm/charts.json", SAVED)]);
    assert_no_errors(&[using]);
}
