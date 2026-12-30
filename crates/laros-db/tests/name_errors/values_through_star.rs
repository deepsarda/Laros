//! What `import * as` reaches of a Laros file: the names the file shares with the importing one,
//! as `lib.name`. Another name is an error at the name, as an import of it by name would be
//! (Language specification → Modules → Imports, rule 7, and What a module shares).

use laros_diagnostics::messages::{F002, F028, F029, F031};

use crate::{Expected, assert_errors, assert_no_errors, error, near_in_file, not_in_file};

/// A server file: a record, an exposed and an exported function, and a private one.
const SERVER: (&str, &str) = (
    "lib/todos.server.lr",
    concat!(
        "record Todo { string id }\n",
        "@public expose function void listTodos() { }\n",
        "export function void countFor() { }\n",
        "function void clean() { }\n",
    ),
);

#[track_caller]
fn assert_errors_of_calls(marked: &str, expected: &[Expected]) {
    let src =
        format!("import * as lib from \"./todos.server\"\nfunction void f() {{\n  {marked}\n}}\n");
    assert_errors(&[SERVER, ("lib/use.server.lr", &src)], expected);
}

#[test]
fn what_a_file_shares_is_reached_through_its_name() {
    assert_no_errors(&[
        SERVER,
        (
            "lib/shapes.lr",
            "number tax = 5\nfunction number area(number r) { return r }\n",
        ),
        (
            "lib/use.server.lr",
            concat!(
                "import * as lib from \"./todos.server\"\n",
                "import * as shapes from \"~/lib/shapes\"\n",
                "function void f() {\n",
                "  lib.listTodos()\n",
                "  lib.countFor()\n",
                "  log.info(shapes.area(shapes.tax))\n",
                "}\n",
            ),
        ),
    ]);
}

#[test]
fn a_name_the_file_doesnt_declare_offers_the_nearest_or_lists_what_it_shares() {
    assert_errors_of_calls(
        "lib.«listTodo»()",
        &[near_in_file("lib/todos.server.lr", "listTodo", "listTodos")],
    );
    assert_errors_of_calls(
        "lib.«somethingElse»()",
        &[not_in_file(
            "lib/todos.server.lr",
            "somethingElse",
            &["Todo", "listTodos", "countFor"],
        )],
    );
}

#[test]
fn a_private_name_is_no_more_reached_through_the_files_name_than_imported() {
    assert_errors_of_calls("lib.«clean»()", &[error(F029::Export { name: "clean" })]);
}

#[test]
fn a_file_that_shares_nothing_says_so() {
    assert_errors(
        &[
            ("lib/empty.lr", ""),
            (
                "lib/use.lr",
                "import * as lib from \"./empty\"\nfunction void f() { lib.«x»() }\n",
            ),
        ],
        &[error(F028::EmptyFile {
            file: "lib/empty.lr",
            name: "x",
        })],
    );
}

/// A page's file shares "nothing to app code", with one exception: "a `.test.lr` file can import
/// a page or a layout, to render it". What the import is for says nothing new, so it's the one error.
#[test]
fn a_page_is_reached_through_its_files_name_from_a_test_file_alone() {
    let page = ("routes/page.lr", "page Home() { <p>x</p> }\n");
    let nothing_there = error(F031 {
        file: "routes/page.lr",
        kind: "page",
    });
    assert_errors(
        &[
            page,
            (
                "lib/use.lr",
                "import * as p from «\"~/routes/page\"»\nfunction void f() { log.info(p.Home) }\n",
            ),
        ],
        &[nothing_there],
    );
    assert_no_errors(&[
        page,
        (
            "routes/page.test.lr",
            "import * as p from \"./page\"\ntest \"x\" { log.info(p.Home) }\n",
        ),
    ]);
}

/// An import that names no file brings no names in, and its one error is at its path.
#[test]
fn nothing_is_looked_up_through_a_file_that_isnt_there() {
    assert_errors(
        &[(
            "lib/use.lr",
            "import * as lib from «\"./nope\"»\nfunction void f(lib.Todo t) { lib.x(lib.y.z) }\n",
        )],
        &[error(F002::Unknown {
            found: "./nope",
            file: "lib/nope.lr",
        })],
    );
}
