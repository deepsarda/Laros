//! "A path is relative, starting with `./` or `../`, or starts at the project root with `~/`", and
//! one that matches a file only when letter case is ignored "is a compile error that names the
//! real spelling, and `laros fix` corrects it" (Language specification → Modules → Imports). The
//! spelling it writes leads from the importing file's folder to the real file.
//!
//! "A `..` may stand anywhere in it, and goes up one folder from where the path is by then …
//! whether or not there is a folder `x`. A path never climbs above the project root, not even to
//! come back down" (under Where a file is found, rule 2). Both forms go by that one rule.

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
        // One that goes up in its middle is written the short way.
        ("lib/x/a.lr", "./../x/../B", "lib/b.lr", "../b"),
        ("lib/x/a.lr", "~/lib/x/../B", "lib/b.lr", "~/lib/b"),
        ("use.lr", "~/x/../lib/B", "lib/b.lr", "~/lib/b"),
        ("lib/a.lr", "~/lib/../B", "b.lr", "~/b"),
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

/// The files the paths below lead to, each with a name `f`. Beside each folder on the way stands
/// one of the same name that has no `f`, so reading a path another way is an error.
const FILES: [(&str, &str); 7] = [
    ("lib/b.lr", SHARED),
    ("b.lr", "export function void root() { }\n"),
    ("lib/x/b.lr", "export function void inX() { }\n"),
    ("lib/x/y/b.lr", "export function void inY() { }\n"),
    ("x/b.lr", "export function void inOtherX() { }\n"),
    ("bindings/x.ts", "export function f(): void {}\n"),
    ("hero.png", ""),
];

/// Each file that imports, and the same place written from the root and from that file's folder.
const TWINS: [(&str, &str, &str); 7] = [
    ("use.lr", "~/lib/x/../", "./lib/x/../"),
    ("use.lr", "~/x/../lib/", "./x/../lib/"),
    ("lib/a.lr", "~/lib/x/../", "./x/../"),
    ("lib/x/a.lr", "~/lib/x/../", "./../x/../"),
    ("lib/x/a.lr", "~/lib/x/y/../../", "../x/y/../../"),
    ("lib/x/y/a.lr", "~/x/../lib/", "../../../x/../lib/"),
    // A folder that isn't there.
    ("lib/x/a.lr", "~/lib/none/../", "../none/../"),
];

#[test]
fn a_path_that_goes_up_in_its_middle_names_the_file_it_leads_to() {
    for (importer, from_root, from_folder) in TWINS {
        for folder in [from_root, from_folder] {
            println!("{importer} imports {folder}b");
            let import = format!("import {{ f }} from \"{folder}b\"\n{USE}");
            let mut files = vec![(importer, import.as_str())];
            files.extend(FILES);
            assert_no_errors(&files);
            // It's the path that counts, and not the folders the project has.
            assert_no_errors(&[(importer, &import), ("lib/b.lr", SHARED)]);
        }
    }
    // An asset and a binding file, each named with its ending.
    for (importer, root) in [
        ("use.lr", "~/lib/../"),
        ("use.lr", "./lib/../"),
        ("lib/x/a.lr", "~/lib/x/../../"),
        ("lib/x/a.lr", "../../lib/../"),
    ] {
        println!("{importer} imports from {root}");
        let import = format!(
            concat!(
                "import hero from \"{}hero.png\"\n",
                "import {{ f }} from \"{}bindings/x.ts\"\n",
                "function void g() {{ f(); log.info(hero.url) }}\n",
            ),
            root, root
        );
        let mut files = vec![(importer, import.as_str())];
        files.extend(FILES);
        assert_no_errors(&files);
    }
}

/// What a path that names no file is told is about where it leads, in both forms.
#[test]
fn a_path_that_goes_up_in_its_middle_to_no_file_is_told_which_file_is_not_there() {
    let missing = |written: &str, file: &str| {
        error(
            Code::F002,
            &format!("{written} names no file: there's no {file}"),
            "Check the path.",
        )
    };
    for (importer, from_root, from_folder) in TWINS {
        for folder in [from_root, from_folder] {
            println!("{importer} imports {folder}c");
            let import = format!("import {{ f }} from «\"{folder}c\"»\n{USE}");
            let mut files = vec![(importer, import.as_str())];
            files.extend(FILES);
            assert_errors(&files, &[missing(&format!("{folder}c"), "lib/c.lr")]);
        }
    }
    for root in ["~/lib/../", "../../lib/../"] {
        let import = format!(
            concat!(
                "import hero from «\"{}none.png\"»\n",
                "import {{ f }} from «\"{}bindings/none.ts\"»\n",
                "function void g() {{ f(); log.info(hero.url) }}\n",
            ),
            root, root
        );
        let mut files = vec![("lib/x/a.lr", import.as_str())];
        files.extend(FILES);
        assert_errors(
            &files,
            &[
                missing(&format!("{root}none.png"), "none.png"),
                missing(&format!("{root}bindings/none.ts"), "bindings/none.ts"),
            ],
        );
    }
}

/// A script's ending on a Laros file, and `.lr`, which an import leaves off.
#[test]
fn an_ending_on_a_path_that_goes_up_in_its_middle_is_told_as_on_any_other() {
    for (folder, right) in [("~/lib/x/../", "~/lib/b"), ("../x/../", "../b")] {
        let import = format!("import {{ f }} from «\"{folder}b.js\"»\n{USE}");
        assert_errors(
            &[("lib/x/a.lr", &import), ("lib/b.lr", SHARED)],
            &[error(
                Code::F053,
                &format!("{folder}b.js ends with .js, and the file of that name is lib/b.lr"),
                &format!("Write \"{right}\". laros fix writes it."),
            )
            .rewritten_as(&format!("\"{right}\""))],
        );
        let import = format!("import {{ f }} from «\"{folder}b.lr\"»\n{USE}");
        assert_errors(
            &[("lib/x/a.lr", &import), ("lib/b.lr", SHARED)],
            &[error(
                Code::F027,
                &format!("{folder}b.lr ends with .lr, which an import leaves off"),
                &format!("Write \"{folder}b\". laros fix writes it."),
            )
            .rewritten_as(&format!("\"{folder}b\""))],
        );
    }
}

/// `F022`, at the import of `path`.
fn outside(path: &str) -> Expected {
    error(
        Code::F022,
        &format!("{path} leads out of the project"),
        "Write a path that stays inside the project, starting with ./, ../ or ~/.",
    )
}

#[test]
fn a_path_that_climbs_above_the_root_leads_out_of_the_project_wherever_it_ends() {
    for (importer, path) in [
        ("use.lr", "~/x/../../b"),
        ("use.lr", "~/../lib/b"),
        ("use.lr", "~/.."),
        ("lib/x/y/a.lr", "~/.."),
        ("use.lr", "./x/../../lib/b"),
        ("lib/x/y/a.lr", "~/../b"),
        ("lib/x/y/a.lr", "~/x/../../b"),
        ("lib/x/y/a.lr", "~/lib/../../lib/b"),
        ("lib/x/y/a.lr", "../../../../lib/b"),
        ("lib/x/y/a.lr", "../../../x/../../lib/b"),
    ] {
        println!("{importer} imports {path}");
        let import = format!("import {{ f }} from «\"{path}\"»\n{USE}");
        let mut files = vec![(importer, import.as_str())];
        files.extend(FILES);
        assert_errors(&files, &[outside(path)]);
    }
    for root in ["~/../", "~/lib/../../", "../../../"] {
        let import = format!(
            concat!(
                "import hero from «\"{}hero.png\"»\n",
                "import {{ f }} from «\"{}bindings/x.ts\"»\n",
                "function void g() {{ f(); log.info(hero.url) }}\n",
            ),
            root, root
        );
        let mut files = vec![("lib/x/a.lr", import.as_str())];
        files.extend(FILES);
        assert_errors(
            &files,
            &[
                outside(&format!("{root}hero.png")),
                outside(&format!("{root}bindings/x.ts")),
            ],
        );
    }
}

#[test]
fn a_path_that_leads_out_of_the_project_is_the_imports_one_error() {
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
