//! An import whose path or name can't be found (Language specification → Modules → Imports, rule
//! 2 and Where a file is found, and What a module shares). A path is "never empty", and names one
//! file: a folder is none.

use laros_diagnostics::{
    messages::{F002, F003, F029, S020},
    words::Place,
};

use crate::{Expected, assert_errors, assert_no_errors, error, of_word};

fn no_file(path: &str, file: &str) -> Expected {
    error(F002::Unknown { found: path, file })
}

/// `F002`, where `near` is the path of the nearest file of the folder.
fn nearest(path: &str, near: &str) -> Expected {
    error(F002::Near { found: path, near }).rewritten_to_do(&format!("\"{near}\""))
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
            error(S020::Path {}),
            error(S020::Path {}),
            error(S020::Path {}),
            error(S020::Path {}),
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
        &[no_file("./b", "a/b.lr"), nearest("./b", "./bb")],
    );
    let bindings = "import { f } from «\"./bindings/b.ts\"»\n";
    let declared = "export function f(): void {}\n";
    assert_errors(
        &[("use.lr", bindings), ("bindings/d.ts", declared)],
        &[no_file("./bindings/b.ts", "bindings/b.ts")],
    );
    assert_errors(
        &[("use.lr", bindings), ("bindings/db.ts", declared)],
        &[nearest("./bindings/b.ts", "./bindings/db.ts")],
    );
}

/// `.component`, `.store` and `.server` say what kind of file it is, and are no letters of its name. A file of
/// the same name and another kind is the one that's meant. Otherwise only one of the same kind is offered, and
/// only when its name is near.
#[test]
fn a_file_of_another_kind_is_offered_for_its_name_and_never_for_its_ending() {
    const CARD: (&str, &str) = ("ui/card.component.lr", "component Card() { <p>x</p> }\n");
    const ITEM: (&str, &str) = ("ui/item.component.lr", "component Item() { <p>x</p> }\n");
    const TODOS: (&str, &str) = (
        "lib/todos.server.lr",
        "export function number f() { return 1 }\n",
    );
    const MONEY: (&str, &str) = ("lib/money.lr", "function number f() { return 1 }\n");
    const CART: (&str, &str) = ("ui/cart.store.lr", "store Cart { }\n");
    for (path, beside, expected) in [
        (
            "./menu.component",
            [CARD, ITEM],
            no_file("./menu.component", "ui/menu.component.lr"),
        ),
        (
            "./card",
            [CARD, ITEM],
            nearest("./card", "./card.component"),
        ),
        (
            "./card.store",
            [CARD, ITEM],
            nearest("./card.store", "./card.component"),
        ),
        (
            "./crad.component",
            [CARD, ITEM],
            nearest("./crad.component", "./card.component"),
        ),
        (
            "./car.store",
            [CARD, CART],
            nearest("./car.store", "./cart.store"),
        ),
        (
            "../lib/users.server",
            [CARD, TODOS],
            no_file("../lib/users.server", "lib/users.server.lr"),
        ),
        (
            "../lib/todos",
            [CARD, TODOS],
            nearest("../lib/todos", "../lib/todos.server"),
        ),
        (
            "../lib/money.server",
            [CARD, MONEY],
            nearest("../lib/money.server", "../lib/money"),
        ),
    ] {
        println!("{path}");
        let import = format!("import {{ f }} from «\"{path}\"»\n");
        let [first, second] = beside;
        assert_errors(&[("ui/use.lr", &import), first, second], &[expected]);
    }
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
        &[error(F003::Path { right: "./B" }).rewritten_as("\"./B\"")],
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
            nearest("./near/db", "./near/dc"),
            nearest("./near/tdoos", "./near/todos"),
            nearest("./near/sttnigs", "./near/settings"),
            nearest("~/bindings/tdoos.ts", "~/bindings/todos.ts"),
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
                "@writes()\nfunction void f() { pg.connect() }\n",
                "@writes()\nfunction void g() { pg() }\n",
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
        &[nearest("./hreo.png", "./hero.png")],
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
        &[nearest("./todso", "./todos")],
    );
}

/// What to do instead is one that works: a `db/` file can't mark anything `export`, and its
/// functions are called through `db`.
#[test]
fn a_database_files_own_names_say_how_they_are_reached() {
    assert_errors(
        &[
            (
                "db/todos.lr",
                concat!(
                    "number conn = 1\n",
                    "@reads()\n",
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
            error(F029::ValueOfTheDatabase { name: "conn" }),
            error(F029::Database {
                name: "all",
                right: "db.todos.all",
            }),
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
            error(F029::ValueOfTheDatabase { name: "conn" }),
            of_word("type", Place::Import).rewritten_with(" ", ""),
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
        &[of_word("import X from", Place::Import)],
    );
}
