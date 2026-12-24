//! "A type of a Laros file is … imported by its own name …, whether it's written as a type or
//! used as a value" (Language specification → Modules → Imports, rule 7), so `lib.Todo` is an
//! error at the dotted name, however it's used, that says what to import.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error};

pub(crate) const LIB: (&str, &str) = (
    "lib/lib.lr",
    concat!(
        "record Todo { string id }\n",
        "record Box<T> { T value }\n",
        "union Shape = Circle(number r) | Dot\n",
        "newtype UserId(string)\n",
        "interface Named { function string name() }\n",
        "function number parse(string x) { return 1 }\n",
    ),
);

fn dotted(name: &str, fix: &str) -> Expected {
    error(
        Code::F049,
        &format!("{name} is a type of your own, which is written without a dot"),
        fix,
    )
}

/// The error at `lib.<name>`, a type of [`LIB`] imported from beside it.
pub(crate) fn lib(name: &str) -> Expected {
    dotted(
        &format!("lib.{name}"),
        &format!("Import it: import {{ {name} }} from \"./lib\"."),
    )
}

/// Asserts that `marked`, below an import of [`LIB`] as `lib`, has the errors `expected`.
#[track_caller]
fn assert_errors_in(marked: &str, expected: &[Expected]) {
    let src = format!("import * as lib from \"./lib\"\n{marked}");
    assert_errors(&[LIB, ("lib/use.lr", &src)], expected);
}

#[test]
fn a_declarations_types_are_each_an_error_at_the_dotted_name() {
    assert_errors_in(
        concat!(
            "record Row {\n",
            "  «lib.Todo» one\n",
            "  List<«lib.Todo»> many\n",
            "  «lib.Box»<«lib.UserId»> box\n",
            "  («lib.Todo») => void changed\n",
            "  «lib.Todo»? maybe\n",
            "}\n",
        ),
        &[
            lib("Todo"),
            lib("Todo"),
            lib("Box"),
            lib("UserId"),
            lib("Todo"),
            lib("Todo"),
        ],
    );
    assert_errors_in(
        "union U = type «lib.Todo» | B(«lib.Todo» t)\nnewtype A(«lib.UserId»)\n",
        &[lib("Todo"), lib("Todo"), lib("UserId")],
    );
    assert_errors_in(
        "impl «lib.Named» for «lib.Todo» { function string name() { return \"\" } }\n",
        &[lib("Named"), lib("Todo")],
    );
}

#[test]
fn a_functions_types_are_each_an_error_at_the_dotted_name() {
    assert_errors_in(
        "function «lib.Todo» f(«lib.Todo» t, void each(«lib.Todo» t)) { return t }\n",
        &[lib("Todo"), lib("Todo"), lib("Todo")],
    );
    assert_errors_in(
        "function string f<T>(T a) where T is «lib.Named» { return \"\" }\n",
        &[lib("Named")],
    );
    assert_errors_in(
        "function number f() requires «lib.Todo» uses «lib.Box» reports «lib.Shape» { return 1 }\n",
        &[lib("Todo"), lib("Box"), lib("Shape")],
    );
    assert_errors_in(
        concat!(
            "function void f(List<number> xs) {\n",
            "  function void inner(«lib.Todo» t) { }\n",
            "  «lib.Todo» first = json.parse<«lib.Todo»>(\"\")\n",
            "  List<string> ids = xs.map((«lib.Todo» t) => t.id)\n",
            "}\n",
        ),
        &[lib("Todo"), lib("Todo"), lib("Todo"), lib("Todo")],
    );
}

#[test]
fn a_type_tested_or_matched_or_built_is_an_error_at_the_dotted_name() {
    assert_errors_in(
        concat!(
            "function boolean f(Row row) { return row is «lib.Shape» }\n",
            "record Row { string id }\n",
        ),
        &[lib("Shape")],
    );
    assert_errors_in(
        concat!(
            "function string f(Any a) {\n",
            "  return match (a) {\n",
            "    «lib.Todo» t => t.id\n",
            "    _ => \"\"\n",
            "  }\n",
            "}\n",
            "union Any = type string | type number\n",
        ),
        &[lib("Todo")],
    );
    assert_errors_in(
        "function void f() { log.info(«lib.Todo» { id: \"a\" }) }\n",
        &[lib("Todo")],
    );
}

/// "Used as a value, as in `lib.UserId("u_1")` or `lib.Shape.Circle(2)`": the type's dotted name
/// alone is the error, not the case after it.
#[test]
fn a_type_used_as_a_value_or_in_a_patterns_path_is_an_error_at_the_dotted_name() {
    assert_errors_in(
        concat!(
            "function void f() {\n",
            "  log.info(«lib.UserId»(\"u_1\"))\n",
            "  log.info(«lib.Shape».Circle(2))\n",
            "  log.info(«lib.Shape».Dot)\n",
            "}\n",
        ),
        &[lib("UserId"), lib("Shape"), lib("Shape")],
    );
    assert_errors_in(
        concat!(
            "import { Shape } from \"./lib\"\n",
            "function number f(Shape s) {\n",
            "  return match (s) {\n",
            "    «lib.Shape».Circle(r) => r\n",
            "    «lib.Shape».Dot => 0\n",
            "  }\n",
            "}\n",
        ),
        // The file imports it by its own name, so that's the one to write.
        &[
            dotted(
                "lib.Shape",
                "Write Shape: the file imports it by that name.",
            ),
            dotted(
                "lib.Shape",
                "Write Shape: the file imports it by that name.",
            ),
        ],
    );
}

/// A record with no fields is written by its name alone, a newtype may stand for the function that
/// builds it, and an arm may try two cases.
#[test]
fn a_type_named_alone_or_in_either_pattern_of_an_arm_is_an_error_at_the_dotted_name() {
    let own = dotted("lib.Shape", "Write S: the file imports it by that name.");
    assert_errors(
        &[
            LIB,
            ("lib/none.lr", "record Guest { }\n"),
            (
                "lib/use.lr",
                concat!(
                    "import * as lib from \"./lib\"\n",
                    "import * as none from \"./none\"\n",
                    "import { Shape as S } from \"./lib\"\n",
                    "function void f(List<string> ids) {\n",
                    "  log.info(«none.Guest», ids.map(«lib.UserId»))\n",
                    "}\n",
                    "function number g(S s) {\n",
                    "  match (s) {\n",
                    "    «lib.Shape».Circle(r) | «lib.Shape».Square(r) => { return r }\n",
                    "    lib.«Shap».Dot => { return 1 }\n",
                    "    _ => { return 0 }\n",
                    "  }\n",
                    "}\n",
                ),
            ),
        ],
        &[
            dotted("none.Guest", "Import it: import { Guest } from \"./none\"."),
            lib("UserId"),
            own.clone(),
            own,
            error(
                Code::F044,
                "lib/lib.lr declares no Shap",
                "Did you mean Shape?",
            ),
        ],
    );
}

/// A component refers to a store "by its type name", and a type of your own has no dot.
#[test]
fn a_store_read_through_its_files_name_is_an_error_at_the_dotted_name() {
    let cart = || {
        dotted(
            "cart.Cart",
            "Import it: import { Cart } from \"./cart.store\".",
        )
    };
    assert_errors(
        &[
            (
                "lib/cart.store.lr",
                concat!(
                    "store Cart {\n",
                    "  mut number n = 0\n",
                    "  function void add() { n = n + 1 }\n",
                    "}\n",
                ),
            ),
            (
                "lib/a.component.lr",
                concat!(
                    "import * as cart from \"./cart.store\"\n",
                    "component A() uses «cart.Cart» {\n",
                    "  <button on:click=@{() => «cart.Cart».add()}>@{«cart.Cart».n}</button>\n",
                    "}\n",
                ),
            ),
        ],
        &[cart(), cart(), cart()],
    );
}

#[test]
fn a_component_a_page_and_a_store_write_no_dotted_type_either() {
    let viewer = |name: &str, path: &str| {
        dotted(
            &format!("lib.{name}"),
            &format!("Import it: import {{ {name} }} from \"{path}\"."),
        )
    };
    assert_errors(
        &[
            LIB,
            (
                "lib/a.component.lr",
                "import * as lib from \"./lib\"\ncomponent A(«lib.Todo» t) { <p>@{t.id}</p> }\n",
            ),
            (
                "lib/s.store.lr",
                concat!(
                    "import * as lib from \"./lib\"\n",
                    "store S { mut List<«lib.Todo»> all = [] }\n",
                ),
            ),
            (
                "routes/page.lr",
                concat!(
                    "import * as lib from \"~/lib/lib\"\n",
                    "page Home() requires «lib.Todo» { <p>a</p> }\n",
                ),
            ),
        ],
        &[
            viewer("Todo", "./lib"),
            viewer("Todo", "./lib"),
            viewer("Todo", "~/lib/lib"),
        ],
    );
}

/// The import to write brings the name into the file, so it can't be one the file has.
#[test]
fn the_fix_is_a_name_the_file_can_use() {
    assert_errors_in(
        "record Todo { string id }\nfunction void f(«lib.Todo» t) { }\n",
        &[dotted(
            "lib.Todo",
            "Import it under another name: import { Todo as … } from \"./lib\".",
        )],
    );
    assert_errors_in(
        "import { Todo as Mine } from \"~/lib/lib\"\nfunction void f(«lib.Todo» t) { }\n",
        &[dotted(
            "lib.Todo",
            "Write Mine: the file imports it by that name.",
        )],
    );
    assert_errors_in(
        "newtype UserId(string)\nfunction void f() { log.info(«lib.UserId»(\"1\")) }\n",
        &[dotted(
            "lib.UserId",
            "Import it under another name: import { UserId as … } from \"./lib\".",
        )],
    );
}

/// A name the file doesn't declare, or keeps to itself, is that error instead, at the name.
#[test]
fn a_dotted_type_the_file_doesnt_share_is_the_names_error() {
    let server = (
        "lib/data.server.lr",
        "record Shown { string id }\nfunction number secret() { return 1 }\n",
    );
    assert_errors(
        &[
            server,
            (
                "lib/use.server.lr",
                concat!(
                    "import * as data from \"./data.server\"\n",
                    "function void f(data.«Nope» a, data.«Show» b, «data.Shown» c, data.«secret» d) { }\n",
                ),
            ),
        ],
        &[
            error(
                Code::F044,
                "lib/data.server.lr declares no Nope",
                "It shares Shown.",
            ),
            error(
                Code::F044,
                "lib/data.server.lr declares no Show",
                "Did you mean Shown?",
            ),
            dotted(
                "data.Shown",
                "Import it: import { Shown } from \"./data.server\".",
            ),
            error(
                Code::F029,
                "secret is private to lib/data.server.lr, so other files can't import it",
                "Mark it export to share it with other server files, or import what the file \
                 shares: Shown.",
            ),
        ],
    );
}

/// "A type inside a package's namespace is written with its dots", and so are a binding file's
/// and `dom`'s; a Laros file's functions are reached through its name too.
#[test]
fn a_packages_type_and_doms_and_a_files_function_keep_their_dots() {
    assert_no_errors(&[
        LIB,
        ("bindings/own.ts", "export class Thing {}\n"),
        (
            "lib/use.lr",
            concat!(
                "import * as lib from \"./lib\"\n",
                "import * as own from \"~/bindings/own.ts\"\n",
                "import Stripe from \"stripe\"\n",
                "import * as d3 from \"d3\"\n",
                "function void f(Stripe.Checkout.Session a, d3.Scale b, dom.HTMLElement c, own.Thing d) {\n",
                "  log.info(lib.parse(\"1\"))\n",
                "}\n",
            ),
        ),
    ]);
}
