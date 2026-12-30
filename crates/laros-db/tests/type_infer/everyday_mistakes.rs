//! Mistakes that look like right code: a lambda with another type for its parameter, `()` behind a field, `is` with
//! a case of another union, and text in quotes for a prop that isn't text.

use laros_diagnostics::Code;
use laros_diagnostics::messages::{T010, T012, T015, T023};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
impl User { function string label() { return self.name } }
union Shape = Circle(number r) | Square(number side)
union Plan = Free | Pro
function List<T> kept<T>(List<T> items, boolean keep(T item)) { return items.filter(keep) }
function number twice(number f(number x)) { return f(f(1)) }
function void show(User user, Shape shape, Plan plan, List<string> names) {
  ",
    after: "\n}\n",
};

fn param(name: &'static str, written: &'static str, given: &'static str) -> Says {
    T010::LambdaParam {
        name,
        written,
        given,
    }
    .into()
}

fn count(found: &'static str, given: &'static str) -> Says {
    T010::LambdaParamCount { found, given }.into()
}

/// Language specification → Expressions → Lambdas, and Types → Using one type where another is expected, rule 5.
#[test]
fn a_lambda_has_the_parameters_that_it_is_called_with() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<number> sizes = names.map((string s) => s.length)",
                &[
                    "names: List<string>",
                    "s: string",
                    "s.length: number",
                    "(string s) => s.length: (string) => number",
                    "names.map((string s) => s.length): List<number>",
                ],
            ),
            // The second one is the item's place in the list, and it can be left out.
            (
                "List<number> places = names.map((string s, number i) => i)",
                &[
                    "names: List<string>",
                    "i: number",
                    "(string s, number i) => i: (string, number) => number",
                    "names.map((string s, number i) => i): List<number>",
                ],
            ),
            (
                "number four = twice((number x) => x + 1)",
                &[
                    "x: number",
                    "1: number",
                    "x + 1: number",
                    "(number x) => x + 1: (number) => number",
                    "twice((number x) => x + 1): number",
                ],
            ),
            (
                "List<string> long = kept(names, (string s) => s.length > 1)",
                &[
                    "names: List<string>",
                    "s: string",
                    "s.length: number",
                    "1: number",
                    "s.length > 1: boolean",
                    "(string s) => s.length > 1: (string) => boolean",
                    "kept(names, (string s) => s.length > 1): List<string>",
                ],
            ),
            // The `0` fits the type that the lambda writes for it.
            (
                "number? last = names.reduce(0, (number? soFar, string s) => s.length)",
                &[
                    "names: List<string>",
                    "0: number",
                    "s: string",
                    "s.length: number",
                    "(number? soFar, string s) => s.length: (number?, string) => number?",
                    "names.reduce(0, (number? soFar, string s) => s.length): number?",
                ],
            ),
        ],
        vec![
            (
                "List<number> sizes = names.map((number «n») => n + 1)",
                vec![param("n", "number", "string")],
            ),
            (
                "List<string> long = names.filter((number «n») => n > 1)",
                vec![param("n", "number", "string")],
            ),
            (
                "names.forEach((User «u») => log.info(\"user\", name: u.name))",
                vec![param("u", "User", "string")],
            ),
            (
                "List<string> long = kept(names, (number «n») => n > 1)",
                vec![param("n", "number", "string")],
            ),
            (
                "number total = names.reduce(0, (string «soFar», string s) => s.length)",
                vec![param("soFar", "string", "number")],
            ),
            (
                "number four = twice((string «x») => 1)",
                vec![param("x", "string", "number")],
            ),
            (
                "number four = twice(«() => 1»)",
                vec![count("no arguments", "1 argument")],
            ),
            (
                "number four = twice(«(number a, number b) => a + b»)",
                vec![count("2 arguments", "1 argument")],
            ),
            (
                "List<number> ones = names.map(«() => 1»)",
                vec![Says::Something(Code::T010)],
            ),
        ],
    );
}

#[test]
fn a_lambda_in_an_attribute_has_the_parameters_that_it_is_called_with() {
    const IN_PEOPLE: Around = Around {
        path: "ui/a.component.lr",
        item: "People",
        before: "\
record User { string name }
component Rows<T>(List<T> items, Markup row(T item)) { <p>Rows</p> }
component People(List<User> users) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        IN_PEOPLE,
        &[(
            "<Rows items=@{users} row=@{(User u) => <b>@{u.name}</b>} />",
            &[
                "users: List<User>",
                "u: User",
                "u.name: string",
                "<b>@{u.name}</b>: Markup",
                "(User u) => <b>@{u.name}</b>: (User) => Markup",
            ],
        )],
        vec![
            (
                "<Rows items=@{users} row=@{(string «s») => <b>@{s}</b>} />",
                vec![param("s", "string", "User")],
            ),
            (
                "<Rows items=@{users} row=@{«() => <b>Hello</b>»} />",
                vec![count("no arguments", "1 argument")],
            ),
        ],
    );
}

#[test]
fn a_field_is_read_without_parentheses() {
    let not_callable = |found| T015::NotCallable { found }.into();
    assert_rows(
        IN_SHOW,
        &[
            (
                "number size = names.length",
                &["names: List<string>", "names.length: number"],
            ),
            (
                "string label = user.label()",
                &["user: User", "user.label(): string"],
            ),
        ],
        vec![
            (
                "number size = «names.length()»",
                vec![not_callable("number")],
            ),
            (
                "number size = «names.length(1)»",
                vec![not_callable("number")],
            ),
            ("string name = «user.name()»", vec![not_callable("string")]),
        ],
    );
}

/// Language specification → Expressions → `is`, rule 1.
#[test]
fn a_test_names_a_case_of_the_union_that_is_tested() {
    let not_member = |target, found| T012::NotMember { target, found }.into();
    assert_rows(
        IN_SHOW,
        &[
            (
                "boolean round = shape is Circle",
                &["shape: Shape", "shape is Circle: boolean"],
            ),
            (
                "boolean free = !(plan is Free)",
                &[
                    "plan: Plan",
                    "plan is Free: boolean",
                    "!(plan is Free): boolean",
                ],
            ),
        ],
        vec![
            // No union has a `Dot`.
            (
                "boolean round = «shape is Dot»",
                vec![not_member("Dot", "Shape")],
            ),
            (
                "if («plan is Team») { log.info(\"team\") }",
                vec![not_member("Team", "Plan")],
            ),
            // Another union has a `Circle`.
            (
                "boolean round = «plan is Circle»",
                vec![not_member("Circle", "Plan")],
            ),
            (
                "boolean isUser = «shape is User»",
                vec![not_member("User", "Shape")],
            ),
        ],
    );
}

const IN_HOME: Around = Around {
    path: "ui/a.component.lr",
    item: "Home",
    before: "\
union Kind = Main | Quiet
component Card(number size = 1, boolean open = false, Kind kind = Main, string name = \"\", string? note = null, Markup title = \"\", Pii<string>? mail = null, Link? to = null, PlainDate? due = null) { <p>@{title}</p> }
component Home() {
  ",
    after: "\n}\n",
};

/// Language specification → Markup → Attributes.
#[test]
fn a_prop_that_is_not_text_takes_no_text_in_quotes() {
    let no_text = |prop, expected| {
        T023::PropIsNoText {
            component: "Card",
            prop,
            expected,
        }
        .into()
    };
    assert_rows(
        IN_HOME,
        &[
            (
                "<Card size=@{3} open kind=@{Quiet} />",
                &["3: number", "Quiet: Kind"],
            ),
            ("<Card open=@{false} />", &["false: boolean"]),
            ("<Card name=\"Asha\" note=\"new\" title=\"Hi\" />", &[]),
            // A string literal is a value of these types where they're expected.
            (
                "<Card mail=\"asha@example.com\" to=\"/about\" due=\"2026-10-03\" />",
                &[],
            ),
        ],
        vec![
            ("<Card «size»=\"big\" />", vec![no_text("size", "number")]),
            ("<Card «size»=\"3\" />", vec![no_text("size", "number")]),
            ("<Card «open»=\"true\" />", vec![no_text("open", "boolean")]),
            ("<Card «kind»=\"Quiet\" />", vec![no_text("kind", "Kind")]),
            // A name alone is `true`.
            (
                "<Card «size» />",
                vec![
                    T010::Mismatch {
                        found: "boolean",
                        expected: "number",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

/// "`U reduce(U start, f)` folds the items; the start is required" (API reference → 1.4 `List<T>`). JavaScript has the
/// function first.
#[test]
fn a_reduce_takes_its_start_in_front_of_the_function() {
    let order = || vec![T015::ReduceOrder {}.into()];
    assert_rows(
        IN_SHOW,
        &[(
            "number all = names.reduce(0, (number sum, string s) => sum + s.length)",
            &[
                "names: List<string>",
                "0: number",
                "sum: number",
                "s: string",
                "s.length: number",
                "sum + s.length: number",
                "(number sum, string s) => sum + s.length: (number, string) => number",
                "names.reduce(0, (number sum, string s) => sum + s.length): number",
            ],
        )],
        vec![
            (
                "number all = names.reduce(«(number sum, string s) => sum + s.length», 0)",
                order(),
            ),
            (
                "string all = names.reduce(«(string soFar, string s) => \"@{soFar}@{s}\"», \"\")",
                order(),
            ),
        ],
    );
}
