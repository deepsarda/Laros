//! "A type's name from another language gets Laros's own name for it, since importing it would
//! never help", so `int` is `number`, `str` is `string` and `Array<T>` is `List<T>`. "A type of
//! yours with such a name is found first, as ever" (Language specification → Declarations →
//! Scope). The error is the one for an unknown type.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, no_type};

/// `F034` for the type `name`, found nowhere, for which Laros writes `laros`.
fn write_instead(name: &str, laros: &str) -> Expected {
    error(
        Code::F034,
        &format!("no type named {name} is declared or imported"),
        &format!("Write `{laros}`."),
    )
}

/// Another language's name for a type, and Laros's.
const NAMES: [(&str, &str); 8] = [
    ("int", "number"),
    ("float", "number"),
    ("Number", "number"),
    ("bool", "boolean"),
    ("Boolean", "boolean"),
    ("String", "string"),
    ("str", "string"),
    ("char", "string"),
];

/// Asserts that `marked`, with `name` in place of each `T`, has an error at each mark alone.
#[track_caller]
fn assert_named(path: &str, marked: &str, name: &str, expected: &Expected) {
    let marks = marked.matches('«').count();
    let source = marked.replace("«T»", &format!("«{name}»"));
    println!("{source}");
    assert_errors(&[(path, &source)], &vec![expected.clone(); marks]);
}

#[test]
fn another_languages_type_gets_laross_own_name_wherever_a_type_is_written() {
    for (name, laros) in NAMES {
        let expected = write_instead(name, laros);
        for (path, marked) in [
            // A parameter, a return type, a type argument and a function type's parts.
            ("lib/a.lr", "function void f(«T» a) { }\n"),
            ("lib/a.lr", "function «T» f() { return f() }\n"),
            (
                "lib/a.lr",
                "function void f(List<«T»> a, Map<«T», «T»?> b) { }\n",
            ),
            ("lib/a.lr", "function void f(((«T») => «T») a) { }\n"),
            // A field, a union's case and member, and a newtype.
            ("lib/a.lr", "record R { «T» a; List<«T»> b }\n"),
            ("lib/a.lr", "union U = A(«T» n) | type «T»\n"),
            ("lib/a.lr", "newtype Id(«T»)\n"),
            // An interface's signature, and an `impl`'s function.
            ("lib/a.lr", "interface I { function «T» h(«T» a) }\n"),
            (
                "lib/a.lr",
                "record R { string s }\nimpl R { function «T» h(«T» a) { return a } }\n",
            ),
            // What a loop goes over, and a nested function.
            (
                "lib/a.lr",
                "function void f(List<R> l) { for («T» e of l) { } }\nrecord R { string s }\n",
            ),
            (
                "lib/a.lr",
                "function void f() { function «T» g(«T» a) { return a } }\n",
            ),
            // A prop, and the environment's variables.
            (
                "components/c.component.lr",
                "component C(«T» a) { <p>a</p> }\n",
            ),
            (
                "laros.config.lr",
                "config { env { «T» A = 1; public «T» B } }\n",
            ),
        ] {
            assert_named(path, marked, name, &expected);
        }
    }
}

/// A declaration starts with its type, so a lowercase word there is the parser's own error, and
/// says the same.
#[test]
fn a_declarations_own_type_gets_laross_name_for_it() {
    for (name, laros) in NAMES {
        let is_capitalized = name.starts_with(|c: char| c.is_ascii_uppercase());
        for (before, after, declared) in [
            ("", " limit = 5\n", "limit"),
            ("function void f() { ", " a = 1 }\n", "a"),
            ("function void f() { mut ", " a = 1 }\n", "a"),
        ] {
            let mut_word = if before.ends_with("mut ") { "mut " } else { "" };
            let expected = if is_capitalized {
                write_instead(name, laros)
            } else {
                error(
                    Code::S150,
                    &format!("`{name}` isn't a type, and a declaration starts with its type"),
                    &format!("Write it like `{mut_word}{laros} {declared}`."),
                )
            };
            assert_named("lib/a.lr", &format!("{before}«T»{after}"), name, &expected);
        }
    }
}

/// `List<` at a statement's start opens type arguments (Markup → Where a tag can
/// start, rule 2), and with a name and a `=` after its `>` the line is plainly a declaration.
#[test]
fn a_type_argument_of_a_local_gets_laross_name_for_it() {
    for (name, laros) in NAMES {
        let expected = write_instead(name, laros);
        for marked in [
            "function void f() { List<«T»> a = [] }\n",
            "function void f() { mut Map<string, «T»> a = {} }\n",
            "List<«T»> all = []\n",
        ] {
            assert_named("lib/a.lr", marked, name, &expected);
        }
    }
}

#[test]
fn a_lambdas_parameter_gets_laross_name_for_its_type() {
    for (name, laros) in NAMES {
        let expected = write_instead(name, laros);
        for marked in [
            "function void f(List<string> l) { l.map((«T» a) => 1) }\n",
            "function void f(List<string> l) { l.map((List<«T»> a) => 1) }\n",
            "function void f(List<string> l) { l.map((string s, «T» a) => { f(l) }) }\n",
        ] {
            assert_named("lib/a.lr", marked, name, &expected);
        }
    }
}

/// "Any lowercase name directly followed by a name" inside the parentheses reads as a type and the
/// parameter it types, whether or not another language has it.
#[test]
fn a_lambdas_parameter_of_an_unknown_lowercase_type_is_one_unknown_type() {
    for marked in [
        "function void f(List<string> l) { l.map((«foo» a) => 1) }\n",
        "function void f(List<string> l) { l.map((string s, «foo» a) => a) }\n",
        "function void f(List<string> l) { l.map((List<«foo»> a) => { f(l) }) }\n",
    ] {
        assert_errors(&[("lib/a.lr", marked)], &[no_type("foo")]);
    }
}

/// A call's type arguments are types too.
#[test]
fn a_calls_type_argument_gets_laross_name_for_it() {
    for (name, laros) in NAMES {
        let expected = write_instead(name, laros);
        for marked in [
            "function void f(string s) { log.info(json.parse<«T»>(s)) }\n",
            "function void f(string s) { log.info(json.parse<List<«T»>>(s)) }\n",
        ] {
            assert_named("lib/a.lr", marked, name, &expected);
        }
    }
    assert_errors(
        &[(
            "lib/a.lr",
            "function void f(string s) { log.info(json.parse<«Array<int>»>(s)) }\n",
        )],
        &[write_instead("Array", "List<number>")],
    );
}

/// `<` and `>` around values are two comparisons, though the text between them could be types.
#[test]
fn two_comparisons_in_a_calls_arguments_are_no_type_arguments() {
    assert_no_errors(&[(
        "lib/a.lr",
        concat!(
            "function void g(boolean a, boolean b) { }\n",
            "function void f(number x, number y) { g(x < y, y > (x)) }\n",
        ),
    )]);
}

/// After `is` a name may be a case, which starts with a capital letter, of a union this file never
/// names, as in `p.why is Offline`. So a capitalized one waits for the type of the value.
#[test]
fn a_lowercase_type_after_is_gets_laross_name_for_it() {
    for (name, laros) in NAMES {
        if name.starts_with(|c: char| c.is_ascii_uppercase()) {
            let source = format!("function boolean f(string s) {{ return s is {name} }}\n");
            assert_no_errors(&[("lib/a.lr", &source)]);
        } else {
            assert_named(
                "lib/a.lr",
                "function boolean f(string s) { return s is «T» }\n",
                name,
                &write_instead(name, laros),
            );
        }
    }
}

/// The error is at the whole type, whose fix is the whole type too, so a name it mends inside has
/// no error of its own.
#[test]
fn an_array_is_a_list_of_what_it_holds() {
    for (written, laros) in [
        ("Array<string>", "List<string>"),
        ("Array<int>", "List<number>"),
        ("Array<Boolean>", "List<boolean>"),
        ("Array<Array<int>>", "List<List<number>>"),
        ("Array<Array<int>?>", "List<List<number>?>"),
        ("Array<((int) => bool)?>", "List<((number) => boolean)?>"),
        (
            "Array<(int, str) => Array<bool>>",
            "List<(number, string) => List<boolean>>",
        ),
        ("Array<Map<String, R>>", "List<Map<string, R>>"),
    ] {
        for source in [
            format!("function void f(«{written}» a) {{ }}\nrecord R {{ string s }}\n"),
            format!("record R {{ «{written}» a }}\n"),
        ] {
            println!("{source}");
            assert_errors(&[("lib/a.lr", &source)], &[write_instead("Array", laros)]);
        }
    }
    // Inside a type of Laros's own, the array alone is the mistake.
    assert_errors(
        &[(
            "lib/a.lr",
            "record R { Map<string, «Array<int>»>? a; «int» b }\n",
        )],
        &[
            write_instead("Array", "List<number>"),
            write_instead("int", "number"),
        ],
    );
}

#[test]
fn a_mistake_in_an_array_that_its_fix_leaves_is_an_error_too() {
    assert_errors(
        &[("lib/a.lr", "function void f(«Array<«Ordr»>» a) { }\n")],
        &[write_instead("Array", "List<Ordr>"), no_type("Ordr")],
    );
    assert_errors(
        &[(
            "lib/a.lr",
            "function void f(«Array<«Promise<int>»>» a) { }\n",
        )],
        &[write_instead("Array", "List<Promise<number>>"), promise()],
    );
}

fn promise() -> Expected {
    error(
        Code::F008,
        "Laros has no `Promise`",
        "Use line order in server code, browser functions and worker functions, and an `Async` in components.",
    )
}

#[test]
fn a_type_of_any_value_has_no_name_in_laros() {
    for name in ["any", "unknown", "object"] {
        let expected = error(
            Code::F034,
            &format!("no type named {name} is declared or imported"),
            "Laros has no type for any value, so write the type it holds.",
        );
        for marked in [
            "function void f(«T» a, List<«T»> b) { }\n",
            "function «T» f() { return f() }\n",
            "record R { «T» a }\n",
        ] {
            assert_named("lib/a.lr", marked, name, &expected);
        }
    }
}

#[test]
fn a_type_of_yours_with_such_a_name_is_found_first() {
    for name in ["Number", "Boolean", "String"] {
        let list = format!("List<{name}>");
        // Declared, imported, and a type parameter.
        assert_errors(
            &[(
                "lib/a.lr",
                &format!(
                    "record {name} {{ string s }}\nfunction {name} f({name} a, «Array<{name}>» b) {{ return a }}\n"
                ),
            )],
            &[write_instead("Array", &list)],
        );
        assert_errors(
            &[
                (
                    "lib/b.lr",
                    &format!("export record {name} {{ string s }}\n"),
                ),
                (
                    "lib/a.lr",
                    &format!(
                        "import {{ {name} }} from \"./b\"\nfunction {name} f({name} a, «Array<{name}>» b) {{ return a }}\n"
                    ),
                ),
            ],
            &[write_instead("Array", &list)],
        );
        assert_errors(
            &[(
                "lib/a.lr",
                &format!("function {name} f<{name}>({name} a, «Array<{name}>» b) {{ return a }}\n"),
            )],
            &[write_instead("Array", &list)],
        );
    }
    assert_no_errors(&[(
        "lib/a.lr",
        "record Array<T> { T first }\nfunction string f(Array<string> a) { return a.first }\n",
    )]);
}

/// JavaScript's globals keep the message of their own table: a type that holds a promise, and a
/// value.
#[test]
fn a_global_of_javascripts_keeps_its_own_message() {
    assert_errors(
        &[(
            "lib/a.lr",
            "function void f(«Promise<string>» a) { «Number»(\"1\") }\n",
        )],
        &[
            promise(),
            error(
                Code::F008,
                "Laros has no `Number`",
                "Use `number.parse(text)` and `math.…`.",
            ),
        ],
    );
}
