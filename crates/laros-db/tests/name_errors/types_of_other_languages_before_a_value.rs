//! A declaration whose own type is another language's, like `int limit = 5`, gets the same error as
//! the type gets anywhere else (Language specification → Declarations → Scope): "A type's name from
//! another language gets an error that says what Laros has for it".

use crate::types_of_other_languages::{NAMES, assert_named};
use crate::{assert_no_errors, compare, no_foreign_type};

#[test]
fn another_languages_type_before_a_value_gets_laross_own_name() {
    for name in NAMES {
        let expected = no_foreign_type(name);
        for marked in [
            "«T» limit = 5\n",
            "function void f() { «T» a = 1 }\n",
            "function void f() { mut «T» a = 1 }\n",
        ] {
            assert_named("lib/a.lr", marked, name, &expected);
        }
    }
}

/// No language has these orders, so it's enough that each has an error, whichever it is.
#[test]
fn words_and_types_in_an_order_of_no_language_have_an_error() {
    let file_with = |line: &str| {
        format!(
            "record Todo {{ string title }}\n\
             function number f<T, U, V>(number a) {{ return a }}\n\
             function void g(number b) {{\n  mut number x = 0\n  {line}\n  x = b\n}}\n"
        )
    };
    for (written, right) in [
        ("number mut count = 1", "mut number count = 1"),
        ("string mut name = \"a\"", "mut string name = \"a\""),
        ("foo bar baz = 3", "number baz = 3"),
        ("long long a = 5", "number a = 5"),
        ("x = f<Todo, any, int>(b)", "x = f<Todo, string, number>(b)"),
    ] {
        let (found, _) = compare(&[("lib/a.lr", &file_with(written))], &[]);
        assert!(!found.is_empty(), "{written}");
        assert_no_errors(&[("lib/a.lr", &file_with(right))]);
    }
}
