//! "**The code the app runs stays in `bindings/`**: TypeScript or JavaScript the app imports is
//! allowed nowhere else", and a binding file is "imported by its `.ts` path" (Language
//! specification → Modules → Binding files). So an import of a script of the project's own is
//! one error, which says where such code goes, and the names it brings in aren't reported again.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error};

const SCRIPTS: [&str; 4] = [".js", ".jsx", ".tsx", ".mjs"];

/// The import of `path`, a script that no file an import can name shares its name with.
fn script(path: &str, ending: &str) -> Expected {
    error(
        Code::F054,
        &format!(
            "{path} ends with {ending}, and TypeScript or JavaScript of your own is imported only from a .ts file in bindings/"
        ),
        "Put its code in a .ts file in bindings/, and import it from there.",
    )
}

/// The import of `path`, whose name `file` has: `import` is the path that names that file.
fn named_like(path: &str, ending: &str, file: &str, import: &str) -> Expected {
    error(
        Code::F053,
        &format!("{path} ends with {ending}, and the file of that name is {file}"),
        &format!("Write \"{import}\". laros fix writes it."),
    )
    .rewritten_as(&format!("\"{import}\""))
}

/// Whether the file is there or not, wherever it is, and whatever form the import has.
#[test]
fn an_import_of_a_script_says_that_its_code_goes_in_bindings() {
    for ending in SCRIPTS {
        let paths = [
            format!("./widget{ending}"),
            format!("../ui/widget{ending}"),
            format!("~/ui/widget{ending}"),
            format!("~/bindings/widget{ending}"),
        ];
        let [beside, up, root, bindings] = &paths;
        let using = format!(
            concat!(
                "import {{ draw, Size as Big }} from «\"{}\"»\n",
                "import widget from «\"{}\"»\n",
                "import * as all from «\"{}\"»\n",
                "import {{ more }} from «\"{}\"»\n",
                "function void f(Big b, all.Size s) {{\n",
                "  draw(b, s, widget, all.draw(1), more)\n",
                "}}\n",
            ),
            beside, up, root, bindings
        );
        let errors: Vec<Expected> = paths.iter().map(|path| script(path, ending)).collect();
        assert_errors(&[("ui/use.lr", &using)], &errors);
        assert_errors(
            &[
                ("ui/use.lr", &using),
                (&format!("ui/widget{ending}"), "export function draw() {}\n"),
                (
                    &format!("bindings/widget{ending}"),
                    "export function more() {}\n",
                ),
            ],
            &errors,
        );
    }
}

/// As TypeScript's own imports are written, `"./todos.js"` for `todos.ts`: the file the path
/// means is one an import can name, so the fix is its path.
#[test]
fn a_scripts_path_with_the_name_of_a_file_an_import_can_name_is_rewritten() {
    for ending in SCRIPTS {
        assert_errors(
            &[
                (
                    "lib/use.lr",
                    &format!(
                        concat!(
                            "import {{ label }} from «\"./todos{0}\"»\n",
                            "import {{ total }} from «\"~/bindings/sums{0}\"»\n",
                            "function string f() {{ return label(total(1)) }}\n",
                        ),
                        ending
                    ),
                ),
                (
                    "lib/todos.lr",
                    "function string label(number n) { return \"a\" }\n",
                ),
                (
                    "bindings/sums.ts",
                    "export function total(n: number): number { return n }\n",
                ),
            ],
            &[
                named_like(
                    &format!("./todos{ending}"),
                    ending,
                    "lib/todos.lr",
                    "./todos",
                ),
                named_like(
                    &format!("~/bindings/sums{ending}"),
                    ending,
                    "bindings/sums.ts",
                    "~/bindings/sums.ts",
                ),
            ],
        );
    }
}

/// A script that is there is what the path names, whatever stands beside it: another file's
/// path would import other code.
#[test]
fn a_script_that_is_there_is_never_taken_for_the_file_beside_it() {
    for ending in SCRIPTS {
        assert_errors(
            &[
                (
                    "lib/use.lr",
                    &format!("import {{ label }} from «\"./todos{ending}\"»\n"),
                ),
                (
                    "lib/todos.lr",
                    "function string other(number n) { return \"a\" }\n",
                ),
                (
                    &format!("lib/todos{ending}"),
                    "export function label() {}\n",
                ),
            ],
            &[script(&format!("./todos{ending}"), ending)],
        );
    }
}

/// `chart.js` is a package's name, and a package's file is the package's.
#[test]
fn a_package_named_like_a_script_is_a_package() {
    assert_no_errors(&[(
        "lib/use.lr",
        concat!(
            "import { Chart } from \"chart.js\"\n",
            "import { draw } from \"plot/dist/plot.mjs\"\n",
            "function void f(Chart c) { draw(c) }\n",
        ),
    )]);
}
