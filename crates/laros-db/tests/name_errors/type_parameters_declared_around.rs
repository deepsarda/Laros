//! "A parameter, **a type parameter**, a local, a loop variable or a name bound by a pattern
//! can't take a name that's declared around it, all the way out to the file's top-level names
//! and imports" (Language specification → Declarations → Scope, rule 3). What the standard
//! library names isn't declared in the file, and two scopes side by side can use one name.

use laros_diagnostics::{Arg, NoteId, messages::F005};

use crate::{assert_errors, assert_no_errors, error};

/// One error, at the second `T`: its uses mean one of the two, and either is a type.
#[test]
fn a_nested_functions_type_parameter_cant_be_one_of_a_function_around_it() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "function T outer<T>(T x) {\n",
                "  function T inner<«T»>(T y) { T z = y; return z }\n",
                "  return inner(x)\n",
                "}\n",
                "function void a<T, U>(T x) {\n",
                "  function void b<V, «U»>(V y, U z) {\n",
                "    function void c<W, «T», «V»>(W w, T t, V v) { List<T> l = [t] }\n",
                "  }\n",
                "}\n",
            ),
        )],
        &[
            error(F005 {
                name: "T",
                first: NoteId::TypeParameterOf.with(["outer"]),
            }),
            error(F005 {
                name: "U",
                first: NoteId::TypeParameterOf.with(["a"]),
            }),
            error(F005 {
                name: "T",
                first: NoteId::TypeParameterOf.with(["a"]),
            }),
            error(F005 {
                name: "V",
                first: NoteId::TypeParameterOf.with(["b"]),
            }),
        ],
    );
    assert_errors(
        &[(
            "ui/list.component.lr",
            concat!(
                "component Rows<T>(List<T> rows) {\n",
                "  function T first<«T»>(List<T> of, T other) { return of[0] ?? other }\n",
                "  <p>a</p>\n",
                "}\n",
            ),
        )],
        &[error(F005 {
            name: "T",
            first: NoteId::TypeParameterOf.with(["Rows"]),
        })],
    );
}

#[test]
fn a_type_parameter_cant_be_a_type_of_its_file() {
    for (declaration, what) in [
        ("record Todo { string a }", Arg::from(NoteId::ARecord)),
        ("union Todo = A | B", Arg::from(NoteId::AUnion)),
        ("newtype Todo(string)", Arg::from(NoteId::ANewtype)),
        (
            "interface Todo { function string a() }",
            Arg::from(NoteId::AnInterface),
        ),
        (
            "component Todo() { <p>a</p> }",
            Arg::from(NoteId::AComponent),
        ),
    ] {
        println!("{declaration}");
        let first = |line: u32| {
            error(F005 {
                name: "Todo",
                first: NoteId::DeclaredAt
                    .with([what.clone(), Arg::from(format!("ui/a.component.lr:{line}"))]),
            })
        };
        let generic = concat!(
            "function Todo first<«Todo»>(List<Todo> xs, Todo other) { return xs[0] ?? other }\n",
            "record Page<«Todo»> { List<Todo> items }\n",
            "union Either<«Todo», B> = Left(Todo it) | Right(B it)\n",
            "component Row<«Todo»>(Todo it) { <p>a</p> }\n",
            "function void f() { function void g<«Todo»>(Todo x) { } }\n",
        );
        // The names of a file are in scope all through it, above the declaration too.
        assert_errors(
            &[("ui/a.component.lr", &format!("{declaration}\n{generic}"))],
            &[first(1), first(1), first(1), first(1), first(1)],
        );
        assert_errors(
            &[("ui/a.component.lr", &format!("{generic}{declaration}\n"))],
            &[first(6), first(6), first(6), first(6), first(6)],
        );
    }
}

/// A declaration's own name is one of the file's.
#[test]
fn a_type_parameter_cant_be_the_name_of_its_own_declaration() {
    assert_errors(
        &[(
            "lib/a.lr",
            "record Box<«Box»> { string a }\nunion Tree<«Tree»> = Leaf | Node(Tree left)\n",
        )],
        &[
            error(F005 {
                name: "Box",
                first: NoteId::DeclaredAt
                    .with([Arg::from(NoteId::ARecord), Arg::from("lib/a.lr:1")]),
            }),
            error(F005 {
                name: "Tree",
                first: NoteId::DeclaredAt
                    .with([Arg::from(NoteId::AUnion), Arg::from("lib/a.lr:2")]),
            }),
        ],
    );
}

#[test]
fn a_type_parameter_cant_be_an_imported_name() {
    assert_errors(
        &[
            ("lib/b.lr", "record Todo { string a }\n"),
            (
                "lib/a.lr",
                concat!(
                    "import { Todo as Task } from \"./b\"\n",
                    "import { Chart } from \"chart.js\"\n",
                    "function Task first<«Task»>(List<Task> xs, Task other) { return xs[0] ?? other }\n",
                    "record Page<«Chart»> { Chart chart }\n",
                    "function void f<Todo>(Todo x) { }\n",
                ),
            ),
        ],
        &[
            error(F005 {
                name: "Task",
                first: NoteId::ImportedFrom.with(["./b", "lib/a.lr:1"]),
            }),
            error(F005 {
                name: "Chart",
                first: NoteId::ImportedFrom.with(["chart.js", "lib/a.lr:2"]),
            }),
        ],
    );
}

/// The functions an `impl` holds are inside the file too, and side by side with each other.
#[test]
fn a_methods_type_parameter_cant_be_a_type_of_its_file() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "record Page { string id }\n",
                "impl Page {\n",
                "  function Page with<«Page»>(Page other) { return other }\n",
                "  function T same<T>(T other) { return other }\n",
                "  function T also<T>(T other) { return other }\n",
                "}\n",
            ),
        )],
        &[error(F005 {
            name: "Page",
            first: NoteId::DeclaredAt.with([Arg::from(NoteId::ARecord), Arg::from("lib/a.lr:1")]),
        })],
    );
}

/// "The standard library's names can be reused", a type's and a module's alike.
#[test]
fn a_type_parameter_can_be_a_name_of_the_standard_library() {
    assert_no_errors(&[(
        "lib/a.lr",
        concat!(
            "function Set first<Set>(List<Set> xs, Set other) { return xs[0] ?? other }\n",
            "record Page<Link, Query> { Link next; Query query }\n",
            "function void f() { function Money g<Money>(Money m) { return m } }\n",
        ),
    )]);
}

/// "Two scopes side by side can use the same name."
#[test]
fn two_declarations_side_by_side_can_have_the_same_type_parameter() {
    assert_no_errors(&[(
        "lib/a.lr",
        concat!(
            "function T a<T>(T x) { return x }\n",
            "function T b<T>(T x) { return x }\n",
            "record Page<T> { List<T> items }\n",
            "union Either<T, U> = Left(T it) | Right(U it)\n",
            "function void f() {\n",
            "  function T c<T>(T x) { return x }\n",
            "  function T d<T>(T x) { return x }\n",
            "}\n",
        ),
    )]);
}
