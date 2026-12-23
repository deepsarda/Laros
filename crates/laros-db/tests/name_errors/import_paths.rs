//! An import whose path or name can't be found (Language specification → Modules → Imports, rule
//! 2 and Where a file is found, and What a module shares). A path is "never empty", and names one
//! file: a folder is none.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error};

const NAMES: &str =
    "Write the path of a file, as in \"./card\", or a package's name, as in \"chart.js\".";

fn empty(fix: &str) -> Expected {
    error(Code::F050, "this import's path is empty", fix)
}

fn no_file(path: &str, file: &str) -> Expected {
    error(
        Code::F002,
        &format!("{path} names no file: there's no {file}"),
        "Check the path.",
    )
}

/// [`no_file`], where `near` is the nearest file of the folder.
fn nearest(path: &str, file: &str, near: &str) -> Expected {
    error(
        Code::F002,
        &format!("{path} names no file: there's no {file}"),
        &format!("Check the path. The folder holds {near}."),
    )
}

/// Its names are declared all the same, as any failed import's are.
#[test]
fn an_empty_path_is_the_imports_one_error() {
    assert_errors(
        &[(
            "lib/a.component.lr",
            concat!(
                "import { a, B as C } from «\"\"»\n",
                "import d from «\"\"»\n",
                "import * as e from «\"\"»\n",
                "import «\"\"»\n",
                "d.register(1)\n",
                "function void f(C c, e.Thing t) { a(c, t, d, e.x) }\n",
            ),
        )],
        &[
            empty(NAMES),
            empty(NAMES),
            empty(NAMES),
            empty("Write the path of a package's stylesheet, as in \"leaflet/dist/leaflet.css\"."),
        ],
    );
}

#[test]
fn a_folder_is_no_file_even_one_that_holds_an_index() {
    assert_errors(
        &[
            ("shapes/index.lr", "function void f() { }\n"),
            ("shapes/round.lr", "import { f } from «\"./shapes\"»\n"),
            ("use.lr", "import { f } from «\"./shapes\"»\n"),
            ("whole.lr", "import { f } from \"./shapes/index\"\n"),
        ],
        &[
            no_file("./shapes", "shapes/shapes.lr"),
            no_file("./shapes", "shapes.lr"),
        ],
    );
}

/// The nearest file is picked by the one rule of every nearest name, on the name as an import
/// writes it, with no `.lr`: "a one-letter name takes only itself in the other letter case or a
/// longer name, so an unknown `x` never suggests `y`". A `.ts` every binding file has makes none
/// of them nearer either.
#[test]
fn a_one_letter_path_is_offered_a_longer_name_and_no_file_of_another_letter() {
    assert_errors(
        &[
            ("a/use.lr", "import { f } from «\"./b\"»\n"),
            ("a/d.lr", "function void f() { }\n"),
            ("b/use.lr", "import { f } from «\"./b\"»\n"),
            ("b/bb.lr", "function void f() { }\n"),
        ],
        &[no_file("./b", "a/b.lr"), nearest("./b", "b/b.lr", "bb.lr")],
    );
    let bindings = "import { f } from «\"./bindings/b.ts\"»\n";
    let declared = "export function f(): void {}\n";
    assert_errors(
        &[("use.lr", bindings), ("bindings/d.ts", declared)],
        &[no_file("./bindings/b.ts", "bindings/b.ts")],
    );
    assert_errors(
        &[("use.lr", bindings), ("bindings/db.ts", declared)],
        &[nearest("./bindings/b.ts", "bindings/b.ts", "db.ts")],
    );
}

/// Itself in the other letter case isn't a file to offer: it's the one the path means.
#[test]
fn a_one_letter_path_in_the_other_letter_case_names_its_file() {
    assert_errors(
        &[
            (
                "use.lr",
                "import { f } from «\"./b\"»\nfunction void g() { f() }\n",
            ),
            ("B.lr", "function void f() { }\n"),
        ],
        &[error(
            Code::F003,
            "./b names the file B.lr in another letter case",
            "Write \"./B\". laros fix writes it.",
        )
        .rewritten_as("\"./B\"")],
    );
}

/// "At most a third of the written name's length, and never less than 1": two edits are too many
/// for the four letters of `abcd` and few enough for the seven of `sttnigs`, and one is always
/// few enough.
#[test]
fn how_near_a_file_must_be_goes_by_the_name_without_its_ending() {
    let text = "function void f() { }\n";
    assert_errors(
        &[
            (
                "use.lr",
                concat!(
                    "import { f } from «\"./far/abcd\"»\n",
                    "import { f as g } from «\"./near/db\"»\n",
                    "import { f as h } from «\"./near/tdoos\"»\n",
                    "import { f as i } from «\"./near/sttnigs\"»\n",
                    "import { f as j } from «\"~/bindings/tdoos.ts\"»\n",
                ),
            ),
            ("far/axyd.lr", text),
            ("near/dc.lr", text),
            ("near/todos.lr", text),
            ("near/settings.lr", text),
            ("bindings/todos.ts", "export function f(): void {}\n"),
        ],
        &[
            no_file("./far/abcd", "far/abcd.lr"),
            nearest("./near/db", "near/db.lr", "dc.lr"),
            nearest("./near/tdoos", "near/tdoos.lr", "todos.lr"),
            nearest("./near/sttnigs", "near/sttnigs.lr", "settings.lr"),
            nearest("~/bindings/tdoos.ts", "bindings/tdoos.ts", "todos.ts"),
        ],
    );
}

/// "A binding file is the one file imported with its extension, `.ts`", so a `.js` beside the path
/// is none.
#[test]
fn a_binding_files_path_is_offered_no_javascript_file() {
    assert_errors(
        &[
            ("use.lr", "import { f } from «\"./bindings/todos.ts\"»\n"),
            ("bindings/todos.js", "export function f() {}\n"),
        ],
        &[no_file("./bindings/todos.ts", "bindings/todos.ts")],
    );
}

/// A binding file is "an ordinary TypeScript file", so it may export a default, and the name the
/// import gives it is declared like any other.
#[test]
fn a_binding_files_default_export_is_declared_by_the_name_its_import_gives() {
    assert_no_errors(&[
        (
            "db/todos.lr",
            concat!(
                "import pg from \"~/bindings/pg.ts\"\n",
                "function void f() { pg.connect() }\n",
                "function void g() { pg() }\n",
            ),
        ),
        ("bindings/pg.ts", "export default function (): void {}\n"),
    ]);
}

/// An asset is imported with its extension, so that's part of the name compared.
#[test]
fn a_misspelled_asset_is_offered_the_nearest_one() {
    assert_errors(
        &[
            ("use.lr", "import hero from «\"./hreo.png\"»\n"),
            ("hero.png", "png"),
        ],
        &[nearest("./hreo.png", "hreo.png", "hero.png")],
    );
}

/// The file that holds the import isn't one to offer it.
#[test]
fn a_path_near_the_files_own_name_offers_only_another_file() {
    assert_errors(
        &[("index.lr", "import { f } from «\"./indx\"»\n")],
        &[no_file("./indx", "indx.lr")],
    );
    assert_errors(
        &[
            ("index.lr", "import { f } from «\"./todso\"»\n"),
            ("todos.lr", "function void f() { }\n"),
        ],
        &[error(
            Code::F002,
            "./todso names no file: there's no todso.lr",
            "Check the path. The folder holds todos.lr.",
        )],
    );
}

/// What to do instead is one that works: a `db/` file can't mark anything `export`, and its
/// functions are called through `db`.
#[test]
fn a_database_files_own_names_say_how_they_are_reached() {
    let private = |name: &str, fix: &str| {
        error(
            Code::F029,
            &format!("{name} is private to db/todos.lr, so other files can't import it"),
            fix,
        )
    };
    assert_errors(
        &[
            (
                "db/todos.lr",
                concat!(
                    "number conn = 1\n",
                    "@reads\n",
                    "function number all() { return 1 }\n",
                    "record Secret { string id }\n",
                ),
            ),
            (
                "lib/a.server.lr",
                "import { «conn», Secret, «all» } from \"~/db/todos\"\n",
            ),
        ],
        &[
            private(
                "conn",
                "Move it to a file that shares it, or import what the file shares: Secret.",
            ),
            private(
                "all",
                "Call it from server code as db.todos.all, or import what the file shares: Secret.",
            ),
        ],
    );
}

/// TypeScript's `{ type conn }`: the word is one mistake, and the name after it is one the file
/// keeps to itself.
#[test]
fn a_private_name_after_the_word_type_is_still_private() {
    assert_errors(
        &[
            (
                "db/todos.lr",
                "number conn = 1\nrecord Todo { string id }\n",
            ),
            (
                "lib/a.server.lr",
                "import { ««type» conn» } from \"~/db/todos\"\n",
            ),
        ],
        &[
            error(
                Code::F029,
                "conn is private to db/todos.lr, so other files can't import it",
                "Move it to a file that shares it, or import what the file shares: Todo.",
            ),
            error(
                Code::S156,
                "Laros has no `type`",
                "Write the name alone, like { conn }.",
            ),
        ],
    );
}

/// The one-name form takes a package's default export or an asset: a Laros file has neither.
#[test]
fn a_one_name_import_of_a_laros_file_is_an_error_at_the_name() {
    assert_errors(
        &[
            ("lib/b.lr", "record A { string id }\n"),
            (
                "lib/a.lr",
                "import «A» from \"./b\"\nfunction void f(A a) { log.info(a) }\n",
            ),
        ],
        &[error(
            Code::F032,
            "lib/b.lr is a Laros file, which has no default export, so A can't be imported from it",
            "Import its declarations by name: import { … } from \"./b\".",
        )],
    );
}
