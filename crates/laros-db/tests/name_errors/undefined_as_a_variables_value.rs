//! `let x = undefined` is one error: "The value `undefined` there adds none either, since the
//! declaration's advice already writes `null`" (API reference → 3.10 JavaScript globals and what
//! replaces them). Where the advice leaves the value out, the value has its own error still.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error};

const PATH: &str = "lib/a.lr";

fn has_no(word: &str, declaration: &str) -> Expected {
    error(
        Code::S156,
        &format!("Laros has no `{word}`"),
        &format!("Write a type, like {declaration}."),
    )
}

fn use_null(name: &str) -> Expected {
    error(Code::F008, &format!("Laros has no `{name}`"), "Use `null`.").rewritten_as("null")
}

/// The one error of `word x = name`, where `x` counts as declared: a constant of the file, which
/// never changes, and then a variable in a function.
#[track_caller]
fn assert_one_error_writes_null(name: &str) {
    for (word, mutable) in [("const", ""), ("let", "mut "), ("var", "mut ")] {
        println!("{word} x = {name}");
        let file = format!("«{word}» x = {name}\nfunction void go() {{ log.info(x) }}\n");
        assert_errors(&[(PATH, &file)], &[has_no(word, "string? x = null")]);

        let file = format!("function void go() {{\n  «{word}» x = {name}\n  log.info(x)\n}}\n");
        let declaration = format!("{mutable}string? x = null");
        assert_errors(&[(PATH, &file)], &[has_no(word, &declaration)]);
    }
}

#[test]
fn a_variable_whose_value_is_undefined_or_nil_is_one_error_that_writes_null() {
    for name in ["undefined", "nil"] {
        assert_one_error_writes_null(name);
    }
}

/// The advice shows the type alone here, so what's wrong in the value is a mistake that the reader
/// would copy.
#[test]
fn undefined_inside_a_variables_value_is_an_error_of_its_own() {
    for name in ["undefined", "nil"] {
        for (value, declaration) in [
            ("(«§»)", "mut string x"),
            ("[«§»]", "mut List<string> x"),
            ("if (n == 1) «§» else 2", "mut string x"),
        ] {
            println!("let x = {value} with {name}");
            let value = value.replace('§', name);
            let file =
                format!("function void go(number? n) {{\n  «let» x = {value}\n  log.info(x)\n}}\n");
            assert_errors(
                &[(PATH, &file)],
                &[has_no("let", declaration), use_null(name)],
            );
        }
    }
}

/// With its type written, nothing but `undefined` is wrong.
#[test]
fn undefined_after_a_type_and_a_name_is_the_one_error() {
    for name in ["undefined", "nil"] {
        for declaration in ["number? x", "mut number? x"] {
            println!("{declaration} = {name}");
            let file =
                format!("function void go() {{\n  {declaration} = «{name}»\n  log.info(x)\n}}\n");
            assert_errors(&[(PATH, &file)], &[use_null(name)]);
        }
    }
}

/// What stands before a member isn't written as `null`, which has none.
#[test]
fn undefined_before_a_member_is_an_error_of_its_own_with_no_edit() {
    for name in ["undefined", "nil"] {
        println!("{name}");
        let file =
            format!("function void go() {{\n  «let» x = «{name}».length\n  log.info(x)\n}}\n");
        let no_edit = error(Code::F008, &format!("Laros has no `{name}`"), "Use `null`.");
        assert_errors(&[(PATH, &file)], &[has_no("let", "mut string? x"), no_edit]);
    }
}

/// Only `null` is written in the declaration's advice. What Laros has for `useRef`, not called, is
/// said nowhere else.
#[test]
fn another_name_from_elsewhere_keeps_its_error_as_a_variables_value() {
    for (name, instead) in [
        ("useRef", "Use `ref` for an element, or `mut` for a value."),
        ("useMemo", "Use a `derived` value."),
        ("createContext", "Use a `store`."),
        ("print", "Use `log.info(\"…\")`."),
    ] {
        println!("{name}");
        let file = format!("function void go() {{\n  «let» x = «{name}»\n  log.info(x)\n}}\n");
        let no = error(Code::F008, &format!("Laros has no `{name}`"), instead);
        assert_errors(
            &[(PATH, &file)],
            &[has_no("let", &format!("mut string x = {name}")), no],
        );
    }
}

/// The word `let` is wrong whatever its value is.
#[test]
fn a_variable_whose_value_is_the_files_own_undefined_is_one_error_too() {
    for file in [
        "number undefined = 1\nfunction void go() {\n  «let» x = undefined\n  log.info(x)\n}\n",
        "function void go(number undefined) {\n  «let» x = undefined\n  log.info(x)\n}\n",
    ] {
        println!("{file}");
        assert_errors(&[(PATH, file)], &[has_no("let", "mut string? x = null")]);
    }
}
