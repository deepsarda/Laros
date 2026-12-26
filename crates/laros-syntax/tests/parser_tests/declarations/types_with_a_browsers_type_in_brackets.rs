//! A type of the browser's or of React's in the brackets of another type: "a type's name from
//! another language gets Laros's own name for it", and the advice writes the whole type, wherever
//! one can stand (Language specification → Declarations → Scope). An `HTMLElement` is
//! `dom.HTMLElement` and a `ReactNode` is `Markup`, and each keeps the brackets it stands in: a `>`
//! too few is a type that doesn't compile.

use laros_diagnostics::{
    NoteId,
    messages::{S108, S179},
};

use crate::around::{assert_none, differs};
use crate::{Entry, diag};

/// A type as it's written, and in Laros. An event of React's is the browser's, which says nothing of
/// the element it's about, so its brackets fall away.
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

/// A prop taken apart, as React has it. The advice stands in place of what's written, with no error and with
/// the same tree around it.
#[test]
fn a_browsers_type_in_brackets_is_written_whole_with_every_bracket_closed() {
    let place = (
        Entry::File,
        "component Card(§) { <p>a</p> }\nrecord R { string s }\n",
    );
    let mut wrong = Vec::new();
    for (ty, right) in TYPES {
        let written = format!("{{ a }}: {{ a: {ty} }}");
        wrong.extend(differs(place, &written, &format!("{right} a"), |start| {
            diag(
                S108::Parameter {
                    found: &written,
                    fix: NoteId::WriteAParameterForEach
                        .with([format!("component Card({right} a)")]),
                },
                start..start + written.len(),
                &written,
            )
        }));
    }
    assert_none(&wrong, TYPES.len());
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
