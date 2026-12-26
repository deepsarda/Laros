//! An export's name written as a string and left empty, `import { "" as x } from "pkg"`. A path is
//! "never empty. The same holds for a name written as a string" (Language specification → Modules
//! → Imports, rules 2 and 6), so it's an error at the quotes, whatever the file it names shares.

use laros_diagnostics::{
    NoteId,
    messages::{F002, S006, S065},
};

use crate::{Expected, assert_errors, error, unknown_function};

fn empty() -> Expected {
    error(S065::NameInQuotes {})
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
fn an_empty_name_of_an_import_is_an_error_and_the_names_beside_it_none() {
    assert_errors(
        &[(
            "app/a.lr",
            concat!(
                "import { «\"\"» as x, \"$t\" as t } from \"pkg\"\n",
                "function void f() {\n",
                "  x()\n",
                "  t()\n",
                "  «z»()\n",
                "}\n",
            ),
        )],
        &[empty(), unknown_function("z")],
    );
}

/// The path's own mistake is another one, with a fix of its own.
#[test]
fn an_empty_name_and_a_wrong_path_are_two_errors() {
    assert_errors(
        &[(
            "app/a.lr",
            "import { «\"\"» as x } from «\"./nope\"»\nfunction void f() { x() }\n",
        )],
        &[
            empty(),
            error(F002::Unknown {
                found: "./nope",
                file: "app/nope.lr",
            }),
        ],
    );
}

/// `''` is an empty name in the wrong quotes, and `laros fix` puts the right ones there: it's
/// still empty then, which is the line's next error.
#[test]
fn an_empty_name_in_single_quotes_is_the_quotes_error() {
    assert_errors(
        &[("app/a.lr", "import { «''» as x } from \"pkg\"\n")],
        &[error(S006 {
            found: "''",
            words: NoteId::SingleQuotes,
            right: "\"\"",
        })
        .rewritten_as("\"\"")],
    );
}
