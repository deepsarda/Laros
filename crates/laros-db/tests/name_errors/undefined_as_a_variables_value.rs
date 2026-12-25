//! `let x = undefined` is one error: "The value `undefined` there adds none either, since the
//! declaration's advice already writes `null`" (API reference → 3.10 JavaScript globals and what
//! replaces them). Where the advice leaves the value out, the value's own error is the one that its line
//! shows, before the word's: "A word that only stands before a value gives way to a name with a row on its
//! line" (`docs/errors.md` → One error for a line).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S104, S149, S150, S156, S174},
};

use crate::{Expected, assert_errors, error, not_laros};

const PATH: &str = "lib/a.lr";

fn has_no(word: &str, declaration: &str) -> Expected {
    error(S156 {
        word,
        fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from(declaration)]),
    })
}

fn use_null(name: &str) -> Expected {
    not_laros(name).rewritten_as("null")
}

/// Asserts that `let x = value`, with a mark in the value, is the one error `of_the_value`, and that the
/// word has one of its own beside it where the value stands on the next line: one that writes `declaration`.
#[track_caller]
fn assert_let_gives_way(value: &str, declaration: &str, of_the_value: &Expected) {
    println!("let x = {value}");
    let in_go = |declared: &str| {
        format!("function void go(number? n) {{\n  {declared}\n  log.info(x, n)\n}}\n")
    };
    let file = in_go(&format!("let x = {value}"));
    assert_errors(&[(PATH, &file)], std::slice::from_ref(of_the_value));
    let file = in_go(&format!("«let» x =\n    {value}"));
    let of_the_word = has_no("let", declaration);
    assert_errors(&[(PATH, &file)], &[of_the_word, of_the_value.clone()]);
}

/// The one error of `word x = name`, where `x` counts as declared: a constant of the file, which
/// never changes, and then a variable in a function.
#[track_caller]
fn assert_one_error_writes_null(name: &str) {
    for (word, mutable) in [("const", ""), ("let", "mut "), ("var", "mut ")] {
        println!("{word} x = {name}");
        let file = format!("«{word}» x = {name}\nfunction void go() {{ log.info(x) }}\n");
        assert_errors(&[(PATH, &file)], &[has_no(word, "…? x = null")]);

        let file = format!("function void go() {{\n  «{word}» x = {name}\n  log.info(x)\n}}\n");
        let declaration = format!("{mutable}…? x = null");
        assert_errors(&[(PATH, &file)], &[has_no(word, &declaration)]);
    }
}

#[test]
fn a_variable_whose_value_is_undefined_or_nil_is_one_error_that_writes_null() {
    for name in ["undefined", "nil"] {
        assert_one_error_writes_null(name);
    }
}

/// The error of `:=`, that of a type written twice, and that of a function kept in a constant each
/// write the declaration out, its `null` too, so none leaves a second one: "one mistake gives one
/// message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
#[test]
fn an_undefined_that_another_errors_advice_writes_as_null_adds_no_error() {
    let no_colon = |fix: Arg| error(S149 { word: ":=", fix });
    let kept = |header: &str| {
        let fix = NoteId::WriteOneLike.with([
            Arg::from(NoteId::AFunction),
            Arg::from(format!("{header} {{ … }}")),
        ]);
        error(S156 { word: "const", fix })
    };
    for name in ["undefined", "nil"] {
        for (declaration, expected) in [
            (
                "c «:=» §",
                no_colon(
                    NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("…? c = null")]),
                ),
            ),
            (
                "string c «:=» §",
                no_colon(NoteId::WriteType.with(["string? c = null"])),
            ),
            (
                "«string c: string» = §",
                error(S174 {
                    name: "c",
                    fix: NoteId::WriteType.with(["string? c = null"]),
                }),
            ),
            (
                "«const» c = (a = §) => { return a }",
                kept("function …? c(…? a = null)"),
            ),
            (
                "«const» c = (number n, a: string? = §) => { return a }",
                kept("function string? c(number n, string? a = null)"),
            ),
        ] {
            let declaration = declaration.replace('§', name);
            println!("{declaration}");
            let file = format!("{declaration}\nfunction void go() {{ log.info(c) }}\n");
            assert_errors(&[(PATH, &file)], std::slice::from_ref(&expected));
            let file = format!("function void go() {{\n  {declaration}\n  log.info(c)\n}}\n");
            assert_errors(&[(PATH, &file)], &[expected]);
        }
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
            (
                "s.x «:=» «§»",
                error(S149 {
                    word: ":=",
                    fix: NoteId::WriteInstead.with(["="]),
                })
                .rewritten_as("="),
            ),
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

/// The advice of the `let` shows the type alone here, so what's wrong in the value is a mistake that the
/// reader would copy.
#[test]
fn undefined_inside_a_variables_value_is_an_error_of_its_own() {
    for name in ["undefined", "nil"] {
        for (value, declaration) in [
            ("(«§»)", "mut …? x"),
            ("[«§»]", "mut List<…> x"),
            ("if (n == 1) «§» else 2", "mut … x"),
        ] {
            assert_let_gives_way(&value.replace('§', name), declaration, &use_null(name));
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
        assert_let_gives_way(&format!("«{name}».length"), "mut … x", &not_laros(name));
    }
}

/// Only `null` is written in the declaration's advice. What Laros has for `useRef`, not called, is
/// said nowhere else.
#[test]
fn another_name_from_elsewhere_keeps_its_error_as_a_variables_value() {
    for name in ["useRef", "useMemo", "createContext", "print"] {
        let declaration = format!("mut … x = {name}");
        assert_let_gives_way(&format!("«{name}»"), &declaration, &not_laros(name));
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
        assert_errors(&[(PATH, file)], &[has_no("let", "mut …? x = null")]);
    }
    let file = "function void go(number nil) {\n  x «:=» nil\n  log.info(x)\n}\n";
    let no_colon = error(S149 {
        word: ":=",
        fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("…? x = null")]),
    });
    assert_errors(&[(PATH, file)], &[no_colon]);
}
