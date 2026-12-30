//! Names and options in a call: the same for a function of the file, one inside a function and one inside a
//! component (Language specification → Expressions → Calls). A function that's only a value has no names.

use laros_diagnostics::Code;
use laros_diagnostics::messages::T015;

use crate::programs::{
    Around, Says, assert_no_row_is_wrong, assert_rows, does_not_fit, wrong_rows,
};

/// The three places that a function can be declared in, each with the expressions of `greet` and `same` where
/// those belong to the declaration that the rows are in.
fn places() -> [(Around, &'static [&'static str]); 3] {
    const INSIDE: &[&str] = &[
        "\"Hi\": string",
        "greeting: string",
        "name: string",
        "\"@{greeting}, @{name}!\": string",
        "1: number",
        "value: T",
    ];
    // A constant can't read a prop, so the values are constants too.
    const IN_THE_COMPONENT: &[&str] = &[
        "3: number",
        "[]: List<string>",
        "\"Hi\": string",
        "greeting: string",
        "name: string",
        "\"@{greeting}, @{name}!\": string",
        "1: number",
        "value: T",
    ];
    [
        (
            Around {
                path: "lib/a.lr",
                item: "show",
                before: "\
function string both(string say(string a, string b)) { return say(\"a\", \"b\") }
function string greet(string name, string greeting = \"Hi\") { return \"@{greeting}, @{name}!\" }
function T same<T>(T value, number times = 1) { return value }
function void show(number count, List<string> names) {
  ",
                after: "\n}\n",
            },
            &[],
        ),
        (
            Around {
                path: "lib/a.lr",
                item: "show",
                before: "\
function string both(string say(string a, string b)) { return say(\"a\", \"b\") }
function void show(number count, List<string> names) {
  function string greet(string name, string greeting = \"Hi\") { return \"@{greeting}, @{name}!\" }
  function T same<T>(T value, number times = 1) { return value }
  ",
                after: "\n}\n",
            },
            INSIDE,
        ),
        (
            Around {
                path: "ui/a.component.lr",
                item: "Card",
                before: "\
function string both(string say(string a, string b)) { return say(\"a\", \"b\") }
component Card() {
  number count = 3
  List<string> names = []
  function string greet(string name, string greeting = \"Hi\") { return \"@{greeting}, @{name}!\" }
  function T same<T>(T value, number times = 1) { return value }
  ",
                after: "\n  <p>Card</p>\n}\n",
            },
            IN_THE_COMPONENT,
        ),
    ]
}

/// Says where the function of each wrong row was declared.
fn in_its_place(around: Around, wrong: Vec<String>) -> impl Iterator<Item = String> {
    wrong
        .into_iter()
        .map(move |row| format!("in `{}`, behind\n{}{row}", around.item, around.before))
}

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn missing(callee: &'static str, name: &'static str) -> Says {
    T015::MissingArg { callee, name }.into()
}

fn unknown(callee: &'static str, name: &'static str, left: &'static str) -> Says {
    T015::UnknownArgName { callee, name, left }.into()
}

fn by_position(callee: &'static str, name: &'static str) -> Says {
    T015::OptionByPosition { name, callee }.into()
}

fn twice(callee: &'static str, name: &'static str) -> Says {
    T015::GivenTwice { name, callee }.into()
}

#[test]
fn a_function_takes_its_parameters_in_order_or_by_name_and_its_options_by_name() {
    let rows: &[(&str, &[&str])] = &[
        (
            "string said = greet(\"Asha\")",
            &["\"Asha\": string", "greet(\"Asha\"): string"],
        ),
        (
            "string said = greet(\"Asha\", greeting: \"Welcome\")",
            &[
                "\"Asha\": string",
                "\"Welcome\": string",
                "greet(\"Asha\", greeting: \"Welcome\"): string",
            ],
        ),
        (
            "string said = greet(name: \"Asha\")",
            &["\"Asha\": string", "greet(name: \"Asha\"): string"],
        ),
        (
            "string said = greet(greeting: \"Welcome\", name: \"Asha\")",
            &[
                "\"Welcome\": string",
                "\"Asha\": string",
                "greet(greeting: \"Welcome\", name: \"Asha\"): string",
            ],
        ),
        (
            "number other = same(count)",
            &["count: number", "same(count): number"],
        ),
        (
            "number other = same(count, times: 2)",
            &[
                "count: number",
                "2: number",
                "same(count, times: 2): number",
            ],
        ),
        // As a value, `greet` is without its option.
        (
            "List<string> all = names.map(greet)",
            &[
                "names: List<string>",
                "greet: (string) => string",
                "names.map(greet): List<string>",
            ],
        ),
        (
            "List<string> all = names.map((string n) => greet(n, greeting: \"Hello\"))",
            &[
                "names: List<string>",
                "n: string",
                "\"Hello\": string",
                "greet(n, greeting: \"Hello\"): string",
                "(string n) => greet(n, greeting: \"Hello\"): (string) => string",
                "names.map((string n) => greet(n, greeting: \"Hello\")): List<string>",
            ],
        ),
    ];
    let mut wrong = Vec::new();
    for (around, of_the_functions) in places() {
        let rows: Vec<(&str, Vec<&str>)> = rows
            .iter()
            .map(|(row, types)| (*row, [of_the_functions, types].concat()))
            .collect();
        let rows: Vec<(&str, &[&str])> = rows
            .iter()
            .map(|(row, types)| (*row, types.as_slice()))
            .collect();
        wrong.extend(in_its_place(around, wrong_rows(around, &rows, vec![])));
    }
    assert_no_row_is_wrong(3 * rows.len(), &wrong);
}

#[test]
fn a_call_that_does_not_fit_the_parameters_has_one_error() {
    let rows = || {
        vec![
            ("string said = «greet()»", vec![missing("greet", "name")]),
            (
                "string said = «greet(greeting: \"Welcome\")»",
                vec![missing("greet", "name")],
            ),
            (
                "string said = greet(\"Asha\", «\"Welcome\"»)",
                vec![by_position("greet", "greeting")],
            ),
            (
                "string said = greet(\"Asha\", «loud»: true)",
                vec![unknown("greet", "loud", "`greeting:`")],
            ),
            (
                "string said = greet(\"Asha\", name: «\"Ravi\"»)",
                vec![twice("greet", "name")],
            ),
            (
                "string said = greet(\"Asha\", greeting: \"Hello\", greeting: «\"Welcome\"»)",
                vec![twice("greet", "greeting")],
            ),
            (
                "string said = greet(«3»)",
                vec![mismatch("number", "string")],
            ),
            (
                "string said = greet(\"Asha\", greeting: «3»)",
                vec![mismatch("number", "string")],
            ),
            (
                "string said = «greet(\"Asha\", \"Welcome\", \"!\")»",
                vec![
                    T015::WrongArgCount {
                        callee: "greet",
                        expected: "2 arguments",
                        found: 3,
                    }
                    .into(),
                ],
            ),
            (
                "number other = same(count, «2»)",
                vec![by_position("same", "times")],
            ),
            (
                "number other = «same(\"a\")»",
                vec![mismatch("string", "number")],
            ),
            (
                "string said = both(«greet»)",
                vec![mismatch("(string) => string", "(string, string) => string")],
            ),
        ]
    };
    let mut wrong = Vec::new();
    for (around, _) in places() {
        wrong.extend(in_its_place(around, wrong_rows(around, &[], rows())));
    }
    assert_no_row_is_wrong(3 * rows().len(), &wrong);
}

/// "Positional arguments come first, in the order declared. Named arguments follow." Which parameter one behind them is
/// for, nobody can say, so nothing is said about a parameter that's missing or given twice.
#[test]
fn an_argument_without_a_name_behind_one_with_a_name_is_the_one_error_of_its_call() {
    const IN_SHOW: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
union Choice = One(string id, string name) | Two
record Box { number size }
impl Box { function number grown(number by, number times) { return (self.size + by) * times } }
function string greet(string name, string greeting = \"Hi\") { return \"@{greeting}, @{name}!\" }
function number area(number width, number height) { return width * height }
function number volume(number width, number height, number depth) { return width * height * depth }
function void show(Box box, number count) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "number a = area(2, height: 3)",
                &["2: number", "3: number", "area(2, height: 3): number"],
            ),
            (
                "Choice a = One(\"a\", name: \"b\")",
                &[
                    "\"a\": string",
                    "\"b\": string",
                    "One(\"a\", name: \"b\"): Choice",
                ],
            ),
            (
                "number a = box.grown(2, times: 3)",
                &[
                    "box: Box",
                    "2: number",
                    "3: number",
                    "box.grown(2, times: 3): number",
                ],
            ),
        ],
        [
            "string a = greet(greeting: \"Hello\", «\"Asha\"»)",
            // `width` isn't given twice, and `height` isn't missing.
            "number a = area(width: 2, «3»)",
            "number a = area(height: 2, «3»)",
            "Choice a = One(id: \"a\", «\"b\"»)",
            "number a = box.grown(times: 2, «3»)",
            "number a = math.clamp(min: 0, max: 10, «count»)",
            // Two of them are one mistake.
            "number a = volume(depth: 1, «2», 3)",
        ]
        .map(|row| (row, vec![T015::PositionalBehindNamed {}.into()]))
        .into(),
    );
}

/// `.with(…)` copies a record with some fields changed. Any of them can be left out, so each is written with its name.
#[test]
fn with_takes_each_field_of_a_record_as_an_option() {
    const IN_RENAME: Around = Around {
        path: "lib/a.lr",
        item: "rename",
        before: "\
record User { string name; number age }
function User rename(User user, string name) {
  return ",
        after: "\n}\n",
    };
    assert_rows(
        IN_RENAME,
        &[
            (
                "user.with(name: \"Asha\", age: 3)",
                &[
                    "user: User",
                    "\"Asha\": string",
                    "3: number",
                    "user.with(name: \"Asha\", age: 3): User",
                ],
            ),
            (
                "user.with(name: name)",
                &["user: User", "name: string", "user.with(name: name): User"],
            ),
            ("user.with()", &["user: User", "user.with(): User"]),
        ],
        vec![
            ("user.with(«\"Asha\"»)", vec![by_position("with", "name")]),
            (
                "user.with(name: \"Asha\", name: «\"Bo\"»)",
                vec![twice("with", "name")],
            ),
            (
                "user.with(«nam»: \"Asha\")",
                vec![
                    T015::NearField {
                        record: "User",
                        field: "nam",
                        near: "name",
                    }
                    .into(),
                ],
            ),
            ("user.with(name: «5»)", vec![mismatch("number", "string")]),
        ],
    );
}

/// The names in `number f(number x)` only tell a reader what `f` gets (Types → Function types, rules 1 and 5).
#[test]
fn a_function_in_a_parameter_or_a_field_is_called_by_position() {
    const IN_APPLY: Around = Around {
        path: "lib/a.lr",
        item: "apply",
        before: "\
record Form { string name; () => void onSave; (number) => boolean fits }
function number apply(number f(number x), number n, Form form) {
  ",
        after: "\n}\n",
    };
    let count = |found: u32| {
        T015::WrongArgCount {
            callee: "f",
            expected: "1 argument",
            found,
        }
        .into()
    };
    assert_rows(
        IN_APPLY,
        &[
            ("return f(n)", &["n: number", "f(n): number"]),
            // A field can hold a function, and its call is worth what that gives back.
            (
                "form.onSave()\n  return n",
                &["form: Form", "form.onSave(): void", "n: number"],
            ),
            (
                "return if (form.fits(n)) n else 0",
                &[
                    "form: Form",
                    "n: number",
                    "form.fits(n): boolean",
                    "n: number",
                    "0: number",
                    "if (form.fits(n)) n else 0: number",
                ],
            ),
        ],
        vec![
            (
                "return f(«x»: n)",
                vec![
                    T015::NothingByName {
                        callee: "f",
                        name: "x",
                    }
                    .into(),
                ],
            ),
            ("return «f()»", vec![count(0)]),
            ("return «f(n, n)»", vec![count(2)]),
            ("return f(«\"a\"»)", vec![mismatch("string", "number")]),
            (
                "return if (form.fits(«form.name»)) n else 0",
                vec![mismatch("string", "number")],
            ),
            (
                "return if («form.fits()») n else 0",
                vec![
                    T015::WrongArgCount {
                        callee: "fits",
                        expected: "1 argument",
                        found: 0,
                    }
                    .into(),
                ],
            ),
        ],
    );
}

/// `Size`'s own `scaled` says `times`, with a default. The interface says `by`, without one.
#[test]
fn a_method_goes_by_the_impl_on_its_type_and_by_the_interface_on_a_type_parameter() {
    const IN_GROW: Around = Around {
        path: "lib/a.lr",
        item: "grow",
        before: "\
record Size { number width }
interface Scaled { function Self scaled(number by) }
impl Scaled for Size { function Size scaled(number times = 2) { return Size { width: self.width * times } } }
function void grow<T>(Size size, T any) where T is Scaled {
  ",
        after: "\n}\n",
    };
    assert_rows(
        IN_GROW,
        &[
            (
                "Size big = size.scaled()",
                &["size: Size", "size.scaled(): Size"],
            ),
            (
                "Size big = size.scaled(times: 3)",
                &["size: Size", "3: number", "size.scaled(times: 3): Size"],
            ),
            (
                "T big = any.scaled(3)",
                &["any: T", "3: number", "any.scaled(3): T"],
            ),
            (
                "T big = any.scaled(by: 3)",
                &["any: T", "3: number", "any.scaled(by: 3): T"],
            ),
        ],
        vec![
            (
                "Size big = size.scaled(«3»)",
                vec![by_position("scaled", "times")],
            ),
            (
                "Size big = size.scaled(«by»: 3)",
                vec![unknown("scaled", "by", "`times:`")],
            ),
            (
                "Size big = size.scaled(times: 3, times: «4»)",
                vec![twice("scaled", "times")],
            ),
            ("T big = «any.scaled()»", vec![missing("scaled", "by")]),
            (
                "T big = any.scaled(«times»: 3)",
                // Whether `by` is missing too is the same mistake, so only the code and the place count.
                vec![Says::Something(Code::T015)],
            ),
        ],
    );
}
