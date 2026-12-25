//! An `else` in code that follows no `if` block is one error at the `else`, and its block
//! still parses. Written `@else`, it also has the mistake of an `@` keyword in code, at the `@`
//! (Language specification → Markup → Modes → Back to code with @, rule 6): both are found, and the `@`'s
//! is shown, since it comes first on the line.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

fn else_without_if(input: &str) -> Diag {
    diag(
        Code::S075,
        at(input, "else", 0),
        "else",
        "this `else` doesn't follow an `if` block, so there's nothing for it to continue",
        "Put it after the closing `}` of an `if`, or remove it.",
    )
}

fn at_else_in_code(input: &str) -> Diag {
    diag(
        Code::S034,
        at(input, "@", 0),
        "@",
        "@ only switches to code inside markup, and here you're in code already",
        "Write `else` without the `@`.",
    )
    .safe("")
}

#[test]
fn an_else_after_a_call_in_a_body() {
    let input = "f()\nelse { g() }\n";
    assert_parse(
        "else_after_a_call",
        Entry::Body,
        input,
        &[else_without_if(input)],
    );
}

#[test]
fn an_else_with_a_condition_of_its_own_after_a_call() {
    let input = "f()\nelse if (c) { g() }\nend()\n";
    assert_parse(
        "else_if_after_a_call",
        Entry::Body,
        input,
        &[else_without_if(input)],
    );
}

#[test]
fn an_else_alone_in_a_functions_body() {
    let input = "function void f() {\n  else { g() }\n}\n";
    assert_parse(
        "else_alone_in_a_function",
        Entry::File,
        input,
        &[else_without_if(input)],
    );
}

#[test]
fn an_at_else_after_a_call_in_a_body() {
    let input = "f()\n@else { g() }\n";
    let found = [at_else_in_code(input), else_without_if(input)];
    let checked = assert_parse("at_else_after_a_call", Entry::Body, input, &found[..1]);
    assert_eq!(checked.found, found);
}

#[test]
fn an_at_else_alone_in_a_functions_body() {
    let input = "function void f() {\n  @else { g() }\n}\n";
    let found = [at_else_in_code(input), else_without_if(input)];
    let checked = assert_parse(
        "at_else_alone_in_a_function",
        Entry::File,
        input,
        &found[..1],
    );
    assert_eq!(checked.found, found);
}
