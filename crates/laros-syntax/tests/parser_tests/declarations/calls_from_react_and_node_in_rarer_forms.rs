//! The forms of React's and Node's calls beside the everyday ones: a reducer, a lambda for the
//! starting value, `null!`, a path with its `.js`. Each is one error whose advice is the Laros form
//! (API reference → 3.10 JavaScript globals and what replaces them, under the names people bring
//! along from React). What the code doesn't tell is `…` there, and where it doesn't tell the form at
//! all, the error is at the function's name, with what there is in Laros.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S006, S156},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, at, check, diag};

/// What's written after the `const`, and the Laros form.
fn told() -> [(&'static str, Arg); 24] {
    [
        // "`mut number state = 0`, and `state = reducer(state, …)` for `dispatch(…)`".
        (
            "[n, go] = useReducer(count, 0)",
            NoteId::WriteItAndItsUses.with(["mut number n = 0", "n = count(n, …)", "go(…)"]),
        ),
        (
            "[n, go] = React.useReducer(count, 0,)",
            NoteId::WriteItAndItsUses.with(["mut number n = 0", "n = count(n, …)", "go(…)"]),
        ),
        (
            "[n, go] = useReducer((number a, number b) => a + b, 0)",
            NoteId::WriteItAndItsUses.with(["mut number n = 0", "n = …", "go(…)"]),
        ),
        // `start` makes the value out of the `0`.
        (
            "[n, go] = useReducer(count, 0, start)",
            NoteId::WriteItAndItsUses.with(["mut … n = …", "n = count(n, …)", "go(…)"]),
        ),
        (
            "[a, setA,] = useState(0)",
            NoteId::WriteItAndItsUses.with(["mut number a = 0", "a = …", "setA(…)"]),
        ),
        (
            "[a, setA] = useState(null!)",
            NoteId::WriteItAndItsUses.with(["mut …? a = null", "a = …", "setA(…)"]),
        ),
        // React calls it once, for the starting value.
        (
            "[a, setA] = useState(() => 1)",
            NoteId::WriteItAndItsUses.with(["mut number a = 1", "a = …", "setA(…)"]),
        ),
        (
            "[a, setA] = useState(() => { return 1 })",
            NoteId::WriteItAndItsUses.with(["mut … a = …", "a = …", "setA(…)"]),
        ),
        (
            "[a, setA] = useState<any>([])",
            NoteId::WriteItAndItsUses.with(["mut List<…> a = []", "a = …", "setA(…)"]),
        ),
        (
            "a = useRef<string | null>(null)",
            NoteId::WriteItAndItsUses.with(["mut string? a = null", "a", "a.current"]),
        ),
        // An element is missing until the page has it, however that's written.
        (
            "a = useRef<HTMLDivElement | undefined>(undefined)",
            NoteId::WriteItAndItsUses.with(["ref dom.HTMLDivElement a", "a", "a.current"]),
        ),
        // A `ref` holds an element and nothing else.
        (
            "a = useRef<HTMLDivElement | Chart>(null)",
            NoteId::WriteItAndItsUses.with(["mut …? a = null", "a", "a.current"]),
        ),
        (
            "a = useRef('x')",
            NoteId::WriteItAndItsUses.with(["mut string a = \"x\"", "a", "a.current"]),
        ),
        (
            "a = useMemo<number>(() => { return f() }, [])",
            NoteId::WriteType.with(["derived number a = …"]),
        ),
        (
            "a: number = useMemo(() => f(), [])",
            NoteId::WriteType.with(["derived number a = …"]),
        ),
        // What makes it run again has no place in Laros's form.
        (
            "a = useMemo(() => 1, ['x'])",
            NoteId::WriteType.with(["derived number a = 1"]),
        ),
        (
            "ThemeContext = createContext('light')",
            NoteId::WriteOneLike
                .with([Arg::from(NoteId::UseAStore), Arg::from("store Theme { … }")]),
        ),
        (
            "Context = createContext(0)",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::UseAStore),
                Arg::from("store Context { … }"),
            ]),
        ),
        // A file of code is named without its ending.
        (
            "a = require(\"./lib.js\")",
            NoteId::WriteAtTheTop.with(["import * as a from \"./lib\""]),
        ),
        (
            "a = require(\"../b/lib.mjs\")",
            NoteId::WriteAtTheTop.with(["import * as a from \"../b/lib\""]),
        ),
        (
            "a = require(\"zlib\")",
            NoteId::WriteAtTheTop.with(["import * as a from \"node:zlib\""]),
        ),
        (
            "a = require(\"@b/c\")",
            NoteId::WriteAtTheTop.with(["import a from \"@b/c\""]),
        ),
        (
            "{ a, } = require(\"x\")",
            NoteId::WriteAtTheTop.with(["import { a } from \"x\""]),
        ),
        (
            "{ a, b, c, d, e } = require(\"x\")",
            NoteId::WriteAtTheTop.with(["import { a, b, c, d, e } from \"x\""]),
        ),
    ]
}

/// What's written after the `const`, the function whose name has the error, and the advice.
fn not_told() -> [(&'static str, &'static str, Arg); 10] {
    [
        (
            "a = useRef(null!)",
            "useRef",
            NoteId::UseInstead.with([NoteId::UseRefOrMut]),
        ),
        // React gives a list of two, so these braces are a mistake of their own.
        (
            "{ a, setA } = useState(0)",
            "useState",
            NoteId::UseInstead.with([NoteId::UseMut]),
        ),
        (
            "a = useContext(b.Theme)",
            "useContext",
            NoteId::UseInstead.with([NoteId::UseAStore]),
        ),
        (
            "a = require(b)",
            "require",
            NoteId::UseInstead.with([NoteId::UseAnImport]),
        ),
        (
            "a = require(\"b\", 1)",
            "require",
            NoteId::UseInstead.with([NoteId::UseAnImport]),
        ),
        (
            "a = require(\"b c\")",
            "require",
            NoteId::UseInstead.with([NoteId::UseAnImport]),
        ),
        (
            "a = require(\"/b\")",
            "require",
            NoteId::UseInstead.with([NoteId::UseAnImport]),
        ),
        (
            "a = require(\"\")",
            "require",
            NoteId::UseInstead.with([NoteId::UseAnImport]),
        ),
        // JSON isn't imported as a module's names are.
        (
            "a = require(\"./b.json\")",
            "require",
            NoteId::UseInstead.with([NoteId::UseAnImport]),
        ),
        (
            "{} = require(\"b\")",
            "require",
            NoteId::UseInstead.with([NoteId::UseAnImport]),
        ),
    ]
}

const PLACES: [(Entry, &str); 3] = [
    (Entry::File, "number n = 1\n§\nrecord R { string s }\n"),
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "f(() => {\n  §;\n  g()\n})\n"),
];

fn no(start: usize, name: &str, fix: impl Into<Arg>) -> Diag {
    diag(S156 { word: name, fix }, start..start + name.len(), name)
}

#[test]
fn a_rarer_form_that_the_code_tells_is_one_error_that_writes_it() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, fix) in told() {
            let text = format!("const {written}");
            wrong.extend(differs(place, &text, "number a = 1", |start| {
                no(start, "const", fix.clone())
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * told().len());
}

#[test]
fn a_rarer_form_that_the_code_does_not_tell_is_one_error_at_the_functions_name() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, name, fix) in not_told() {
            let text = format!("const {written}");
            let before = text.find(name).expect("the function's name");
            wrong.extend(differs(place, &text, "number a = 1", |start| {
                no(start + before, name, fix.clone())
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * not_told().len());
}

/// The advice writes `…` for the call, so the string in it is still to be corrected, and is told on its own
/// line.
#[test]
fn a_mistake_in_a_value_that_the_advice_leaves_out_is_an_error_of_its_own() {
    let input = "const [a, setA] = useState(\n  f('x'))\ny = 2\n";
    let string = diag(
        S006 {
            found: "'x'",
            words: NoteId::SingleQuotes,
            right: "\"x\"",
        },
        at(input, "'x'", 0),
        "'x'",
    )
    .safe("\"x\"");
    let form = NoteId::WriteItAndItsUses.with(["mut … a = …", "a = …", "setA(…)"]);
    assert_eq!(
        check(Entry::Body, input).diags,
        [no(0, "const", form), string]
    );
}
