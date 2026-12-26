//! A type of the browser's or of React's in the brackets of another type: "a type's name from
//! another language gets Laros's own name for it", and the advice writes the whole type, wherever
//! one can stand (Language specification → Declarations → Scope). An `HTMLElement` is
//! `dom.HTMLElement` and a `ReactNode` is `Markup`, and each keeps the brackets it stands in: a `>`
//! too few is a type that doesn't compile.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S104, S108, S156, S179},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// A type as it's written, and in Laros. An event of React's is the browser's, which says nothing of
/// the element it's about, so its brackets fall away (`event_types_of_react.rs`).
#[rustfmt::skip]
const TYPES: [(&str, &str); 18] = [
    ("ChangeEvent<HTMLInputElement>", "dom.Event"),
    ("Map<string, HTMLElement>", "Map<string, dom.HTMLElement>"),
    ("Array<ReactNode>", "List<Markup>"),
    ("Array<HTMLElement>", "List<dom.HTMLElement>"),
    // The first of two.
    ("Map<HTMLElement, string>", "Map<dom.HTMLElement, string>"),
    ("Pair<ReactNode, number>", "Pair<Markup, number>"),
    ("Pair<ChangeEvent<HTMLInputElement>, string>", "Pair<dom.Event, string>"),
    ("Pair<Map<string, HTMLElement>, string>", "Pair<Map<string, dom.HTMLElement>, string>"),
    ("Pair<Array<ReactNode>, string>", "Pair<List<Markup>, string>"),
    ("Pair<Array<HTMLElement>, string>", "Pair<List<dom.HTMLElement>, string>"),
    // The last of two.
    ("Map<string, ChangeEvent<HTMLInputElement>>", "Map<string, dom.Event>"),
    ("Map<string, Array<ReactNode>>", "Map<string, List<Markup>>"),
    ("Pair<ReactNode, HTMLElement>", "Pair<Markup, dom.HTMLElement>"),
    // In two others.
    ("Array<Array<ChangeEvent<HTMLInputElement>>>", "List<List<dom.Event>>"),
    ("Array<Array<Map<string, HTMLElement>>>", "List<List<Map<string, dom.HTMLElement>>>"),
    ("Array<Array<Array<ReactNode>>>", "List<List<List<Markup>>>"),
    ("Array<Array<Array<HTMLElement>>>", "List<List<List<dom.HTMLElement>>>"),
    ("Map<string, Map<Array<ReactNode>, Array<HTMLElement>>>", "Map<string, Map<List<Markup>, List<dom.HTMLElement>>>"),
];

/// A place where a type can stand.
struct Place {
    entry: Entry,
    /// The text around what's written.
    text: &'static str,
    /// What's written, with `§` for the type.
    written: &'static str,
    /// The same in Laros, as its advice says, with `§` for the type.
    right: &'static str,
    /// The error where what's written starts, for that and the type in Laros.
    error: fn(usize, &str, &str) -> Diag,
}

/// `S104` over `written`, a name with its type after it.
fn type_after(start: usize, written: &str, ty: &str) -> Diag {
    declared(start, written, format!("{ty} a"))
}

/// The same, where `laros` is the type with its name.
fn declared(start: usize, written: &str, laros: String) -> Diag {
    diag(
        S104 {
            found: written,
            fix: NoteId::WriteType.with([laros]),
        },
        start..start + written.len(),
        written,
    )
}

/// `S156` at `word`.
fn no_word(start: usize, word: &str, fix: impl Into<Arg>) -> Diag {
    diag(S156 { word, fix }, start..start + word.len(), word)
}

const FUNCTION: &str = "§ { g(a) }\nrecord R { string s }\n";
const IN_A_COMPONENT: &str = "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n";

const PLACES: [Place; 13] = [
    Place {
        entry: Entry::File,
        text: "function void f(§) { g(a) }\nrecord R { string s }\n",
        written: "a: §",
        right: "§ a",
        error: type_after,
    },
    Place {
        entry: Entry::File,
        text: "function void f(number n, §, string s) { g(a) }\nrecord R { string s }\n",
        written: "a: §",
        right: "§ a",
        error: type_after,
    },
    // A parameter of an arrow function, and the type that one gives.
    Place {
        entry: Entry::File,
        text: FUNCTION,
        written: "const f = (a: §) =>",
        right: "function void f(§ a)",
        error: |start, _, ty| {
            no_word(
                start,
                "const",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from(format!("function void f({ty} a) {{ … }}")),
                ]),
            )
        },
    },
    Place {
        entry: Entry::File,
        text: FUNCTION,
        written: "const f = (a: §, n: number) =>",
        right: "function void f(§ a, number n)",
        error: |start, _, ty| {
            no_word(
                start,
                "const",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from(format!("function void f({ty} a, number n) {{ … }}")),
                ]),
            )
        },
    },
    Place {
        entry: Entry::File,
        text: "§ { return g() }\nrecord R { string s }\n",
        written: "const f = (): § =>",
        right: "function § f()",
        error: |start, _, ty| {
            no_word(
                start,
                "const",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from(format!("function {ty} f() {{ … }}")),
                ]),
            )
        },
    },
    // A value, which is a call here, so the advice doesn't repeat it.
    Place {
        entry: Entry::File,
        text: "§\nrecord R { string s }\n",
        written: "const a: § = g()",
        right: "§ a = g()",
        error: |start, _, ty| {
            no_word(
                start,
                "const",
                NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from(format!("{ty} a"))]),
            )
        },
    },
    Place {
        entry: Entry::Body,
        text: "§\ny = 2\n",
        written: "let a: § = g()",
        right: "mut § a = g()",
        error: |start, _, ty| {
            no_word(
                start,
                "let",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::AType), Arg::from(format!("mut {ty} a"))]),
            )
        },
    },
    // A field.
    Place {
        entry: Entry::File,
        text: "record P { § }\nrecord R { string s }\n",
        written: "a: §",
        right: "§ a",
        error: type_after,
    },
    Place {
        entry: Entry::File,
        text: "record P {\n  string s\n  §\n  number n\n}\nrecord R { string s }\n",
        written: "a: §",
        right: "§ a",
        error: type_after,
    },
    // A prop, with its type after it, taken apart, and as React has it.
    Place {
        entry: Entry::File,
        text: "component Card(§) { <p>a</p> }\nrecord R { string s }\n",
        written: "a: §",
        right: "§ a",
        error: type_after,
    },
    Place {
        entry: Entry::File,
        text: "component Card(§) { <p>a</p> }\nrecord R { string s }\n",
        written: "{ a }: { a: § }",
        right: "§ a",
        error: |start, written, ty| {
            diag(
                S108::Parameter {
                    found: written,
                    fix: NoteId::WriteAParameterForEach.with([format!("component Card({ty} a)")]),
                },
                start..start + written.len(),
                written,
            )
        },
    },
    // State.
    Place {
        entry: Entry::File,
        text: IN_A_COMPONENT,
        written: "const [a, setA] = useState<§>(null)",
        right: "mut §? a = null",
        error: |start, _, ty| {
            no_word(
                start,
                "const",
                NoteId::WriteItAndItsUses.with([
                    Arg::from(format!("mut {ty}? a = null")),
                    Arg::from("a = …"),
                    Arg::from("setA(…)"),
                ]),
            )
        },
    },
    Place {
        entry: Entry::File,
        text: IN_A_COMPONENT,
        written: "const [a, setA] = useState<§>(g())",
        right: "mut § a = g()",
        error: |start, _, ty| {
            no_word(
                start,
                "const",
                NoteId::WriteItAndItsUses.with([
                    Arg::from(format!("mut {ty} a = …")),
                    Arg::from("a = …"),
                    Arg::from("setA(…)"),
                ]),
            )
        },
    },
];

/// The advice stands in place of what's written, with no error and with the same tree around it.
#[test]
fn a_browsers_type_in_brackets_is_written_whole_with_every_bracket_closed() {
    let mut wrong = Vec::new();
    for place in &PLACES {
        for (ty, right) in TYPES {
            let written = place.written.replace('§', ty);
            wrong.extend(differs(
                (place.entry, place.text),
                &written,
                &place.right.replace('§', right),
                |start| (place.error)(start, &written, right),
            ));
        }
    }
    assert_none(&wrong, PLACES.len() * TYPES.len());
}

/// "A component written as in React is one error over its header, whose advice is the component's
/// header in Laros, with a parameter for each prop" (Declarations → The order of parts).
#[test]
fn a_react_components_prop_of_a_browsers_type_is_written_whole() {
    let mut wrong = Vec::new();
    let file = (Entry::File, "§\nrecord R { string s }\n");
    for (ty, right) in TYPES {
        let header = format!("function Card({{ a, n }}: {{ a: {ty}; n: number }})");
        let laros = format!("component Card({right} a, number n)");
        wrong.extend(differs(
            file,
            &format!("{header} {{ return <p>a</p> }}"),
            &format!("{laros} {{ <p>a</p> }}"),
            |start| {
                diag(
                    S179 {
                        name: "Card",
                        kind: NoteId::AComponent,
                        right: &laros,
                        moved: "",
                        rest: "",
                    },
                    start..start + header.len(),
                    &header,
                )
            },
        ));
    }
    assert_none(&wrong, TYPES.len());
}

#[test]
fn the_trees_of_types_with_a_browsers_type_in_brackets() {
    let input = concat!(
        "function void f(a: ChangeEvent<HTMLInputElement>,\n",
        "  b: Map<string, HTMLElement>) { g(a, b) }\n",
        "const h = (a: Array<Array<ReactNode>>) => { g(a) }\n",
        "record P { a: Array<HTMLElement>; string ok }\n",
        "component A(a: Map<HTMLElement, string>) {\n",
        "  const [b, setB] = useState<Array<HTMLElement>>([])\n",
        "  <p>a</p>\n",
        "}\n",
        "number n = 1\n",
    );
    let after = |written: &str, right: &str| {
        let start = at(input, written, 0).start;
        type_after(start, written, right)
    };
    let state = at(input, "const [b", 0).start;
    let map = "b: Map<string, HTMLElement>";
    assert_parse(
        "types_with_a_browsers_type_in_brackets",
        Entry::File,
        input,
        &[
            after("a: ChangeEvent<HTMLInputElement>", "dom.Event"),
            declared(
                at(input, map, 0).start,
                map,
                "Map<string, dom.HTMLElement> b".to_owned(),
            ),
            no_word(
                at(input, "const h", 0).start,
                "const",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void h(List<List<Markup>> a) { … }"),
                ]),
            ),
            after("a: Array<HTMLElement>", "List<dom.HTMLElement>"),
            after(
                "a: Map<HTMLElement, string>",
                "Map<dom.HTMLElement, string>",
            ),
            no_word(
                state,
                "const",
                NoteId::WriteItAndItsUses.with([
                    "mut List<dom.HTMLElement> b = []",
                    "b = …",
                    "setB(…)",
                ]),
            ),
        ],
    );
}
