//! What a function with an arrow, a call of React's or a `require` names counts as declared: "one
//! mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
//! So every use below, the calls of a setter and the reads of `.current` too, adds no error, and a name
//! that nothing declares is reported as ever.
//!
//! "Where a call of one is the value of a `const`, a `let` or a `var`, the line's error is the one about
//! the name" (API reference → 3.10 JavaScript globals and what replaces them). With the value on the next
//! line, the declaration has an error of its own on its line.

use laros_diagnostics::{
    messages::{S108, S181, S196},
    words::Place,
};

use crate::{
    assert_declares, assert_errors, assert_undeclared, error, no_foreign_type, not_laros, of_word,
    unknown, unknown_function, unknown_or_text,
};

const COMPONENT: &str = "components/a.component.lr";
const SERVER: &str = "lib/a.server.lr";

/// A declaration whose value a function from elsewhere gives: its word and its names, the value with
/// `«…»` around the function's name and around a type that isn't Laros's, and a use of what it declares with
/// `«…»` around each name.
type FromElsewhere = (&'static str, &'static str, &'static str);

/// Asserts that each row of `table`, in the `§` of `text` with its use in the `¤`, has the error about the
/// function's name, and that the names it uses are known by it alone: on one line, and with the value on the
/// next one.
#[track_caller]
fn assert_the_functions_name_is_the_error(path: &str, text: &str, table: &[FromElsewhere]) {
    for (declared, value, used) in table {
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
        let (marked, of_the_line) = match names.as_bytes()[0] {
            b'{' => (format!("{word} «{names}»"), error(S108::Braces {})),
            b'[' => (format!("{word} «{names}»"), error(S108::SquareBrackets {})),
            _ => (format!("«{word}» {names}"), of_word(word, Place::Statement)),
        };
        expected.insert(0, of_the_line);
        let two_lines = format!("{marked} =\n    {value}");
        assert_declares((path, text), (&two_lines, ""), used, &expected);
    }
}

#[test]
fn a_function_kept_in_a_variable_is_declared_with_its_parameters() {
    let rows = [
        (
            "«const» add = (a: number, b: number) => a + b",
            "«add»(1, 2)",
        ),
        (
            "«let» add = async (a: number): Promise<number> => { return a }",
            "«add»(1)",
        ),
        ("«const» first = l => l", "«first»(1)"),
        ("«const» id = ({ id, title }: Todo) => id", "«id»(1)"),
        ("«const» keep = <T>(a: T): T => a", "«keep»(1)"),
        (
            "«const» add = function (a: number) { return a }",
            "«add»(1)",
        ),
    ];
    let todo = "record Todo { number id; string title }\n";
    for text in [
        "§\nfunction void f() { log.info(¤, «wrong1») }\n",
        "function void f() {\n  §\n  log.info(¤, «wrong1»)\n}\n",
    ] {
        for (written, used) in rows {
            let expected = [
                error(S196::FunctionInAVariable {}),
                unknown_or_text("wrong1"),
            ];
            let text = format!("{todo}{text}");
            assert_declares(("lib/a.lr", &text), (written, ""), used, &expected);
        }
    }
}

#[test]
fn state_and_the_other_calls_of_react_are_declared_with_their_setters() {
    let table: [FromElsewhere; 9] = [
        (
            "const [count, setCount]",
            "«useState»(0)",
            "«setCount»(«count» + 1)",
        ),
        (
            "const [count, setCount]",
            "«React.useState»<number>(0)",
            "«setCount»((number c) => c + «count»)",
        ),
        ("const timer", "«useRef»(0)", "log.info(«timer».current)"),
        ("const box", "«useRef»(null)", "«box».current?.focus()"),
        (
            "const box",
            "«useRef»<«HTMLDivElement»>(null)",
            "log.info(«box».current)",
        ),
        (
            "const twice",
            "«useMemo»<number>(() => n, [n])",
            "log.info(«twice»)",
        ),
        (
            "const save",
            "«useCallback»((a: number) => { log.info(a, n) }, [n])",
            "«save»(1)",
        ),
        (
            "const theme",
            "«useContext»(ThemeContext)",
            "log.info(«theme»)",
        ),
        (
            "const { items, add }",
            "«useContext»(CartContext)",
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
    let table: [FromElsewhere; 4] = [
        ("const fs", "«require»(\"fs\")", "«fs».readFileSync(\"a\")"),
        ("var chart", "«require»(\"chart.js\")", "«chart»(1)"),
        ("const app", "«require»(\"express\")()", "«app».listen(1)"),
        (
            "const read",
            "«require»(\"fs\").readFileSync",
            "«read»(\"a\")",
        ),
    ];
    let in_a_function = "function void f() {\n  §\n  log.info(¤, «wrong1»)\n}\n";
    let in_the_file = "§\nfunction void f() { log.info(¤, «wrong1») }\n";
    for text in [in_a_function, in_the_file] {
        assert_the_functions_name_is_the_error(SERVER, text, &table);
    }
    let names = "const { join, resolve: full }";
    let used = "«join»(«full»(\"a\"), \"b\")";
    let out_of_it = [(names, "«require»(\"path\")", used)];
    assert_the_functions_name_is_the_error(SERVER, in_a_function, &out_of_it);
    // A file's own value that's taken apart isn't looked up: the braces are its one error.
    assert_declares(
        (SERVER, in_the_file),
        ("const «{ join, resolve: full }» = require(\"path\")", ""),
        used,
        &[error(S108::Braces {}), unknown_or_text("wrong1")],
    );
}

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
