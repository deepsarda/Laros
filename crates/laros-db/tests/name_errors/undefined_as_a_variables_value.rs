//! In `const x = undefined`, the error is the one about the `undefined`: "A word that only stands before a
//! value gives way to a name with a row on its line" (`docs/errors.md` → One error for a line). An error whose
//! advice already writes `null` for it leaves none.

use laros_diagnostics::words::Place::{Between, Statement};
use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S104, S150, S156, S174},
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

/// The error of a type written twice writes the declaration out, its `null` too: "one mistake gives one
/// message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
#[test]
fn an_undefined_that_another_errors_advice_writes_as_null_adds_no_error() {
    for name in ["undefined", "nil"] {
        println!("{name}");
        let declaration = format!("«string c: string» = {name}");
        let twice = error(S174 {
            name: "c",
            fix: NoteId::WriteType.with(["string? c = null"]),
        });
        let file = format!("{declaration}\nfunction void go() {{ log.info(c) }}\n");
        assert_errors(&[(PATH, &file)], std::slice::from_ref(&twice));
        let file = format!("function void go() {{\n  {declaration}\n  log.info(c)\n}}\n");
        assert_errors(&[(PATH, &file)], &[twice]);
    }
}

/// The error of `async` writes the header out where something in it has to change, and "what the
/// advice already writes is no error of its own" (Declarations → The order of parts).
#[test]
fn a_default_of_undefined_that_the_advice_for_async_writes_as_null_adds_no_error() {
    let no_async = |header: &str| {
        let fix =
            NoteId::WriteOneLike.with([Arg::from(NoteId::TheFunctionWithoutIt), Arg::from(header)]);
        error(S156 { word: "async", fix })
    };
    for name in ["undefined", "nil"] {
        for (path, place, header, result) in [
            (PATH, "«async» function ‹ { return a }\n", "a = §", "…?"),
            (
                PATH,
                "export «async» function ‹ { return a }\n",
                "a = §",
                "…?",
            ),
            (PATH, "function «async» ‹ { return a }\n", "a = §", "…?"),
            (
                PATH,
                "«async» function ‹ { return a }\n",
                "string? a = §",
                "string?",
            ),
            (
                PATH,
                "function void go() {\n  «async» function ‹ { return a }\n  g()\n}\n",
                "a = §",
                "…?",
            ),
            (
                PATH,
                "record R { string id }\nimpl R {\n  «async» function ‹ { return a }\n}\n",
                "a = §",
                "…?",
            ),
            (
                PATH,
                "interface R {\n  «async» function ‹\n}\n",
                "a = §",
                "void",
            ),
            (
                "lib/a.component.lr",
                "component A() {\n  «async» function ‹ { return a }\n  <p>a</p>\n}\n",
                "a = §",
                "…?",
            ),
        ] {
            let file = place.replace('‹', &format!("g({})", header.replace('§', name)));
            println!("{file}");
            let ty = result.replace("void", "…?");
            let expected = no_async(&format!("function {result} g({ty} a = null)"));
            assert_errors(&[(path, &file)], &[expected]);
        }
    }
}

/// Where the function has its result's type, the advice needs no parameter, so it writes none.
#[test]
fn a_default_of_undefined_that_no_advice_writes_keeps_its_error() {
    for name in ["undefined", "nil"] {
        println!("{name}");
        let file = format!(
            "«async» function string g(string? a = «{name}») {{ return \"a\" }}\n\
             function string? h(string? a = «{name}») {{ return a }}\n"
        );
        let no_async = error(S156 {
            word: "async",
            fix: NoteId::WriteOneLike.with([
                Arg::from(NoteId::TheFunctionWithoutIt),
                Arg::from("function string g()"),
            ]),
        });
        assert_errors(
            &[(PATH, &file)],
            &[no_async, use_null(name), use_null(name)],
        );
    }
}

/// The advice for `<T extends …>` writes the whole header too.
#[test]
fn a_default_of_undefined_that_the_advice_for_a_bound_writes_as_null_adds_no_error() {
    for name in ["undefined", "nil"] {
        println!("{name}");
        let file = format!(
            "record Foo {{ string id }}\n\
             function T g<T «extends Foo»>(T? a = {name}) {{ return a.orBug(\"\") }}\n"
        );
        let bound = error(S020 {
            expected: NoteId::Quoted.with([">"]),
            found: NoteId::Quoted.with(["extends Foo"]),
            fix: NoteId::WriteType.with(["function T g<T>(T? a = null) where T is Foo"]),
        });
        assert_errors(&[(PATH, &file)], &[bound]);
    }
}

/// The advice of each of these is about something else, and leaves the value as it stands.
#[test]
fn an_undefined_that_the_first_errors_advice_leaves_is_a_second_error() {
    for name in ["undefined", "nil"] {
        for (statement, first) in [
            (
                "«any» c := «§»",
                error(S150 {
                    found: "any",
                    example: "…? c",
                }),
            ),
            ("c «:=» «§»", of_word(":=", Between)),
            ("s.x «:=» «§»", of_word(":=", Between).rewritten_as("=")),
            (
                "«x: string» = «§»",
                error(S104 {
                    found: "x: string",
                    fix: NoteId::WriteType.with(["string? x"]),
                }),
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
