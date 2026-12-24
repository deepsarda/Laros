//! A capitalized name found nowhere waits for type checking only where a union's case can stand:
//! "Never before a `.`, nor as the tag of a `@reads` or a `@writes`, nor where an assignment or a
//! `mock` names what it changes: no case can stand there, so an unknown name is an error at once"
//! (Compiler → 10. The front end → Name resolution, the row `CaseWaiting`).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown};

const PATH: &str = "lib/a.lr";

/// A union and a record, and below them a function with `statement` in it.
fn in_a_function(statement: &str) -> String {
    format!(
        "union Shape = Circle(number r) | Square\nrecord Viewer {{ string userId }}\n\
         function void go(number n) {{\n  {statement}\n}}\n"
    )
}

/// "The name before the dot is a union" (Language specification → Expressions → Type names as
/// values), or a type with a member, or the one provided value: never a case.
#[test]
fn an_unknown_capitalized_name_before_a_dot_is_an_error_at_once() {
    let shpe = || unknown("Shpe", Some("Shape"));
    let viewr = || unknown("Viewr", Some("Viewer"));
    for (statement, expected) in [
        ("log.info(«Shpe».Circle(2))", vec![shpe()]),
        ("log.info(«Shpe».Square)", vec![shpe()]),
        ("log.info(«Viewr».userId)", vec![viewr()]),
        ("log.info(«Viewr»?.userId)", vec![viewr()]),
        ("log.info(«Viewr».userId.length)", vec![viewr()]),
        ("«Viewr».save()", vec![viewr()]),
        ("log.info(\"a ${«Viewr».userId}\")", vec![viewr()]),
        ("Shape s = «Shpe».Circle(n)", vec![shpe()]),
        ("if («Viewr».userId == \"a\") { return }", vec![viewr()]),
        (
            "log.info([1].map((number x) => «Viewr».userId))",
            vec![viewr()],
        ),
        (
            "log.info(«Shpe».Square, «Viewr».userId)",
            vec![shpe(), viewr()],
        ),
        // Nothing the program declares is one mistake away.
        ("log.info(«Anything».x)", vec![unknown("Anything", None)]),
    ] {
        println!("{statement}");
        assert_errors(&[(PATH, &in_a_function(statement))], &expected);
    }
}

/// A case has no items, and neither has a type. So a value is offered for the name, and no type is.
#[test]
fn an_unknown_capitalized_name_before_an_index_is_an_error_at_once() {
    for (used, near) in [
        ("«Viewr»[0]", None),
        ("«Viewr»[0].userId", None),
        ("«Viewr»[\"a\"]", None),
        ("«Circl»[0]", None),
        ("«Viewrs»[0].userId", Some("viewers")),
        ("[1].map((number x) => «Viewrs»[x])", Some("viewers")),
    ] {
        println!("{used}");
        let name = used.split(['«', '»']).nth(1).expect("the name");
        let file = in_a_function(&format!("List<Viewer> viewers = []\n  log.info({used})"));
        assert_errors(&[(PATH, &file)], &[unknown(name, near)]);
    }
    let right = "List<Viewer> viewers = []\n  log.info(viewers[0].userId, Circle[0])";
    assert_errors(&[(PATH, &in_a_function(right))], &[]);
}

#[test]
fn an_unknown_capitalized_name_before_a_dot_in_markup_is_an_error_at_once() {
    assert_errors(
        &[
            (
                "lib/theme.store.lr",
                "store Theme { mut string mode = \"a\" }\n",
            ),
            (
                "lib/a.component.lr",
                concat!(
                    "import { Theme } from \"./theme.store\"\n",
                    "component A() uses Theme {\n",
                    "  <p title=@{«Them».mode}>@{«Them».mode} @{Theme.mode}</p>\n",
                    "}\n",
                ),
            ),
        ],
        &[
            unknown("Them", Some("Theme")),
            unknown("Them", Some("Theme")),
        ],
    );
}

/// The nearest name is of any kind that can stand before a dot: a type parameter, a file brought in
/// whole, and what the standard library declares.
#[test]
fn the_name_offered_for_it_is_one_that_can_stand_before_a_dot() {
    for (file, expected) in [
        (
            "function string f<Key>(Key a) { return «Kye».parse(\"x\") }\n",
            unknown("Kye", Some("Key")),
        ),
        (
            "function void f() { «Log».info(\"a\") }\n",
            unknown("Log", Some("log")),
        ),
        (
            "function void f() { log.info(«Plaindate».parse(\"2026-01-02\")) }\n",
            unknown("Plaindate", Some("PlainDate")),
        ),
    ] {
        println!("{file}");
        assert_errors(&[(PATH, file)], &[expected]);
    }
    assert_errors(
        &[
            ("lib/b.lr", "export function void shared() { }\n"),
            (
                PATH,
                "import * as s from \"./b\"\nfunction void f() { «S».shared() }\n",
            ),
        ],
        &[unknown("S", Some("s"))],
    );
}

/// Only a `tag` can stand there. What's between its parentheses is code like any other.
#[test]
fn an_unknown_tag_of_reads_or_writes_is_an_error_at_once() {
    let head = concat!(
        "newtype UserId(string)\n",
        "union Scope = Mine | Team(string id)\n",
        "tag Todos(UserId owner)\n",
        "tag Catalog\n",
        "tag Shared(Scope scope)\n",
    );
    let todoss = || unknown("Todoss", Some("Todos"));
    for (attribute, expected) in [
        ("@reads(«Todoss»(owner: owner))", vec![todoss()]),
        (
            "@reads(«Todoss»(owner: owner), «Catalogs», Catalog)",
            vec![todoss(), unknown("Catalogs", Some("Catalog"))],
        ),
        ("@writes(«Todoss»(owner: owner))", vec![todoss()]),
        ("@writes(«Nothing»)", vec![unknown("Nothing", None)]),
        ("@reads(Todos(owner: owner), Catalog)", vec![]),
        ("@reads(Shared(scope: Mine))", vec![]),
        ("@reads(Shared(scope: Team(\"a\")))", vec![]),
        (
            "@reads(Shared(scope: «Scpe».Mine))",
            vec![unknown("Scpe", Some("Scope"))],
        ),
    ] {
        println!("{attribute}");
        let file = format!("{head}{attribute}\nfunction number all(UserId owner) {{ return 1 }}\n");
        assert_errors(&[("db/todos.lr", &file)], &expected);
    }
}

#[test]
fn an_unknown_capitalized_name_that_an_assignment_changes_is_an_error_at_once() {
    let total = || unknown("Total", Some("total"));
    for (statement, expected) in [
        ("«Total» = 1", total()),
        ("«Total» += 1", total()),
        ("«Total».x = 1", total()),
        ("«Total»[0] = 1", total()),
        ("«Lines»[0] = 1", unknown("Lines", None)),
    ] {
        println!("{statement}");
        let file = format!(
            "component A() {{\n  mut number total = 0\n  \
             <button on:click=@{{() => {{ {statement} }}}}>@{{total}}</button>\n}}\n"
        );
        assert_errors(&[("lib/a.component.lr", &file)], &[expected]);
    }
}

/// The error is at the whole `mock`.
#[test]
fn an_unknown_capitalized_name_that_a_mock_replaces_is_an_error_at_once() {
    for (statement, expected) in [
        (
            "«mock ListTodos => 1»",
            unknown("ListTodos", Some("listTodos")),
        ),
        ("«mock Db.todos.all => 1»", unknown("Db", Some("db"))),
        ("«mock Missing => 1»", unknown("Missing", None)),
    ] {
        println!("{statement}");
        assert_errors(
            &[
                (
                    "lib/s.server.lr",
                    "expose function number listTodos() { return 1 }\n",
                ),
                (
                    "db/todos.lr",
                    "@reads\nfunction number all() { return 1 }\n",
                ),
                (
                    "lib/a.test.lr",
                    &format!(
                        "import {{ listTodos }} from \"./s.server\"\n\
                         test \"a\" {{\n  {statement}\n  mock listTodos => 2\n}}\n"
                    ),
                ),
            ],
            &[expected],
        );
    }
}

/// A string's tag is a function (Language specification → Lexical structure → Tagged strings).
#[test]
fn an_unknown_capitalized_name_that_tags_a_string_is_an_error_at_once() {
    for statement in [
        "log.info(«Sql»\"a\")",
        "log.info(«Sql»\"a ${n}\")",
        "log.info(«Sql»\"\"\"\n    a\n    \"\"\")",
    ] {
        println!("{statement}");
        assert_errors(
            &[(PATH, &in_a_function(statement))],
            &[unknown("Sql", None)],
        );
    }
}

/// A setup statement starts with a package's name (Language specification → Declarations → The
/// order of parts), whatever is behind it. What stands between its parentheses may be a case.
#[test]
fn an_unknown_capitalized_name_that_starts_a_setup_statement_is_an_error_at_once() {
    let chrt = || unknown("Chrt", Some("Chart"));
    for (statement, expected) in [
        ("«Chrt».register(1)", vec![chrt()]),
        ("«Chrt»(1)", vec![chrt()]),
        ("«Chrt».x = 1", vec![chrt()]),
        ("«Chrt»[0] = 1", vec![chrt()]),
        ("Chart.register(«Chrt».bars)", vec![chrt()]),
        ("Chart.register(Bars, Lines(1))", vec![]),
    ] {
        println!("{statement}");
        let file = format!(
            "import {{ Chart }} from \"chart.js\"\n{statement}\ncomponent A() {{ <p>a</p> }}\n"
        );
        assert_errors(&[("lib/a.component.lr", &file)], &expected);
    }
}

/// "Before reporting it, the resolver tries the table of JavaScript names Laros replaces"
/// (Compiler → 10. The front end → Name resolution → Scopes inside a body, rule 4). A case of the
/// file's own with such a name doesn't stand before a `.`.
#[test]
fn a_javascript_name_before_a_dot_keeps_its_own_advice_beside_a_case_of_that_name() {
    let replaced = |name: &str, instead: &str| -> Expected {
        error(
            Code::F008,
            &format!("Laros has no `{name}`"),
            &format!("Use {instead}."),
        )
    };
    let file = concat!(
        "union Token = Number(number n) | Date | End\n",
        "function void f() { log.info(Number(1), Date, «Date».now(), «React.useState»(1)) }\n",
    );
    assert_errors(
        &[(PATH, file)],
        &[
            replaced("Date", "`time.now()`"),
            replaced(
                "useState",
                "`mut number count = 0` for a value that changes",
            ),
        ],
    );
}

/// "Only a case of a union the file declares or imports still waits there, like `Circle.r`: the
/// name is declared, so type checking says that it needs its union's name."
#[test]
fn a_case_of_a_union_in_reach_waits_for_its_type_where_none_can_stand() {
    let uses = "log.info(Circle.r, Square.r, Circle(1).r)";
    assert_errors(&[(PATH, &in_a_function(uses))], &[]);
    assert_errors(
        &[
            (
                "lib/b.lr",
                "export union Shape = Circle(number r) | Square\n",
            ),
            (
                PATH,
                &format!("import {{ Shape }} from \"./b\"\nfunction void f() {{ {uses} }}\n"),
            ),
        ],
        &[],
    );
    // What an assignment changes, too, even a case with a name of JavaScript's.
    for statement in ["Circle = 1", "Circle.r = 1", "Date = 1"] {
        println!("{statement}");
        let file = format!(
            "union Shape = Circle(number r) | Date\nfunction void f() {{\n  {statement}\n}}\n"
        );
        assert_errors(&[(PATH, &file)], &[]);
    }
    // The same names, with no union that has them.
    assert_errors(
        &[(
            PATH,
            "function void f() { log.info(«Circle».r, «Square».r, Circle(1).r) }\n",
        )],
        &[unknown("Circle", None), unknown("Square", None)],
    );
}

/// Where a case can stand, the expected type decides later whether there is one.
#[test]
fn an_unknown_capitalized_name_where_a_case_can_stand_waits_for_its_type() {
    for statement in [
        "log.info(Circl(1))",
        "log.info(Squar)",
        "log.info([Pending], Set(Pending))",
        "log.info(n is Sq)",
        "log.info(n == Pending)",
        "Shape s = Circl(n)",
        "log.info(match (n) { Sq => 1; Circl(r) => r; _ => 0 })",
        "log.info(Pending, «Pendng».x)",
    ] {
        println!("{statement}");
        let expected = if statement.contains('«') {
            vec![unknown("Pendng", None)]
        } else {
            vec![]
        };
        assert_errors(&[(PATH, &in_a_function(statement))], &expected);
    }
}

/// "While a declaration the name could mean has lost its own name to an error … an unknown name in
/// its scope gets no error of its own" (rule 4 of Scopes inside a body), before a `.` too.
#[test]
fn an_unknown_capitalized_name_beside_a_declaration_that_lost_its_name_adds_no_error() {
    let no_name = |found: &str| {
        error(
            Code::S020,
            &format!("expected a name, found `{found}`"),
            "Add a name here.",
        )
    };
    assert_errors(
        &[(
            PATH,
            "record «{» string id }\nfunction void f() { log.info(Anything.x) }\n",
        )],
        &[no_name("{")],
    );
    assert_errors(
        &[(
            "db/todos.lr",
            "tag «(»string owner)\n@reads(Todos(owner: \"a\"))\nfunction number all() { return 1 }\n",
        )],
        &[no_name("(")],
    );
}

/// Each of these names is declared, or its declaration has an error that says why it isn't.
#[test]
fn a_capitalized_name_that_an_import_or_a_declaration_brings_in_is_no_error_before_a_dot() {
    let nope = error(
        Code::F002,
        "./nope names no file: there's no lib/nope.lr",
        "Check the path.",
    );
    assert_errors(
        &[
            ("bindings/x.ts", "export type Row = { a: string }\n"),
            (
                PATH,
                concat!(
                    "import { Stripe } from \"stripe\"\n",
                    "import { Missing } from «\"./nope\"»\n",
                    "import * as all from \"pack\"\n",
                    "import { Row } from \"~/bindings/x.ts\"\n",
                    "union Shape = Circle(number r) | Square\n",
                    "function void f() {\n",
                    "  log.info(Stripe.go(), Missing.go(), all.Thing.go(), Row.go(), Shape.Circle(1))\n",
                    "}\n",
                    "function string g<T>(T a) { return T.parse(\"x\") }\n",
                ),
            ),
        ],
        &[nope],
    );
}
