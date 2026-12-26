//! Python's `f"hi {name}"` is `"hi @{name}"` in Laros (API reference → 3.10 JavaScript globals and
//! what replaces them). Before anything else `f` is a name like any other.

use laros_diagnostics::words::Place;

use crate::{
    Expected, assert_errors, assert_no_errors, of_word, unknown, unknown_function, unknown_or_text,
};

const PATH: &str = "lib/a.lr";

/// The error of an `f` before a string.
fn no_f() -> Expected {
    of_word("f", Place::Tag)
}

/// `code`, in a function with a `string name` and a `number n`, whose errors are `expected`.
#[track_caller]
fn assert_in_a_function(code: &str, expected: &[Expected]) {
    println!("{code}");
    let file = format!("function void go(string name, number n) {{\n  {code}\n}}\n");
    assert_errors(&[(PATH, &file)], expected);
}

#[test]
fn an_f_before_a_string_is_one_error_with_no_quick_fix() {
    for string in ["\"hi {name}\"", "\"hi\""] {
        assert_in_a_function(&format!("log.info(«f»{string})"), &[no_f()]);
    }
}

/// The names in an f-string's holes are text here, so a wrong one adds no error; one in Laros's own
/// `@{ }` is code, as in any string.
#[test]
fn only_a_hole_of_laross_own_is_looked_up_in_a_string_with_an_f() {
    assert_in_a_function(
        "log.info(«f»\"{nope}\", «f»\"@{«nope»}\")",
        &[no_f(), no_f(), unknown("nope", None)],
    );
}

#[test]
fn an_f_before_anything_but_a_string_is_an_unknown_name() {
    for (code, expected) in [
        ("log.info(«f»)", unknown_or_text("f")),
        ("«f»(\"hi\")", unknown_function("f")),
        ("log.info(«f».size)", unknown("f", None)),
        ("«f»()", unknown_function("f")),
    ] {
        assert_in_a_function(code, &[expected]);
    }
}

#[test]
fn a_function_or_a_variable_called_f_may_be_a_strings_tag() {
    for file in [
        "function string f(string s) { return s }\nfunction void go() { log.info(f\"hi {name}\") }\n",
        "import { f } from \"dayjs\"\nfunction void go() { log.info(f\"hi {name}\") }\n",
        "function void go(string f) { log.info(f\"hi {name}\") }\n",
    ] {
        println!("{file}");
        assert_no_errors(&[(PATH, file)]);
    }
}
