//! In `const x = undefined`, the error is the one about the `undefined`: "A word that only stands before a
//! value gives way to a name with a row on its line" (`docs/errors.md` → One error for a line).

use laros_diagnostics::{
    messages::S104,
    words::Place::{Between, Statement},
};

use crate::{Expected, assert_errors, error, not_laros, of_word};

const PATH: &str = "lib/a.lr";

fn use_null(name: &str) -> Expected {
    not_laros(name).rewritten_as("null")
}

/// Asserts that `const x = value`, with a mark in the value, is the one error `of_the_value`, as a constant of
/// the file and in a function, with `let` and `var` too. With the value on the next line, the word has its
/// error on its own.
#[track_caller]
fn assert_gives_way(value: &str, of_the_value: &Expected) {
    for word in ["const", "let", "var"] {
        println!("{word} x = {value}");
        let both = [of_word(word, Statement), of_the_value.clone()];
        for (declared, errors) in [
            (format!("{word} x = {value}"), &both[1..]),
            (format!("«{word}» x =\n    {value}"), &both[..]),
        ] {
            let of_the_file =
                format!("number? n = null\n{declared}\nfunction void go() {{ log.info(x, n) }}\n");
            assert_errors(&[(PATH, &of_the_file)], errors);
            let in_go =
                format!("function void go(number? n) {{\n  {declared}\n  log.info(x, n)\n}}\n");
            assert_errors(&[(PATH, &in_go)], errors);
        }
    }
}

#[test]
fn undefined_as_a_variables_value_or_inside_it_is_the_one_error_of_its_line() {
    for name in ["undefined", "nil"] {
        for value in ["«§»", "(«§»)", "[«§»]", "if (n == 1) «§» else 2"] {
            assert_gives_way(&value.replace('§', name), &use_null(name));
        }
    }
}

/// The advice of each of these is about something else, and leaves the value as it stands.
#[test]
fn an_undefined_that_the_first_errors_advice_leaves_is_a_second_error() {
    for name in ["undefined", "nil"] {
        for (statement, first) in [
            (
                "«string? c: string» = «§»",
                error(S104::Twice { right: "string? c" }).without(": string"),
            ),
            ("c «:=» «§»", of_word(":=", Between)),
            ("s.x «:=» «§»", of_word(":=", Between).rewritten_as("=")),
            (
                "«x: string» = «§»",
                error(S104::Variable { right: "string x" }).rewritten_as("string x"),
            ),
        ] {
            let statement = statement.replace('§', name);
            println!("{statement}");
            let file = format!(
                "record S {{ string? x }}\nfunction void go(S s) {{\n  {statement}\n  log.info(s)\n}}\n"
            );
            assert_errors(&[(PATH, &file)], &[first, use_null(name)]);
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
        assert_gives_way(&format!("«{name}».length"), &not_laros(name));
    }
}

/// What Laros has for `useRef`, not called, is said nowhere else.
#[test]
fn another_name_from_elsewhere_keeps_its_error_as_a_variables_value() {
    for name in ["useRef", "useMemo", "createContext", "print"] {
        assert_gives_way(&format!("«{name}»"), &not_laros(name));
    }
}

/// One that the program declares is its own wherever no error writes `null` for it.
#[test]
fn the_programs_own_undefined_or_nil_is_no_error() {
    for name in ["undefined", "nil"] {
        let uses = "string? a = §\n  mut string? b = (§)\n  b = §\n  log.info(a, b, § == null)";
        let uses = uses.replace('§', name);
        for file in [
            format!("string? {name} = \"a\"\nfunction void go() {{\n  {uses}\n}}\n"),
            format!("function void go(string? {name}) {{\n  {uses}\n}}\n"),
            format!("function void go() {{\n  string? {name} = \"a\"\n  {uses}\n}}\n"),
        ] {
            println!("{file}");
            assert_errors(&[(PATH, &file)], &[]);
        }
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
        assert_errors(&[(PATH, file)], &[of_word("let", Statement)]);
    }
    let file = "function void go(number nil) {\n  x «:=» nil\n  log.info(x)\n}\n";
    assert_errors(&[(PATH, file)], &[of_word(":=", Between)]);
}
