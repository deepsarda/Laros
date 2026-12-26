//! Python's `f"hi {name}"` is `"hi @{name}"` in Laros (API reference → 3.10 JavaScript globals and
//! what replaces them). `laros fix` writes the whole string where that's plain. Before anything else `f` is a name like any other.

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
fn a_string_with_an_f_is_rewritten_as_the_same_string_with_laross_holes() {
    for (string, written) in [
        (r#""hi {name}""#, r#""hi @{name}""#),
        (r#""{name}""#, r#""@{name}""#),
        (r#""{name}{n}""#, r#""@{name}@{n}""#),
        (r#""{name.length} of {n}!""#, r#""@{name.length} of @{n}!""#),
        // One with no holes needs no `f`.
        (r#""hi""#, r#""hi""#),
        (r#""""#, r#""""#),
        // Python writes a brace of the text twice, and Laros's own strings have it once.
        (r#""{{n}} is {n}""#, r#""{n} is @{n}""#),
        // A `$` is text in both.
        (r#""it costs $5, {name}""#, r#""it costs $5, @{name}""#),
        (r#""it costs $ {n}""#, r#""it costs $ @{n}""#),
        ("\"\"\"\n    hi {name}\n    \"\"\"", r#""hi @{name}""#),
    ] {
        let code = format!("log.info(«f»{string})");
        assert_in_a_function(&code, &[no_f().rewritten_with(string, written)]);
    }
}

/// What a hole holds may be written otherwise in Laros, like `len(name)`, and `{n:.2f}` has no form
/// there. So there's no edit, which would write out something wrong.
#[test]
fn a_string_with_more_than_names_in_its_holes_has_no_edit() {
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
        // `@{` opens a hole of Laros's.
        r#""it costs @{n}""#,
        // An escape would have to be written again.
        r#""{name}\n""#,
        r#""\"{name}\"""#,
        // These braces are text, and would become a value.
        r#""\{name}""#,
        r#""a \{b\} {name}""#,
    ] {
        let code = format!("log.info(«f»{string})");
        assert_in_a_function(&code, &[no_f()]);
    }
}

/// The advice is as short as ever, and `laros fix` writes the whole string.
#[test]
fn a_long_string_with_an_f_is_written_out_whole() {
    let words = "word after word ".repeat(20);
    let string = format!("\"{words}{{name}}\"");
    let code = format!("log.info(«f»{string})");
    let written = format!("\"{words}@{{name}}\"");
    assert_in_a_function(&code, &[no_f().rewritten_with(&string, &written)]);
}

/// The names in an f-string's holes are text here, so a wrong one adds no error; one in Laros's own
/// `@{ }` is code, as in any string.
#[test]
fn only_a_hole_of_laross_own_is_looked_up_in_a_string_with_an_f() {
    assert_in_a_function(
        "log.info(«f»\"{nope}\", «f»\"@{«nope»}\")",
        &[
            no_f().rewritten_with("\"{nope}\"", "\"@{nope}\""),
            no_f(),
            unknown("nope", None),
        ],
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
