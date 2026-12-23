//! A function with an arrow, a call of React's and a `require` are one error each, and what they
//! name counts as declared: "one mistake gives one message" (Compiler → 12. Diagnostics → What
//! stops a flood of follow-on errors). So every use below, the calls of a setter and the reads of
//! `.current` too, adds none, and a name that nothing declares is reported as ever.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown};

const COMPONENT: &str = "components/a.component.lr";
const SERVER: &str = "lib/a.server.lr";

fn no_word(word: &str, fix: &str) -> Expected {
    error(Code::S156, &format!("Laros has no `{word}`"), fix)
}

/// What's written with `«…»` around the error's place, the word it names, its advice, and a use of
/// what it declares.
type Row = (&'static str, &'static str, &'static str, &'static str);

/// Asserts that each row of `table`, in the `§` of `text` with its use in the `¤`, is its one error
/// beside the one for the name that isn't there.
#[track_caller]
fn assert_adds_no_second_error(path: &str, text: &str, table: &[Row]) {
    for (written, word, fix, used) in table {
        let file = text.replace('§', written).replace('¤', used);
        println!("{file}");
        assert_errors(
            &[(path, &file)],
            &[no_word(word, fix), unknown("wrong1", None)],
        );
    }
}

#[test]
fn a_function_with_an_arrow_is_declared_with_its_parameters() {
    let table: [Row; 6] = [
        (
            "«const add = (a: number, b: number) =>» a + b",
            "const",
            "Write a function, like function number add(number a, number b) { … }.",
            "add(1, 2)",
        ),
        (
            "«let add = async (a: number): Promise<number> =>» { return a }",
            "let",
            "Write a function, like function number add(number a) { … }.",
            "add(1)",
        ),
        (
            "«const first = l =>» l",
            "const",
            "Write a function, like function … first(… l) { … }.",
            "first(1)",
        ),
        (
            "«const id = ({ id, title }: Todo) =>» id",
            "const",
            "Write a function, like function … id(Todo todo) { … }.",
            "id(1)",
        ),
        (
            "«const same = <T>(a: T): T =>» a",
            "const",
            "Write a function, like function T same<T>(T a) { … }.",
            "same(1)",
        ),
        (
            "«const add = function (a: number)» { return a }",
            "const",
            "Write a function, like function number add(number a) { … }.",
            "add(1)",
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
    let table: [Row; 9] = [
        (
            "«const» [count, setCount] = useState(0)",
            "const",
            "Write `mut number count = 0`, and `count = …` for `setCount(…)`.",
            "setCount(count + 1)",
        ),
        (
            "«const» [count, setCount] = React.useState<number>(0)",
            "const",
            "Write `mut number count = 0`, and `count = …` for `setCount(…)`.",
            "setCount((number c) => c + count)",
        ),
        (
            "«const» timer = useRef(0)",
            "const",
            "Write `mut number timer = 0`, and `timer` for `timer.current`.",
            "log.info(timer.current)",
        ),
        (
            "const box = «useRef»(null)",
            "useRef",
            "Use `ref` for an element, or `mut` for a value.",
            "box.current?.focus()",
        ),
        (
            "«const» box = useRef<HTMLDivElement>(null)",
            "const",
            "Write `ref dom.HTMLDivElement box`, and `box` for `box.current`.",
            "log.info(box.current)",
        ),
        (
            "«const» twice = useMemo<number>(() => n, [n])",
            "const",
            "Write `derived number twice = n`.",
            "log.info(twice)",
        ),
        (
            "«const save = useCallback((a: number) =>» { log.info(a, n) }, [n])",
            "const",
            "Write a function, like function void save(number a) { … }.",
            "save(1)",
        ),
        (
            "const theme = «useContext»(ThemeContext)",
            "useContext",
            "Read it from a `store`, with `uses Theme` in the header.",
            "log.info(theme)",
        ),
        (
            "const { items, add } = «useContext»(CartContext)",
            "useContext",
            "Read it from a `store`, with `uses Cart` in the header.",
            "add(items)",
        ),
    ];
    assert_adds_no_second_error(
        COMPONENT,
        "component A(number n) {\n  §\n  <button on:click=@{() => { ¤ }}>@{n} @{«wrong1»}</button>\n}\n",
        &table,
    );
}

#[test]
fn a_context_is_declared_for_the_components_below_it() {
    assert_errors(
        &[(
            COMPONENT,
            "«const» ThemeContext = createContext(\"light\")\ncomponent A() {\n  const theme = «useContext»(ThemeContext)\n  <p>@{theme} @{«wrong1»}</p>\n}\n",
        )],
        &[
            no_word("const", "Write a `store`, like store Theme { … }."),
            no_word(
                "useContext",
                "Read it from a `store`, with `uses Theme` in the header.",
            ),
            unknown("wrong1", None),
        ],
    );
}

#[test]
fn a_required_module_and_the_names_out_of_it_are_declared() {
    let table: [Row; 5] = [
        (
            "«const» fs = require(\"fs\")",
            "const",
            "Write `import * as fs from \"node:fs\"` at the top of the file.",
            "fs.readFileSync(\"a\")",
        ),
        (
            "«const» { join, resolve: full } = require('path')",
            "const",
            "Write `import { join, resolve as full } from \"node:path\"` at the top of the file.",
            "join(full(\"a\"), \"b\")",
        ),
        (
            "«var» chart = require(\"chart.js\")",
            "var",
            "Write `import chart from \"chart.js\"` at the top of the file.",
            "chart(1)",
        ),
        (
            "const app = «require»(\"express\")()",
            "require",
            "Use an `import` at the top of the file.",
            "app.listen(1)",
        ),
        (
            "const read = «require»(\"fs\").readFileSync",
            "require",
            "Use an `import` at the top of the file.",
            "read(\"a\")",
        ),
    ];
    for text in [
        "§\nfunction void f() { log.info(¤, «wrong1») }\n",
        "function void f() {\n  §\n  log.info(¤, «wrong1»)\n}\n",
    ] {
        assert_adds_no_second_error(SERVER, text, &table);
    }
}
