//! The defaults of a function declared inside a body. They follow the rules of a top-level
//! function's (Language specification → Declarations → Scope, rule 6: a parameter's default sees
//! the parameters written before it), and see the names around the function besides: a name
//! declared below the function isn't declared yet, and an initializer that calls the function
//! runs its defaults (Components, pages and layouts → The body, rule 4).

use laros_diagnostics::Code;

use crate::resolve::whole_file::{Found, not_declared, resolve_whole_file};

/// `function void f() {`, `inside`, `}`: `inside` starts at line 2, column 3.
fn inside_f(inside: &str) -> String {
    format!("function void f() {{\n  {inside}\n}}\n")
}

fn found(code: Code, at: &str, text: &str, message: &str, fix: &str) -> Found {
    Found {
        code,
        at: String::from(at),
        text: String::from(text),
        message: String::from(message),
        fix: String::from(fix),
    }
}

#[test]
fn a_default_naming_nothing_is_the_error_there() {
    let file = resolve_whole_file("a.lr", &inside_f("function void g(number a = nope) { }"));
    assert_eq!(file.errors, [not_declared("2:30", "nope")]);
    assert_eq!(
        file.names,
        [
            "1:10 void = std void",
            "2:12 void = std void",
            "2:19 number = std number",
            "2:30 nope = unknown",
        ]
    );
}

/// Each name still resolves, so its type is known and nothing else is reported.
#[test]
fn a_default_reading_its_own_or_a_later_parameter_is_the_error_there() {
    let file = resolve_whole_file(
        "a.lr",
        &inside_f("function void g(number a = a, number b = c, number c = 1) { }"),
    );
    assert_eq!(
        file.errors,
        [
            found(
                Code::F012,
                "2:30",
                "a",
                "the default of `a` reads `a` itself, which has no value until its default is worked out",
                "Give `a` a default that doesn't read it, like a constant or a parameter or field written before it.",
            ),
            found(
                Code::F009,
                "2:44",
                "c",
                "the default of `b` reads `c`, a parameter written after it",
                "Move `c` before `b`, or work the value out in the body.",
            ),
        ]
    );
    assert_eq!(
        file.names,
        [
            "1:10 void = std void",
            "2:12 void = std void",
            "2:19 number = std number",
            "2:30 a = local 2:26",
            "2:33 number = std number",
            "2:44 c = local 2:54",
            "2:47 number = std number",
        ]
    );
}

#[test]
fn a_default_reading_a_local_declared_below_the_function_is_the_error_there() {
    let file = resolve_whole_file(
        "a.lr",
        &inside_f("function void g(number a = q) { }\n  number q = 1"),
    );
    assert_eq!(
        file.errors,
        [found(
            Code::F006,
            "2:30",
            "q",
            "`q` isn't declared yet: it's declared below, at 3:10",
            "Move its declaration above this line.",
        )]
    );
    assert_eq!(
        file.names,
        [
            "1:10 void = std void",
            "2:12 void = std void",
            "2:19 number = std number",
            "2:30 q = local 3:10",
            "3:3 number = std number",
        ]
    );
}

#[test]
fn a_default_reads_an_earlier_parameter_and_a_local_above_the_function() {
    let file = resolve_whole_file(
        "a.lr",
        "function void f() {\n  number q = 1\n  function void g(number a = q, number b = a) { }\n}\n",
    );
    assert_eq!(file.errors, []);
    assert_eq!(
        file.names,
        [
            "1:10 void = std void",
            "2:3 number = std number",
            "3:12 void = std void",
            "3:19 number = std number",
            "3:30 q = local 2:10",
            "3:33 number = std number",
            "3:44 a = local 3:26",
        ]
    );
}

/// The second `x` is the one mistake. Every `x` after it is the first, which has the name, so its
/// own default, which reads `x`, reads the parameter written before it.
#[test]
fn a_parameter_declared_twice_is_the_one_error_and_its_default_reads_the_first() {
    let file = resolve_whole_file(
        "a.lr",
        &inside_f("function void g(number x, number a = x, number x = x) { }"),
    );
    assert_eq!(
        file.errors,
        [found(
            Code::F005,
            "2:50",
            "x",
            "`x` is already declared: it's a parameter of `g`",
            "Give this one another name.",
        )]
    );
    assert_eq!(
        file.names,
        [
            "1:10 void = std void",
            "2:12 void = std void",
            "2:19 number = std number",
            "2:29 number = std number",
            "2:40 x = local 2:26",
            "2:43 number = std number",
            "2:54 x = local 2:26",
        ]
    );
}

/// `total` is set by calling `sum`, which calls `low`, whose default reads `rate`, declared
/// below `total`.
#[test]
fn an_initializer_whose_call_runs_a_default_that_reads_a_later_value_is_an_error() {
    let file = resolve_whole_file(
        "components/a.component.lr",
        concat!(
            "component A() {\n",
            "  function number sum() { return low() }\n",
            "  number total = sum()\n",
            "  number rate = 1\n",
            "  function number low(number r = rate) { return r }\n",
            "  <p>a</p>\n",
            "}\n",
        ),
    );
    assert_eq!(
        file.errors,
        [found(
            Code::F010,
            "3:18",
            "sum",
            "`total` is set by calling sum, which calls low, which reads `rate`, declared below",
            "Move `rate` above `total`.",
        )]
    );
    assert_eq!(
        file.names,
        [
            "2:12 number = std number",
            "2:34 low = local 5:19",
            "3:3 number = std number",
            "3:18 sum = local 2:19",
            "4:3 number = std number",
            "5:12 number = std number",
            "5:23 number = std number",
            "5:34 rate = local 4:10",
            "5:49 r = local 5:30",
        ]
    );
}
