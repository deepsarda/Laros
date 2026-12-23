//! Python's `f"hi {name}"` is `"hi ${name}"` in Laros (API reference → 3.10 JavaScript globals and
//! what replaces them), and the one error, at the `f`, writes out the whole string where that's
//! plain. Before anything else `f` is a name like any other.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

const PATH: &str = "lib/a.lr";

/// The error of an `f` before a string, whose advice is `written`.
fn no_f(written: &str) -> Expected {
    error(Code::F008, "Laros has no `f`", &format!("Use `{written}`."))
}

/// `code`, in a function with a `string name` and a `number n`, whose errors are `expected`.
#[track_caller]
fn assert_in_a_function(code: &str, expected: &[Expected]) {
    println!("{code}");
    let file = format!("function void go(string name, number n) {{\n  {code}\n}}\n");
    assert_errors(&[(PATH, &file)], expected);
}

#[test]
fn a_string_with_an_f_is_told_the_same_string_with_laross_holes() {
    for (string, written) in [
        (r#""hi {name}""#, r#""hi ${name}""#),
        (r#""{name}""#, r#""${name}""#),
        (r#""{name}{n}""#, r#""${name}${n}""#),
        (r#""{name.length} of {n}!""#, r#""${name.length} of ${n}!""#),
        // One with no holes needs no `f`.
        (r#""hi""#, r#""hi""#),
        (r#""""#, r#""""#),
        // Python writes a brace of the text twice, and Laros's own strings have it once.
        (r#""{{n}} is {n}""#, r#""{n} is ${n}""#),
        ("\"\"\"\n    hi {name}\n    \"\"\"", r#""hi ${name}""#),
    ] {
        assert_in_a_function(&format!("log.info(«f»{string})"), &[no_f(written)]);
    }
}

/// What a hole holds may be written otherwise in Laros, like `len(name)`, and `{n:.2f}` has no form
/// there. So the advice shows the table's example, and doesn't write out something wrong.
#[test]
fn a_string_with_more_than_names_in_its_holes_is_told_the_example() {
    for string in [
        r#""{len(name)}""#,
        r#""{n + 1}""#,
        r#""{n:.2f}""#,
        r#""{n!r}""#,
        r#""{n=}""#,
        r#""{name[0]}""#,
        r#""{ }""#,
        r#""{}""#,
        // No name in Laros: a reserved word, `_`, and Python's own literals.
        r#""{match}""#,
        r#""{number}""#,
        r#""{_}""#,
        r#""{None}""#,
        r#""{True}""#,
        r#""{False}""#,
        // A brace with no other.
        r#""{name""#,
        r#""name}""#,
        // `${` opens a hole of Laros's.
        r#""it costs ${n}""#,
        r#""it costs $5, {name}""#,
        // An escape would have to be written again.
        r#""{name}\n""#,
        r#""\"{name}\"""#,
    ] {
        let code = format!("log.info(«f»{string})");
        assert_in_a_function(&code, &[no_f(r#""hi ${name}""#)]);
    }
}

/// A message is one line, so it doesn't copy a text of any length.
#[test]
fn a_long_string_with_an_f_is_told_the_example() {
    let string = format!("\"{}{{name}}\"", "word after word ".repeat(20));
    let code = format!("log.info(«f»{string})");
    assert_in_a_function(&code, &[no_f("\"hi ${name}\"")]);
}

/// The names in an f-string's holes are text here, so a wrong one adds no error; one in Laros's own
/// `${ }` is code, as in any string.
#[test]
fn only_a_hole_of_laross_own_is_looked_up_in_a_string_with_an_f() {
    assert_in_a_function(
        "log.info(«f»\"{nope}\", «f»\"${«nope»}\")",
        &[
            no_f("\"${nope}\""),
            no_f("\"hi ${name}\""),
            unknown("nope", None),
        ],
    );
}

#[test]
fn an_f_before_anything_but_a_string_is_an_unknown_name() {
    for code in [
        "log.info(«f»)",
        "«f»(\"hi\")",
        "log.info(«f».size)",
        "«f»()",
    ] {
        assert_in_a_function(code, &[unknown("f", None)]);
    }
}

#[test]
fn a_function_or_a_variable_called_f_may_be_a_strings_tag() {
    for file in [
        "function string f(string s) { return s }\nfunction void go() { log.info(f\"hi {name}\") }\n",
        "import { f } from \"react\"\nfunction void go() { log.info(f\"hi {name}\") }\n",
        "function void go(string f) { log.info(f\"hi {name}\") }\n",
    ] {
        println!("{file}");
        assert_no_errors(&[(PATH, file)]);
    }
}
