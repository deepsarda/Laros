//! "A type's name from another language gets an error that says what Laros has for it, since importing it
//! would never help", so `int` is `number`, `str` is `string` and `Array<T>` is `List<T>`. "A type of
//! yours with such a name is found first, as ever" (Language specification → Declarations →
//! Scope). What the error says is the word's row in the table of words, so a test names the word alone.

use crate::generic_types_of_other_languages::errors_of_names;
use crate::{Expected, assert_errors, assert_no_errors, no_foreign_type, no_type, not_laros};

/// Another language's names for types that Laros has another name for.
pub(crate) const NAMES: [&str; 8] = [
    "int", "float", "Number", "bool", "Boolean", "String", "str", "char",
];

/// Asserts that `marked`, with `name` in place of each `T`, has an error at each mark alone.
#[track_caller]
pub(crate) fn assert_named(path: &str, marked: &str, name: &str, expected: &Expected) {
    let marks = marked.matches('«').count();
    let source = marked.replace("«T»", &format!("«{name}»"));
    println!("{source}");
    assert_errors(&[(path, &source)], &vec![expected.clone(); marks]);
}

#[test]
fn another_languages_type_gets_laross_own_name_wherever_a_type_is_written() {
    for name in NAMES {
        let expected = no_foreign_type(name);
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
                "app.config.lr",
                "config { env { «T» a = 1; public «T» b } }\n",
            ),
        ] {
            assert_named(path, marked, name, &expected);
        }
    }
}

/// `List<` at a statement's start opens type arguments (Markup → Where a tag can
/// start, rule 2), and with a name and a `=` after its `>` the line is plainly a declaration.
#[test]
fn a_type_argument_of_a_local_gets_laross_name_for_it() {
    for name in NAMES {
        let expected = no_foreign_type(name);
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
    for name in NAMES {
        let expected = no_foreign_type(name);
        for marked in [
            "function List<number> f(List<string> l) { return l.map((«T» a) => 1) }\n",
            "function List<number> f(List<string> l) { return l.map((List<«T»> a) => 1) }\n",
            "function void f(List<string> l) { l.forEach((string s, «T» a) => { f(l) }) }\n",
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
        "function List<number> f(List<string> l) { return l.map((«foo» a) => 1) }\n",
        "function List<string> f(List<string> l) { return l.map((string s, «foo» a) => a) }\n",
        "function void f(List<string> l) { l.forEach((List<«foo»> a) => { f(l) }) }\n",
    ] {
        assert_errors(&[("lib/a.lr", marked)], &[no_type("foo")]);
    }
}

/// A call's type arguments are types too.
#[test]
fn a_calls_type_argument_gets_laross_name_for_it() {
    for name in NAMES {
        let expected = no_foreign_type(name);
        for marked in [
            "function void f(string s) { log.info(json.parse<«T»>(s)) }\n",
            "function void f(string s) { log.info(json.parse<List<«T»>>(s)) }\n",
        ] {
            assert_named("lib/a.lr", marked, name, &expected);
        }
    }
    let marked = "function void f(string s) { log.info(json.parse<«Array»<«int»>>(s)) }\n";
    assert_errors(&[("lib/a.lr", marked)], &errors_of_names(marked));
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
    for name in NAMES {
        if name.starts_with(|c: char| c.is_ascii_uppercase()) {
            let source = format!("function boolean f(string s) {{ return s is {name} }}\n");
            assert_no_errors(&[("lib/a.lr", &source)]);
        } else {
            assert_named(
                "lib/a.lr",
                "function boolean f(string s) { return s is «T» }\n",
                name,
                &no_foreign_type(name),
            );
        }
    }
}

/// "The error marks the name alone", so what an array holds has an error of its own.
#[test]
fn a_name_inside_an_array_has_an_error_beside_the_arrays() {
    for marked in [
        "«Array»<string>",
        "«Array»<«int»>",
        "«Array»<«Boolean»>",
        "«Array»<«Array»<«int»>>",
        "«Array»<«Array»<«int»>?>",
        "«Array»<((«int») => «bool»)?>",
        "«Array»<(«int», «str») => «Array»<«bool»>>",
        "«Array»<Map<«String», R>>",
        "«Array»<«Promise»<«int»>>",
        "«Array»<«Ordr»>",
        "Map<string, «Array»<«int»>>?",
    ] {
        for source in [
            format!("function void f({marked} a) {{ }}\nrecord R {{ string s }}\n"),
            format!("record R {{ {marked} a }}\n"),
            format!("record R {{ List<{marked}> a; string b }}\n"),
        ] {
            println!("{source}");
            assert_errors(&[("lib/a.lr", &source)], &errors_of_names(marked));
        }
    }
}

#[test]
fn a_type_of_any_value_has_no_name_in_laros() {
    for name in ["any", "unknown", "object"] {
        let expected = no_foreign_type(name);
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
        // Declared, imported, and a type parameter.
        assert_errors(
            &[(
                "lib/a.lr",
                &format!(
                    "record {name} {{ string s }}\nfunction {name} f({name} a, «Array»<{name}> b) {{ return a }}\n"
                ),
            )],
            &[no_foreign_type("Array")],
        );
        assert_errors(
            &[
                ("lib/b.lr", &format!("record {name} {{ string s }}\n")),
                (
                    "lib/a.lr",
                    &format!(
                        "import {{ {name} }} from \"./b\"\nfunction {name} f({name} a, «Array»<{name}> b) {{ return a }}\n"
                    ),
                ),
            ],
            &[no_foreign_type("Array")],
        );
        assert_errors(
            &[(
                "lib/a.lr",
                &format!("function {name} f<{name}>({name} a, «Array»<{name}> b) {{ return a }}\n"),
            )],
            &[no_foreign_type("Array")],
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
            "function void f(«Promise»<string> a) { «Number»(\"1\") }\n",
        )],
        &[no_foreign_type("Promise"), not_laros("Number")],
    );
}
