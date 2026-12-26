//! What a function with an arrow, a call of React's or a `require` names counts as declared: "one
//! mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
//! So every use below, the calls of a setter and the reads of `.current` too, adds no error, and a name
//! that nothing declares is reported as ever.
//!
//! "Where a call of one is the value of a `const`, a `let` or a `var`, the line's error is the one about
//! the name" (API reference → 3.10 JavaScript globals and what replaces them). With the value on the next
//! line, the word has an error of its own, which writes the whole declaration.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S156, S181, S182},
};

use crate::{
    Expected, assert_declares, assert_errors, assert_undeclared, error, no_foreign_type, not_laros,
    unknown, unknown_function, unknown_or_text,
};

const COMPONENT: &str = "components/a.component.lr";
const SERVER: &str = "lib/a.server.lr";

fn no_word(word: &str, fix: &str) -> Expected {
    error(S156 { word, fix })
}

/// What's written with `«…»` around the error's place, the word it names, its advice, and a use of
/// what it declares with `«…»` around each name.
type Row = (&'static str, &'static str, &'static str, &'static str);

/// Asserts that each row of `table`, in the `§` of `text` with its use in the `¤`, is its one error
/// beside the one for the name that isn't there, and that the names it uses are known by it alone.
#[track_caller]
fn assert_adds_no_second_error(path: &str, text: &str, table: &[Row]) {
    for (written, word, fix, used) in table {
        assert_declares(
            (path, text),
            (written, ""),
            used,
            &[no_word(word, fix), unknown_or_text("wrong1")],
        );
    }
}

/// A declaration whose value a function from elsewhere gives: its word and its names, the value with
/// `«…»` around the function's name and around a type that isn't Laros's, what the word's error says
/// where the function's isn't on its line, and a use of what it declares with `«…»` around each name.
type FromElsewhere = (
    &'static str,
    &'static str,
    Option<&'static str>,
    &'static str,
);

/// Asserts of each row of `table`, in the `§` of `text` with its use in the `¤`, what
/// [`assert_adds_no_second_error`] does: on one line, and with the value on the next one.
#[track_caller]
fn assert_the_functions_name_is_the_error(path: &str, text: &str, table: &[FromElsewhere]) {
    for (declared, value, of_the_word, used) in table {
        let mut marked = value.split('«').skip(1).map(|rest| {
            let (name, _) = rest.split_once('»').expect("a mark to close");
            name
        });
        let mut expected = vec![not_laros(marked.next().expect("the function's name"))];
        expected.extend(marked.map(no_foreign_type));
        expected.push(unknown_or_text("wrong1"));
        let one_line = format!("{declared} = {value}");
        assert_declares((path, text), (&one_line, ""), used, &expected);
        let (word, names) = declared.split_once(' ').expect("a word and its names");
        let mark = |word: &str| match of_the_word {
            Some(_) => format!("«{word}»"),
            None => String::from(word),
        };
        let two_lines = format!("{} {names} =\n    {value}", mark(word));
        let of_the_word = of_the_word.map(|fix| no_word(word, fix));
        let expected: Vec<Expected> = of_the_word.into_iter().chain(expected).collect();
        assert_declares((path, text), (&two_lines, ""), used, &expected);
    }
}

#[test]
fn a_function_with_an_arrow_is_declared_with_its_parameters() {
    let table: [Row; 6] = [
        (
            "«const» add = (a: number, b: number) => a + b",
            "const",
            "Write a function, like function number add(number a, number b) { … }.",
            "«add»(1, 2)",
        ),
        (
            "«let» add = async (a: number): Promise<number> => { return a }",
            "let",
            "Write a function, like function number add(number a) { … }.",
            "«add»(1)",
        ),
        (
            "«const» first = l => l",
            "const",
            "Write a function, like function … first(… l) { … }.",
            "«first»(1)",
        ),
        (
            "«const» id = ({ id, title }: Todo) => id",
            "const",
            "Write a function, like function … id(Todo todo) { … }.",
            "«id»(1)",
        ),
        (
            "«const» keep = <T>(a: T): T => a",
            "const",
            "Write a function, like function T keep<T>(T a) { … }.",
            "«keep»(1)",
        ),
        (
            "«const» add = function (a: number) { return a }",
            "const",
            "Write a function, like function number add(number a) { … }.",
            "«add»(1)",
        ),
    ];
    let todo = "record Todo { number id; string title }\n";
    for text in [
        "§\nfunction void f() { log.info(¤, «wrong1») }\n",
        "function void f() {\n  §\n  log.info(¤, «wrong1»)\n}\n",
    ] {
        assert_adds_no_second_error("lib/a.lr", &format!("{todo}{text}"), &table);
    }
}

#[test]
fn state_and_the_other_calls_of_react_are_declared_with_their_setters() {
    let table: [FromElsewhere; 9] = [
        (
            "const [count, setCount]",
            "«useState»(0)",
            Some("Write `mut number count = 0`, and `count = …` for `setCount(…)`."),
            "«setCount»(«count» + 1)",
        ),
        (
            "const [count, setCount]",
            "«React.useState»<number>(0)",
            Some("Write `mut number count = 0`, and `count = …` for `setCount(…)`."),
            "«setCount»((number c) => c + «count»)",
        ),
        (
            "const timer",
            "«useRef»(0)",
            Some("Write `mut number timer = 0`, and `timer` for `timer.current`."),
            "log.info(«timer».current)",
        ),
        (
            "const box",
            "«useRef»(null)",
            None,
            "«box».current?.focus()",
        ),
        (
            "const box",
            "«useRef»<«HTMLDivElement»>(null)",
            Some("Write `ref dom.HTMLDivElement box`, and `box` for `box.current`."),
            "log.info(«box».current)",
        ),
        (
            "const twice",
            "«useMemo»<number>(() => n, [n])",
            Some("Write `derived number twice = n`."),
            "log.info(«twice»)",
        ),
        (
            "const save",
            "«useCallback»((a: number) => { log.info(a, n) }, [n])",
            None,
            "«save»(1)",
        ),
        (
            "const theme",
            "«useContext»(ThemeContext)",
            None,
            "log.info(«theme»)",
        ),
        (
            "const { items, add }",
            "«useContext»(CartContext)",
            None,
            "«add»(«items»)",
        ),
    ];
    assert_the_functions_name_is_the_error(
        COMPONENT,
        "component A(number n) {\n  §\n  <button on:click=@{() => { ¤ }} title=@{«wrong1»}>@{n}</button>\n}\n",
        &table,
    );
}

#[test]
fn a_context_is_declared_for_the_components_below_it() {
    assert_errors(
        &[(
            COMPONENT,
            concat!(
                "const ThemeContext = «createContext»(\"light\")\n",
                "component A() {\n",
                "  const theme = «useContext»(ThemeContext)\n",
                "  <ThemeContext><p>@{theme} @{ThemeContext.name} @{«wrong1»}</p></ThemeContext>\n",
                "}\n",
            ),
        )],
        &[
            not_laros("createContext"),
            not_laros("useContext"),
            unknown("wrong1", None),
        ],
    );
    assert_undeclared(&[(
        COMPONENT,
        "component A() { <«ThemeContext»><p>@{«ThemeContext».name}</p></ThemeContext> }\n",
    )]);
}

#[test]
fn a_required_module_and_the_names_out_of_it_are_declared() {
    let table: [FromElsewhere; 5] = [
        (
            "const fs",
            "«require»(\"fs\")",
            Some("Write `import * as fs from \"node:fs\"` at the top of the file."),
            "«fs».readFileSync(\"a\")",
        ),
        (
            "var chart",
            "«require»(\"chart.js\")",
            Some("Write `import chart from \"chart.js\"` at the top of the file."),
            "«chart»(1)",
        ),
        (
            "const app",
            "«require»(\"express\")()",
            None,
            "«app».listen(1)",
        ),
        (
            "const read",
            "«require»(\"fs\").readFileSync",
            None,
            "«read»(\"a\")",
        ),
        (
            "const { join, resolve: full }",
            "«require»('path')",
            Some(NAMES_OF_PATH),
            "«join»(«full»(\"a\"), \"b\")",
        ),
    ];
    let in_a_function = "function void f() {\n  §\n  log.info(¤, «wrong1»)\n}\n";
    assert_the_functions_name_is_the_error(SERVER, in_a_function, &table);
    let of_a_file = "§\nfunction void f() { log.info(¤, «wrong1») }\n";
    let (names_of_path, others) = table.split_last().expect("a row");
    assert_the_functions_name_is_the_error(SERVER, of_a_file, others);
    // A file's constant takes nothing apart, so the names stand for the whole line there.
    let (.., used) = *names_of_path;
    assert_adds_no_second_error(
        SERVER,
        of_a_file,
        &[(
            "«const» { join, resolve: full } = require('path')",
            "const",
            NAMES_OF_PATH,
            used,
        )],
    );
}

/// What the error of `const { join, resolve: full } = require('path')` says at the `const`.
const NAMES_OF_PATH: &str =
    "Write `import { join, resolve as full } from \"node:path\"` at the top of the file.";

/// "Write two imports" is one error, and "every name counts as declared" (Language specification →
/// Modules → Imports, rule 2): the first name, `* as All`, and each in the braces under its own name.
#[test]
fn the_names_of_two_imports_in_one_are_declared() {
    let two_imports = |names: &str, second: &str| {
        error(S181 {
            first: format!("import {names} from \"preact/compat\""),
            second,
        })
        .rewritten_with(
            " from \"preact/compat\"",
            &format!("{names} from \"preact/compat\"\n{second}"),
        )
    };
    for (written, second, used) in [
        (
            "import «React, { cloneElement }» from \"preact/compat\"",
            "import { cloneElement } from \"preact/compat\"",
            "«React».version, «cloneElement»(1)",
        ),
        (
            "import «React, { cloneElement, createRef as makeBox }» from \"preact/compat\"",
            "import { cloneElement, createRef as makeBox } from \"preact/compat\"",
            "«React».version, «cloneElement»(1), «makeBox»(1)",
        ),
        (
            "import «React, * as All» from \"preact/compat\"",
            "import * as All from \"preact/compat\"",
            "«React».version, «All».version",
        ),
    ] {
        assert_declares(
            (
                "lib/a.lr",
                "§\nfunction void f() { log.info(¤, «wrong1») }\n",
            ),
            (written, ""),
            used,
            &[two_imports("React", second), unknown_or_text("wrong1")],
        );
    }
    // The name that `as` replaces isn't one of them.
    let renamed = concat!(
        "import «React, { createRef as makeBox }» from \"preact/compat\"\n",
        "function void f() { «createRef»(React.version, makeBox) }\n",
    );
    assert_errors(
        &[("lib/a.lr", renamed)],
        &[
            two_imports(
                "React",
                "import { createRef as makeBox } from \"preact/compat\"",
            ),
            unknown_function("createRef"),
        ],
    );
}

#[test]
fn each_name_of_several_declarations_in_one_is_declared() {
    let table: [Row; 5] = [
        (
            "«let a = 1, b = 2»",
            "let",
            "Write a declaration for each: `mut number a = 1` and `mut number b = 2`.",
            "«a» + «b»",
        ),
        (
            "«const a = \"x\", b = g(), c = true»",
            "const",
            "Write a declaration for each: `string a = \"x\"`, `… b = …` and `boolean c = true`.",
            "«a», «b», «c»",
        ),
        (
            "«let a, b»",
            "let",
            "Write a declaration for each: `mut … a = …` and `mut … b = …`.",
            "«a», «b»",
        ),
        // The second value reads the name before it.
        (
            "«var a = 1, b = a»",
            "var",
            "Write a declaration for each: `mut number a = 1` and `mut … b = a`.",
            "«a», «b»",
        ),
        (
            "«const a = (x: number) => x, b = a(1)»",
            "const",
            "Write a declaration for each: `function number a(number x) { … }` and `… b = …`.",
            "«a»(«b»)",
        ),
    ];
    assert_adds_no_second_error(
        "lib/a.lr",
        "function void f() {\n  §\n  log.info(¤, «wrong1»)\n}\nfunction number g() { return 1 }\n",
        &table,
    );
}

/// Several names behind one type are one error over the whole declaration, `int` adds none, and what's exported
/// under each name is there for the other file.
#[test]
fn each_name_behind_one_type_is_declared() {
    let one_for_each = |fix: Arg| error(S182 { fix });
    for (written, fix) in [
        (
            "«int a = 1, b = 2»",
            NoteId::WriteEachDeclaration.with(["number a = 1", "number b = 2"]),
        ),
        (
            "«mut number a = 1, b = 2»",
            NoteId::WriteEachDeclaration.with(["mut number a = 1", "mut number b = 2"]),
        ),
        (
            "«String a, b = \"x\"»",
            NoteId::WriteEachDeclaration.with(["string a = \"\"", "string b = \"x\""]),
        ),
    ] {
        assert_declares(
            (
                "lib/a.lr",
                "function void f() {\n  §\n  log.info(¤, «wrong1»)\n}\n",
            ),
            (written, ""),
            "«a», «b»",
            &[one_for_each(fix), unknown_or_text("wrong1")],
        );
    }
    assert_errors(
        &[
            ("lib/a.lr", "«int a = 1, b = 2»\n"),
            (
                "lib/b.lr",
                "import { a, b } from \"./a\"\nfunction void f() { log.info(a, b, «wrong1») }\n",
            ),
        ],
        &[
            one_for_each(NoteId::WriteEachDeclaration.with(["number a = 1", "number b = 2"])),
            unknown_or_text("wrong1"),
        ],
    );
}

/// JavaScript exports every name behind the word, and so does a server file.
#[test]
fn each_name_of_several_exported_in_one_can_be_imported() {
    assert_errors(
        &[
            ("lib/a.server.lr", "export «const a = 1, b = 2»\n"),
            (
                "lib/b.server.lr",
                "import { a, b } from \"./a.server\"\nfunction void f() { log.info(a, b, «wrong1») }\n",
            ),
        ],
        &[
            no_word(
                "const",
                "Write a declaration for each: `export number a = 1` and `export number b = 2`.",
            ),
            unknown_or_text("wrong1"),
        ],
    );
}
