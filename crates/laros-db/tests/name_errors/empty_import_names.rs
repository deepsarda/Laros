//! An export's name written as a string and left empty, `import { "" as x } from "pkg"`. A path is
//! "never empty. The same holds for a name written as a string" (Language specification → Modules
//! → Imports, rules 2 and 6), so it's an error at the quotes, whatever the file it names shares.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown};

fn empty() -> Expected {
    error(
        Code::F051,
        "this imported name is empty",
        "Write the export's name between the quotes.",
    )
}

/// A name that can't be found is the same mistake, so a file that declares none has no error of
/// its own for it, and the alias is declared all the same, "as `Unknown`".
#[test]
fn an_empty_name_is_the_one_error_whatever_its_imported_from() {
    let uses = "function void f() { x() }\n";
    let from = |path: &str| format!("import {{ «\"\"» as x }} from \"{path}\"\n{uses}");
    assert_errors(
        &[
            ("app/b.lr", "function void g() { }\n"),
            ("bindings/b.ts", "export function g(): void {}\n"),
            ("app/package.lr", &from("pkg")),
            ("app/laros.lr", &from("./b")),
            ("app/binding.lr", &from("~/bindings/b.ts")),
        ],
        &[empty(), empty(), empty()],
    );
}

#[test]
fn each_empty_name_of_an_import_is_an_error_and_the_names_beside_them_none() {
    assert_errors(
        &[(
            "app/a.lr",
            concat!(
                "import { «\"\"» as x, \"$t\" as t, «\"\"» as y } from \"pkg\"\n",
                "function void f() {\n",
                "  x()\n",
                "  y()\n",
                "  t()\n",
                "  «z»()\n",
                "}\n",
            ),
        )],
        &[empty(), empty(), unknown("z", None)],
    );
}

/// The path's own mistake is another one, with a fix of its own.
#[test]
fn an_empty_name_and_a_wrong_path_are_two_errors() {
    assert_errors(
        &[
            (
                "app/a.lr",
                "import { «\"\"» as x } from «\"./nope\"»\nfunction void f() { x() }\n",
            ),
            (
                "app/b.lr",
                "import { «\"\"» as x } from «\"\"»\nfunction void f() { x() }\n",
            ),
        ],
        &[
            empty(),
            error(
                Code::F002,
                "./nope names no file: there's no app/nope.lr",
                "Check the path.",
            ),
            empty(),
            error(
                Code::F050,
                "this import's path is empty",
                "Write the path of a file, as in \"./card\", or a package's name, as in \"chart.js\".",
            ),
        ],
    );
}

/// `''` is an empty name in the wrong quotes, and `laros fix` puts the right ones there: it's
/// still empty then.
#[test]
fn an_empty_name_in_single_quotes_is_the_quotes_error_and_its_own() {
    assert_errors(
        &[("app/a.lr", "import { ««''»» as x } from \"pkg\"\n")],
        &[
            empty(),
            error(
                Code::S006,
                "strings use double quotes, and '' uses single ones",
                "Write \"\". laros fix writes it.",
            )
            .rewritten_as("\"\""),
        ],
    );
}

/// An asset "is imported with one name", so a list of names is the mistake, whatever is in it: the
/// fix leaves no quotes to write a name between.
#[test]
fn an_empty_name_in_an_assets_list_is_the_lists_error() {
    assert_errors(
        &[
            ("app/hero.png", "png"),
            (
                "app/a.lr",
                "import { \"\" as x } from «\"./hero.png\"»\nfunction void f() { x() }\n",
            ),
        ],
        &[error(
            Code::F033,
            "./hero.png is an asset, which is imported with one name",
            "Import it with one name of your choosing, like import hero from \"./hero.png\".",
        )],
    );
}
