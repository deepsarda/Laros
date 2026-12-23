//! "A path is relative, starting with `./` or `../`, or starts at the project root with `~/`", and
//! one that matches a file only when letter case is ignored "is a compile error that names the
//! real spelling, and `laros fix` corrects it" (Language specification → Modules → Imports). The
//! spelling it writes leads from the importing file's folder to the real file.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error};

const SHARED: &str = "export function void f() { }\n";
const USE: &str = "function void g() { f() }\n";

#[test]
fn a_path_in_another_letter_case_is_rewritten_from_the_importing_files_folder() {
    for (importer, written, file, right) in [
        ("lib/a.lr", "./B", "lib/b.lr", "./b"),
        ("use.lr", "./lib/B", "lib/b.lr", "./lib/b"),
        ("use.lr", "./Lib/b", "lib/b.lr", "./lib/b"),
        ("lib/a.lr", "./sub/B", "lib/sub/b.lr", "./sub/b"),
        ("lib/a.lr", "../B", "b.lr", "../b"),
        ("lib/x/a.lr", "../B", "lib/b.lr", "../b"),
        ("lib/x/a.lr", "../y/B", "lib/y/b.lr", "../y/b"),
        (
            "lib/x/a.lr",
            "../../shared/B",
            "shared/b.lr",
            "../../shared/b",
        ),
        // Two folders of the same name, and a file named like the folder it's in.
        ("lib/x/lib/a.lr", "../../x/B", "lib/x/b.lr", "../b"),
        ("lib/lib/a.lr", "../LIB", "lib/lib.lr", "../lib"),
        ("x/lib/a.lr", "../../y/lib/B", "y/lib/b.lr", "../../y/lib/b"),
        ("lib/x/a.lr", "~/lib/B", "lib/b.lr", "~/lib/b"),
    ] {
        println!("{importer} imports {written}");
        let import = format!("import {{ f }} from «\"{written}\"»\n{USE}");
        assert_errors(
            &[(importer, &import), (file, SHARED)],
            &[error(
                Code::F003,
                &format!("{written} names the file {file} in another letter case"),
                &format!("Write \"{right}\". laros fix writes it."),
            )
            .rewritten_as(&format!("\"{right}\""))],
        );
        // What it says to write is right.
        let import = format!("import {{ f }} from \"{right}\"\n{USE}");
        assert_no_errors(&[(importer, &import), (file, SHARED)]);
    }
}

#[test]
fn a_path_that_leads_out_of_the_project_is_the_imports_one_error() {
    let outside = |path: &str| -> Expected {
        error(
            Code::F022,
            &format!("{path} leads out of the project"),
            "Write a path that stays inside the project, starting with ./, ../ or ~/.",
        )
    };
    assert_errors(
        &[
            (
                "lib/a.lr",
                concat!(
                    "import { f } from «\"../../b\"»\n",
                    "import { T } from «\"~/../b\"»\n",
                    "import * as b from «\"../x/../../b\"»\n",
                    "function void g(T t) { f(); b.h() }\n",
                ),
            ),
            (
                "use.lr",
                "import { f } from «\"../b\"»\nfunction void g() { f() }\n",
            ),
            ("b.lr", SHARED),
        ],
        &[
            outside("../../b"),
            outside("~/../b"),
            outside("../x/../../b"),
            outside("../b"),
        ],
    );
}
