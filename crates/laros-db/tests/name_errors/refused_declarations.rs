//! A declaration written as in another language, `enum Color { Red }`, is refused by one error at
//! its first word. "The name in such a declaration counts as declared, so its uses add no errors"
//! (Language specification → Declarations → The order of parts). A name close to it is still
//! reported, and its scope is the one the declaration would have.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F028, F034, F044, S118, S156, S157, S159},
};

use crate::{Expected, assert_errors, assert_undeclared, error, unknown};

/// The one error of a declaration that starts with `word`, with what to write for it.
fn has_no(word: &str, write: impl Into<Arg>) -> Expected {
    error(S156 { word, fix: write })
}

/// `F034`, for a type declared nowhere, with the nearest name offered for it.
fn no_type_near(name: &str, near: &str) -> Expected {
    error(F034::Near { name, near })
}

/// So each name that the tests here use is known by its refused declaration alone.
#[test]
fn a_name_that_no_declaration_gives_is_reported() {
    assert_undeclared(&[(
        "components/a.component.lr",
        concat!(
            "record Row { «Color» color; List<«User»> users }\n",
            "function void f(«Email» q, «Cart» r, «Point» s, «Shape» t) {\n",
            "  log.info(«limit», «size»(), «loadRows»(), «title»(), «total»(), «isOpen»(), «close»)\n",
            "  log.info(«inner»(2), «a», «x», «c», «d», «m», «y», «o», «p», «g»(), «h»(), «i»())\n",
            "}\n",
        ),
    )]);
}

#[test]
fn a_use_of_a_refused_declarations_name_has_no_error() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "«type» User = { name: string }\n",
                "«type» Email = string\n",
                "«type» Shape = Circle | Square\n",
                "«enum» Color { Red, Green }\n",
                "«class» Cart { }\n",
                "«struct» Point { x: number }\n",
                "«let» limit = 3\n",
                "«fn» size() { }\n",
                "record Row { Color color; List<User> users }\n",
                "function User? f(Email email, Color c, Cart cart, Point p, Shape s) {\n",
                "  log.info(\"@{limit} @{size()}\")\n",
                "  return null\n",
                "}\n",
            ),
        )],
        &[
            has_no(
                "type",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::ARecord), Arg::from("record User { … }")]),
            ),
            has_no(
                "type",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::ANewtype),
                    Arg::from("newtype Email(string)"),
                ]),
            ),
            has_no(
                "type",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AUnion),
                    Arg::from("union Shape = Circle | Square"),
                ]),
            ),
            has_no(
                "enum",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AUnion),
                    Arg::from("union Color = Red | Green"),
                ]),
            ),
            has_no(
                "class",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::ARecord),
                    Arg::from(
                        "record Cart { … } for its data, and impl Cart { … } for its methods",
                    ),
                ]),
            ),
            has_no(
                "struct",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::ARecord),
                    Arg::from(
                        "record Point { … } for its data, and impl Point { … } for its methods",
                    ),
                ]),
            ),
            has_no(
                "let",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::AType), Arg::from("number limit = 3")]),
            ),
            has_no(
                "fn",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void size() { … }"),
                ]),
            ),
        ],
    );
}

#[test]
fn a_misspelled_use_of_a_refused_declarations_name_is_reported() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "«enum» Color { Red, Green }\n",
                "«fn» loadRows() { }\n",
                "function void f(Color a, «Colr» b) { loadRows(); «loadRow»() }\n",
            ),
        )],
        &[
            has_no(
                "enum",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AUnion),
                    Arg::from("union Color = Red | Green"),
                ]),
            ),
            has_no(
                "fn",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void loadRows() { … }"),
                ]),
            ),
            no_type_near("Colr", "Color"),
            unknown("loadRow", Some("loadRows")),
        ],
    );
}

#[test]
fn importing_a_refused_declarations_name_has_no_error() {
    assert_errors(
        &[
            (
                "lib/a.lr",
                concat!(
                    "import { Color, loadRows } from \"./b\"\n",
                    "function void f(Color c) { loadRows() }\n",
                ),
            ),
            (
                "lib/b.lr",
                concat!(
                    "export «enum» Color { Red, Green }\n",
                    "export «fn» loadRows() { }\n",
                ),
            ),
        ],
        &[
            has_no(
                "enum",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AUnion),
                    Arg::from("union Color = Red | Green"),
                ]),
            ),
            has_no(
                "fn",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void loadRows() { … }"),
                ]),
            ),
        ],
    );
}

/// "A name declared in a block is visible from its declaration to the end of the block"
/// (Declarations → Scope).
#[test]
fn a_refused_declaration_in_a_body_is_declared_in_that_body_alone() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "function void f() {\n",
                "  «fn» loadRows() { }\n",
                "  «const» limit = 3\n",
                "  loadRows()\n",
                "  log.info(limit)\n",
                "}\n",
                "function void g() { «loadRows»() }\n",
            ),
        )],
        &[
            has_no(
                "fn",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void loadRows() { … }"),
                ]),
            ),
            has_no(
                "const",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::AType), Arg::from("number limit = 3")]),
            ),
            unknown("loadRows", None),
        ],
    );
}

/// Its uppercase name is a second mistake (Lexical structure → Names, rule 5), and a declared name
/// all the same. The line shows the error of the `const`, whose advice writes the name right already. Such
/// a name is reported only before a `.`: anywhere else it may be a case.
#[test]
fn a_use_of_a_refused_constant_with_an_uppercase_name_has_no_error() {
    let uses = "function string f() { return «MAX_SIZE».toString() }\n";
    assert_undeclared(&[("lib/a.lr", uses)]);
    let uses = uses.replace(['«', '»'], "");
    assert_errors(
        &[("lib/a.lr", &format!("«const» MAX_SIZE = 3\n{uses}"))],
        &[has_no(
            "const",
            NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("number maxSize = 3")]),
        )],
    );
}

#[test]
fn a_misspelled_import_or_member_beside_a_refused_declaration_is_reported() {
    let b = (
        "lib/b.lr",
        concat!(
            "export «enum» Color { Red }\n",
            "export «fn» make() { }\n",
            "function number size() { return 1 }\n",
        ),
    );
    let refused = [
        has_no(
            "enum",
            NoteId::WriteOneLike.with([Arg::from(NoteId::AUnion), Arg::from("union Color = Red")]),
        ),
        has_no(
            "fn",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::AFunction),
                Arg::from("function void make() { … }"),
            ]),
        ),
    ];
    let [color, make] = refused.clone();
    assert_errors(
        &[
            b,
            (
                "lib/a.lr",
                concat!(
                    "import { «Colr», Color, make, «sizes» } from \"./b\"\n",
                    "function void f(Color a, Colr b) { make(); sizes() }\n",
                ),
            ),
        ],
        &[
            color,
            make,
            error(F028::OtherNames {
                name: "Colr",
                file: "lib/b.lr",
                names: NoteId::BareNames.with(["size"]),
            }),
            error(F028::Near {
                name: "sizes",
                file: "lib/b.lr",
                names: NoteId::BareNames.with(["size"]),
                near: "size",
            }),
        ],
    );
    let [color, make] = refused;
    assert_errors(
        &[
            b,
            (
                "lib/a.lr",
                concat!(
                    "import * as b from \"./b\"\n",
                    "function void f(b.Color a) { b.make(); b.size(); b.«mak»() }\n",
                ),
            ),
        ],
        &[
            color,
            make,
            error(F044::OtherNames {
                file: "lib/b.lr",
                name: "mak",
                names: NoteId::BareNames.with(["size"]),
            }),
        ],
    );
}

#[test]
fn a_function_refused_in_a_database_file_is_still_one_of_its_functions() {
    assert_errors(
        &[
            (
                "db/todos.lr",
                "export «fn» list() { }\nfunction number all() { return 1 }\n",
            ),
            (
                "lib/a.server.lr",
                "function void f() { db.todos.list(); db.todos.all(); db.todos.«lists»() }\n",
            ),
        ],
        &[
            has_no(
                "fn",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void list() { … }"),
                ]),
            ),
            error(F044::OnlyFunction {
                file: "db/todos.lr",
                name: "lists",
                only: NoteId::BareNames.with(["all"]),
            }),
        ],
    );
}

/// In JavaScript `{ b: x }` declares `x`, and `b` is only where its value comes from.
#[test]
fn a_destructuring_declares_each_of_its_parts_and_not_what_they_are_read_from() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "«const» { a, b: x } = pair()\n",
                "«let» [c, d] = pair()\n",
                "function string pair() { return \"\" }\n",
                "function void f() {\n",
                "  log.info(a); log.info(x); log.info(c); log.info(d); log.info(«b»)\n",
                "}\n",
                "function void g() {\n",
                "  «const» { m, n: y } = pair()\n",
                "  «const» [o, p] = pair()\n",
                "  log.info(m); log.info(y); log.info(o); log.info(p); log.info(«n»)\n",
                "}\n",
                "function void h() { log.info(«m») }\n",
            ),
        )],
        &[
            error(S156 {
                word: "const",
                fix: NoteId::NameTheRecordFirst,
            }),
            error(S156 {
                word: "let",
                fix: NoteId::NameTheListFirst,
            }),
            unknown("b", Some("db")),
            error(S156 {
                word: "const",
                fix: NoteId::NameTheRecordFirst,
            }),
            error(S156 {
                word: "const",
                fix: NoteId::NameTheListFirst,
            }),
            unknown("n", None),
            unknown("m", None),
        ],
    );
}

#[test]
fn a_type_declared_in_a_body_is_declared_in_that_body_alone() {
    let refused = |word: &str| error(S157 { word });
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "function void f() {\n",
                "  «record» Row { string a }\n",
                "  «union» Shape = Circle | Square\n",
                "  Row r = Row { a: \"b\" }\n",
                "  Shape s = Circle\n",
                "}\n",
                "function void g(«Row» r) { }\n",
            ),
        )],
        &[refused("record"), refused("union"), crate::no_type("Row")],
    );
}

/// A store's body refuses the same declarations with an error of its own, and their names count
/// as declared there too.
#[test]
fn a_type_declared_in_a_store_is_declared_in_that_store_alone() {
    let refused = |written: &str| {
        error(S118 {
            found: written,
            fix: NoteId::MoveOutOfTheStore,
        })
    };
    assert_errors(
        &[(
            "lib/a.store.lr",
            concat!(
                "store Saved {\n",
                "  «record Row { string a }»\n",
                "  «union Shape = Circle | Square»\n",
                "  mut List<Row> rows = []\n",
                "  function Shape shape(Row r) { Shape s = Circle; return s }\n",
                "}\n",
                "function void g(«Row» r) { }\n",
            ),
        )],
        &[
            refused("record Row { string a }"),
            refused("union Shape = Circle | Square"),
            crate::no_type("Row"),
        ],
    );
}

/// A function written without its word, or with the word misspelled, is refused all the same, and
/// its name counts as declared: a function of a body, a store and a file.
#[test]
fn a_function_without_its_word_still_declares_its_name() {
    let no_function = |written: &str, function: &str| {
        has_no(
            written,
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::AFunction),
                Arg::from(format!("function {function} {{ … }}")),
            ]),
        )
    };
    let misspelled = |word: &str| {
        error(S159 {
            word,
            fix: NoteId::DidYouMeanTheKeyword.with(["function"]),
        })
    };
    assert_errors(
        &[(
            "components/c.test.lr",
            concat!(
                "«number size»(string s) { return 1 }\n",
                "«funtion» string title() { return \"a\" }\n",
                "store S {\n",
                "  «number total»() { return 1 }\n",
                "  function number twice() { return total() * 2 }\n",
                "}\n",
                "component C() {\n",
                "  «boolean isOpen»() { return true }\n",
                "  «fucntion» void close() { }\n",
                "  <button on:click=@{close}>@{size(\"a\")} @{title()} @{isOpen()}</button>\n",
                "}\n",
                "function void f() {\n",
                "  «number inner»(number a) { return 1 }\n",
                "  log.info(\"@{inner(2)} @{«totl»()}\")\n",
                "}\n",
            ),
        )],
        &[
            no_function("number size(…)", "number size(string s)"),
            misspelled("funtion"),
            no_function("number total(…)", "number total()"),
            no_function("boolean isOpen(…)", "boolean isOpen()"),
            misspelled("fucntion"),
            no_function("number inner(…)", "number inner(number a)"),
            unknown("totl", None),
        ],
    );
}

/// The name of a function under an `import` or an `expose` that a body refuses counts as declared too.
/// An `async` on a line of its own is a name like any other.
#[test]
fn a_function_without_its_word_below_a_refused_word_declares_its_name() {
    let not_in_a_body = |word: &str| error(S157 { word });
    let no_function = |name: &str| {
        has_no(
            &format!("void {name}(…)"),
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::AFunction),
                Arg::from(format!("function void {name}() {{ … }}")),
            ]),
        )
    };
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "function void f(List<number> let, number a) {\n",
                "  «import»\n",
                "  «void g»() {}\n",
                "  expose\n",
                "  «void h»() {}\n",
                "  «async»\n",
                "  «void i»() {}\n",
                "  g()\n",
                "  h()\n",
                "  i()\n",
                "  «expose»\n",
                "  let [a]\n",
                "}\n",
            ),
        )],
        &[
            not_in_a_body("import"),
            no_function("g"),
            no_function("h"),
            unknown("async", None),
            no_function("i"),
            not_in_a_body("expose"),
        ],
    );
}

/// A cookie is declared at a file's top level alone (Declarations → Other declarations), and an
/// `impl` or a store that holds one refuses it with one error. Its name counts as declared there,
/// and nowhere else.
#[test]
fn a_cookie_declared_in_an_impl_or_a_store_is_declared_there_alone() {
    assert_errors(
        &[(
            "lib/a.server.lr",
            concat!(
                "record R { string s }\n",
                "impl R {\n",
                "  «cookie» List<string> seen\n",
                "  function void f() { log.info(\"@{seen.value}\") }\n",
                "}\n",
                "function void g() { log.info(\"@{«seen»}\") }\n",
            ),
        )],
        &[
            crate::expected_found(Arg::from(NoteId::AFunction), "cookie"),
            unknown("seen", None),
        ],
    );
    assert_errors(
        &[(
            "lib/b.store.lr",
            concat!(
                "store S {\n",
                "  «cookie List<string> seen»\n",
                "  function void f() { log.info(\"@{seen.value}\") }\n",
                "}\n",
                "function void g() { log.info(\"@{«seen»}\") }\n",
            ),
        )],
        &[
            error(S118 {
                found: "cookie List<string> seen",
                fix: NoteId::MoveOutOfTheStore,
            }),
            unknown("seen", None),
        ],
    );
}
