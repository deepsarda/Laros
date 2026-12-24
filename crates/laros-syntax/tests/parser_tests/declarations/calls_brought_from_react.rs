//! "Where a call of one is the value of a `const`, a `let` or a `var`, both together are one error,
//! whose advice is the Laros form" (API reference → 3.10 JavaScript globals and what replaces them,
//! under the names people bring along from React). Where the code tells that form, the error is at
//! the word. Where it doesn't, it's at the name of the function, with what there is in Laros.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// `useState` with each kind of start value: what's written after the word, and the declaration.
/// `…` stands where the code doesn't tell. The names are `a` and `setA`.
const STATE: [(&str, &str); 17] = [
    ("useState(0)", "mut number a = 0"),
    ("useState(-1)", "mut number a = -1"),
    ("useState(1.5)", "mut number a = 1.5"),
    ("useState('')", "mut string a = \"\""),
    ("useState([])", "mut List<…> a = []"),
    ("useState(null)", "mut …? a = null"),
    ("useState()", "mut …? a = null"),
    ("useState(start)", "mut … a = start"),
    ("useState<string>(\"\")", "mut string a = \"\""),
    ("useState<Todo>()", "mut Todo? a = null"),
    (
        "useState<string | undefined>(undefined)",
        "mut string? a = null",
    ),
    ("useState<any>(null)", "mut …? a = null"),
    ("useState<any[]>([])", "mut List<…> a = []"),
    // The value tells the type that `any` leaves open.
    ("useState<any>(0)", "mut number a = 0"),
    ("useState<any>('b')", "mut string a = \"b\""),
    ("useState<any[]>([1])", "mut List<number> a = …"),
    ("useState<React.ReactNode>(null)", "mut Markup? a = null"),
];

/// Any other call whose Laros form the code tells: what's written after `a =`, and the advice.
const TOLD: [(&str, &str); 19] = [
    (
        "useRef(0)",
        "Write `mut number a = 0`, and `a` for `a.current`.",
    ),
    (
        "useRef(\"b\")",
        "Write `mut string a = \"b\"`, and `a` for `a.current`.",
    ),
    (
        "useRef<number>(0)",
        "Write `mut number a = 0`, and `a` for `a.current`.",
    ),
    (
        "useRef<HTMLDivElement>(null)",
        "Write `ref dom.HTMLDivElement a`, and `a` for `a.current`.",
    ),
    (
        "useRef<HTMLInputElement | null>(null)",
        "Write `ref dom.HTMLInputElement a`, and `a` for `a.current`.",
    ),
    (
        "React.useRef<HTMLDivElement>(null)",
        "Write `ref dom.HTMLDivElement a`, and `a` for `a.current`.",
    ),
    ("useMemo(() => b * 2, [b])", "Write `derived … a = …`."),
    ("useMemo(() => b + c, [b, c])", "Write `derived … a = …`."),
    (
        "useMemo<number>(() => b, [b])",
        "Write `derived number a = b`.",
    ),
    ("useMemo<any>(() => 1, [])", "Write `derived number a = 1`."),
    (
        "useRef<any>(0)",
        "Write `mut number a = 0`, and `a` for `a.current`.",
    ),
    (
        "useMemo(() => { return 1 }, [])",
        "Write `derived number a = …`.",
    ),
    (
        "React.useMemo(() => b.length, [b])",
        "Write `derived … a = …`.",
    ),
    (
        "createContext(\"light\")",
        "Write a `store`, like store A { … }.",
    ),
    (
        "createContext<Theme | null>(null)",
        "Write a `store`, like store A { … }.",
    ),
    (
        "React.createContext()",
        "Write a `store`, like store A { … }.",
    ),
    // What the advice leaves out has no errors of its own, such as these quotes.
    (
        "createContext('light')",
        "Write a `store`, like store A { … }.",
    ),
    (
        "createContext({ mode: 'light', sizes: ['s', 'm'] })",
        "Write a `store`, like store A { … }.",
    ),
    (
        "createContext<Theme>({ mode: 'light' })",
        "Write a `store`, like store A { … }.",
    ),
];

/// A call whose Laros form the code doesn't tell: its function's name, and the advice there.
const NOT_TOLD: [(&str, &str, &str); 7] = [
    (
        "useRef(null)",
        "useRef",
        "Use `ref` for an element, or `mut` for a value.",
    ),
    (
        "useRef<any>(null)",
        "useRef",
        "Use `ref` for an element, or `mut` for a value.",
    ),
    (
        "useRef()",
        "useRef",
        "Use `ref` for an element, or `mut` for a value.",
    ),
    (
        "React.useRef(null)",
        "useRef",
        "Use `ref` for an element, or `mut` for a value.",
    ),
    (
        "useContext(ThemeContext)",
        "useContext",
        "Read it from a `store`, with `uses Theme` in the header.",
    ),
    (
        "useContext(Cart)",
        "useContext",
        "Read it from a `store`, with `uses Cart` in the header.",
    ),
    (
        "React.useContext(CartContext)",
        "useContext",
        "Read it from a `store`, with `uses Cart` in the header.",
    ),
];

/// `useCallback` is "nothing: write the function by itself": its header, and the function's.
const CALLBACKS: [(&str, &str, &str); 4] = [
    ("useCallback(() =>", " g(), [])", "… a()"),
    (
        "useCallback((x: number) =>",
        " { g(x) }, [])",
        "void a(number x)",
    ),
    ("useCallback(async () =>", " { g() }, [b, c])", "void a()"),
    (
        "React.useCallback((x: string) =>",
        " { return x }, [])",
        "string a(string x)",
    ),
];

const WORDS: [&str; 3] = ["const", "let", "var"];

/// Where a value is declared. State and `ref` stand in a component, and the calls that make
/// something for the whole file at its top level.
const PLACES: [(Entry, &str); 6] = [
    (Entry::File, "number n = 1\n§\nrecord R { string s }\n"),
    (
        Entry::File,
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
    ),
    (Entry::File, "function void f() {\n  §\n  g()\n}\n"),
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "§;\ny = 2\n"),
    (Entry::Body, "f(() => {\n  §\n  g()\n})\n"),
];

/// The error at the word that starts at `start`.
pub(super) fn no_word(start: usize, word: &str, fix: &str) -> Diag {
    let message = format!("Laros has no `{word}`");
    diag(Code::S156, start..start + word.len(), word, &message, fix)
}

/// Asserts that `written` after each word and in each place is the one error `expected` gives, from
/// where it starts, its word and its row, and that what's around it reads as around a declaration
/// of Laros.
#[track_caller]
pub(super) fn assert_one_error(written: &[String], expected: impl Fn(usize, &str, usize) -> Diag) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in WORDS {
            for (row, written) in written.iter().enumerate() {
                let text = format!("{word} {written}");
                wrong.extend(differs(place, &text, "number a = 1", |start| {
                    expected(start, word, row)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * WORDS.len() * written.len());
}

/// "`mut number count = 0`, and `count = …` where the program calls `setCount(…)`".
#[test]
fn state_is_a_mut_of_the_type_that_its_start_or_its_type_argument_tells() {
    let written = STATE.map(|(call, _)| format!("[a, setA] = {call}"));
    assert_one_error(&written, |start, word, row| {
        let fix = format!("Write `{}`, and `a = …` for `setA(…)`.", STATE[row].1);
        no_word(start, word, &fix)
    });
}

/// Without a setter's name there's no call of it to write in another way.
#[test]
fn state_with_no_setter_is_the_mut_alone() {
    let written = ["[a] = useState(0)", "a = useState(0)"].map(str::to_owned);
    assert_one_error(&written, |start, word, _| {
        no_word(start, word, "Write `mut number a = 0`.")
    });
}

#[test]
fn a_call_whose_form_in_laros_the_code_tells_is_one_error_at_the_word() {
    let written = TOLD.map(|(call, _)| format!("a = {call}"));
    assert_one_error(&written, |start, word, row| {
        no_word(start, word, TOLD[row].1)
    });
}

#[test]
fn a_call_whose_form_the_code_does_not_tell_is_one_error_at_the_functions_name() {
    let written = NOT_TOLD.map(|(call, _, _)| format!("a = {call}"));
    assert_one_error(&written, |start, word, row| {
        let (call, name, fix) = NOT_TOLD[row];
        let before = call.find(name).expect("the function's name");
        no_word(start + format!("{word} a = ").len() + before, name, fix)
    });
}

#[test]
fn a_callback_is_a_function_by_itself() {
    let written = CALLBACKS.map(|(header, rest, _)| format!("a = {header}{rest}"));
    assert_one_error(&written, |start, word, row| {
        let (header, _, like) = CALLBACKS[row];
        let header = format!("{word} a = {header}");
        diag(
            Code::S156,
            start..start + header.len(),
            &header,
            &format!("Laros has no `{word}`"),
            &format!("Write a function, like function {like} {{ … }}."),
        )
    });
}

/// `const count = …` is an error in any case, so the advice goes by the name of the function alone,
/// wherever that comes from: React, a file of the project's own, or this file.
#[test]
fn the_advice_goes_by_the_name_alone() {
    for before in [
        "import React from \"react\"\nimport { useRef, useState } from \"react\"\n",
        "import { useRef, useState } from \"./mine\"\n",
        "function number useRef(number? a) { return 1 }\nfunction number useState(number a) { return a }\n",
        "",
    ] {
        let body = concat!(
            "component A() {\n",
            "  const [count, setCount] = useState(0)\n",
            "  const box = useRef(null)\n",
            "  <p>a</p>\n",
            "}\n",
        );
        let start = |needle| before.len() + at(body, needle, 0).start;
        let state = "Write `mut number count = 0`, and `count = …` for `setCount(…)`.";
        let element = "Use `ref` for an element, or `mut` for a value.";
        assert_eq!(
            check(Entry::File, &format!("{before}{body}")).diags,
            [
                no_word(start("const"), "const", state),
                no_word(start("useRef"), "useRef", element),
            ],
            "{before}"
        );
    }
}

#[test]
fn the_trees_of_calls_brought_from_react() {
    let input = concat!(
        "const ThemeContext = createContext(\"light\")\n",
        "component A() {\n",
        "  const [count, setCount] = useState<number>(0)\n",
        "  const box = useRef<HTMLDivElement>(null)\n",
        "  const total = useMemo(() => count * 2, [count])\n",
        "  const save = useCallback(() => { g(count) }, [count])\n",
        "  const theme = useContext(ThemeContext)\n",
        "  <button on:click=@{save}>@{total}</button>\n",
        "}\n",
        "number n = 1\n",
    );
    let word = |nth, fix: &str| no_word(at(input, "const ", nth).start, "const", fix);
    let save = "const save = useCallback(() =>";
    assert_parse(
        "calls_brought_from_react",
        Entry::File,
        input,
        &[
            word(0, "Write a `store`, like store Theme { … }."),
            word(
                1,
                "Write `mut number count = 0`, and `count = …` for `setCount(…)`.",
            ),
            word(
                2,
                "Write `ref dom.HTMLDivElement box`, and `box` for `box.current`.",
            ),
            word(3, "Write `derived … total = …`."),
            diag(
                Code::S156,
                at(input, save, 0),
                save,
                "Laros has no `const`",
                "Write a function, like function void save() { … }.",
            ),
            no_word(
                at(input, "useContext", 0).start,
                "useContext",
                "Read it from a `store`, with `uses Theme` in the header.",
            ),
        ],
    );
}
