//! The forms of React's and Node's calls beside the everyday ones: a reducer, a lambda for the
//! starting value, `null!`, a path with its `.js`. Each is one error whose advice is the Laros form
//! (API reference → 3.10 JavaScript globals and what replaces them, under the names people bring
//! along from React). What the code doesn't tell is `…` there, and where it doesn't tell the form at
//! all, the error is at the function's name, with what there is in Laros.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, at, check, diag};

/// What's written after the `const`, and the Laros form.
const TOLD: [(&str, &str); 24] = [
    // "`mut number state = 0`, and `state = reducer(state, …)` for `dispatch(…)`".
    (
        "[n, go] = useReducer(count, 0)",
        "Write `mut number n = 0`, and `n = count(n, …)` for `go(…)`.",
    ),
    (
        "[n, go] = React.useReducer(count, 0,)",
        "Write `mut number n = 0`, and `n = count(n, …)` for `go(…)`.",
    ),
    (
        "[n, go] = useReducer((number a, number b) => a + b, 0)",
        "Write `mut number n = 0`, and `n = …` for `go(…)`.",
    ),
    // `start` makes the value out of the `0`.
    (
        "[n, go] = useReducer(count, 0, start)",
        "Write `mut … n = …`, and `n = count(n, …)` for `go(…)`.",
    ),
    (
        "[a, setA,] = useState(0)",
        "Write `mut number a = 0`, and `a = …` for `setA(…)`.",
    ),
    (
        "[a, setA] = useState(null!)",
        "Write `mut …? a = null`, and `a = …` for `setA(…)`.",
    ),
    // React calls it once, for the starting value.
    (
        "[a, setA] = useState(() => 1)",
        "Write `mut number a = 1`, and `a = …` for `setA(…)`.",
    ),
    (
        "[a, setA] = useState(() => { return 1 })",
        "Write `mut … a = …`, and `a = …` for `setA(…)`.",
    ),
    (
        "[a, setA] = useState<any>([])",
        "Write `mut List<…> a = []`, and `a = …` for `setA(…)`.",
    ),
    (
        "a = useRef<string | null>(null)",
        "Write `mut string? a = null`, and `a` for `a.current`.",
    ),
    // An element is missing until the page has it, however that's written.
    (
        "a = useRef<HTMLDivElement | undefined>(undefined)",
        "Write `ref dom.HTMLDivElement a`, and `a` for `a.current`.",
    ),
    // A `ref` holds an element and nothing else.
    (
        "a = useRef<HTMLDivElement | Chart>(null)",
        "Write `mut …? a = null`, and `a` for `a.current`.",
    ),
    (
        "a = useRef('x')",
        "Write `mut string a = \"x\"`, and `a` for `a.current`.",
    ),
    (
        "a = useMemo<number>(() => { return f() }, [])",
        "Write `derived number a = …`.",
    ),
    (
        "a: number = useMemo(() => f(), [])",
        "Write `derived number a = …`.",
    ),
    // What makes it run again has no place in Laros's form.
    (
        "a = useMemo(() => 1, ['x'])",
        "Write `derived number a = 1`.",
    ),
    (
        "ThemeContext = createContext('light')",
        "Write a `store`, like store Theme { … }.",
    ),
    (
        "Context = createContext(0)",
        "Write a `store`, like store Context { … }.",
    ),
    // A file of code is named without its ending.
    (
        "a = require(\"./lib.js\")",
        "Write `import * as a from \"./lib\"` at the top of the file.",
    ),
    (
        "a = require(\"../b/lib.mjs\")",
        "Write `import * as a from \"../b/lib\"` at the top of the file.",
    ),
    (
        "a = require(\"zlib\")",
        "Write `import * as a from \"node:zlib\"` at the top of the file.",
    ),
    (
        "a = require(\"@b/c\")",
        "Write `import a from \"@b/c\"` at the top of the file.",
    ),
    (
        "{ a, } = require(\"x\")",
        "Write `import { a } from \"x\"` at the top of the file.",
    ),
    (
        "{ a, b, c, d, e } = require(\"x\")",
        "Write `import { a, b, c, d, e } from \"x\"` at the top of the file.",
    ),
];

const USE_REF: &str = "Use `ref` for an element, or `mut` for a value.";
const USE_IMPORT: &str = "Use an `import` at the top of the file.";

/// What's written after the `const`, the function whose name has the error, and the advice.
const NOT_TOLD: [(&str, &str, &str); 10] = [
    ("a = useRef(null!)", "useRef", USE_REF),
    // React gives a list of two, so these braces are a mistake of their own.
    (
        "{ a, setA } = useState(0)",
        "useState",
        "Use `mut number count = 0` for a value that changes.",
    ),
    ("a = useContext(b.Theme)", "useContext", "Use a `store`."),
    ("a = require(b)", "require", USE_IMPORT),
    ("a = require(\"b\", 1)", "require", USE_IMPORT),
    ("a = require(\"b c\")", "require", USE_IMPORT),
    ("a = require(\"/b\")", "require", USE_IMPORT),
    ("a = require(\"\")", "require", USE_IMPORT),
    // JSON isn't imported as a module's names are.
    ("a = require(\"./b.json\")", "require", USE_IMPORT),
    ("{} = require(\"b\")", "require", USE_IMPORT),
];

const PLACES: [(Entry, &str); 3] = [
    (Entry::File, "number n = 1\n§\nrecord R { string s }\n"),
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "f(() => {\n  §;\n  g()\n})\n"),
];

fn no(start: usize, name: &str, fix: &str) -> Diag {
    diag(
        Code::S156,
        start..start + name.len(),
        name,
        &format!("Laros has no `{name}`"),
        fix,
    )
}

#[test]
fn a_rarer_form_that_the_code_tells_is_one_error_that_writes_it() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, fix) in TOLD {
            let text = format!("const {written}");
            wrong.extend(differs(place, &text, "number a = 1", |start| {
                no(start, "const", fix)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * TOLD.len());
}

#[test]
fn a_rarer_form_that_the_code_does_not_tell_is_one_error_at_the_functions_name() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, name, fix) in NOT_TOLD {
            let text = format!("const {written}");
            let before = text.find(name).expect("the function's name");
            wrong.extend(differs(place, &text, "number a = 1", |start| {
                no(start + before, name, fix)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * NOT_TOLD.len());
}

/// The advice writes `…` for the call, so the string in it is still to be corrected, and is told on its own
/// line.
#[test]
fn a_mistake_in_a_value_that_the_advice_leaves_out_is_an_error_of_its_own() {
    let input = "const [a, setA] = useState(\n  f('x'))\ny = 2\n";
    let string = diag(
        Code::S006,
        at(input, "'x'", 0),
        "'x'",
        "strings use double quotes, and 'x' uses single ones",
        "Write \"x\". laros fix writes it.",
    )
    .safe("\"x\"");
    let form = "Write `mut … a = …`, and `a = …` for `setA(…)`.";
    assert_eq!(
        check(Entry::Body, input).diags,
        [no(0, "const", form), string]
    );
}
