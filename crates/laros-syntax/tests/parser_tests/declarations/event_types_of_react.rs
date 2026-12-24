//! React's types of events, in the place of a type. React wraps the browser's events, and Laros has
//! those as `dom` types: `dom.MouseEvent` (API reference → 12, its row of event types). "A type and a
//! name written as in another language are one error, the same one wherever a type and a name can
//! stand" (Language specification → Declarations → Scope), so its advice has the type to write.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Each of React's types, by its name after `React.`, and what Laros calls the event.
const EVENTS: [(&str, &str); 15] = [
    ("AnimationEvent", "dom.AnimationEvent"),
    // React's `onChange` listens to the browser's `input`, and a `SyntheticEvent` is any event.
    ("ChangeEvent", "dom.Event"),
    ("ClipboardEvent", "dom.ClipboardEvent"),
    ("CompositionEvent", "dom.CompositionEvent"),
    ("DragEvent", "dom.DragEvent"),
    ("FocusEvent", "dom.FocusEvent"),
    ("FormEvent", "dom.SubmitEvent"),
    ("KeyboardEvent", "dom.KeyboardEvent"),
    ("MouseEvent", "dom.MouseEvent"),
    ("PointerEvent", "dom.PointerEvent"),
    ("SyntheticEvent", "dom.Event"),
    ("TouchEvent", "dom.TouchEvent"),
    ("TransitionEvent", "dom.TransitionEvent"),
    ("UIEvent", "dom.UIEvent"),
    ("WheelEvent", "dom.WheelEvent"),
];

/// The error over `written`, a parameter with its type after its name.
fn in_typescripts_order(start: usize, written: &str, right: &str) -> Diag {
    diag(
        Code::S104,
        start..start + written.len(),
        written,
        &format!("`{written}` is in TypeScript's order: in Laros the type comes first"),
        &format!("Write `{right}`."),
    )
}

/// Where a name and a type may stand, in either order.
const PLACES: [(Entry, &str); 4] = [
    (
        Entry::File,
        "function void f(§) { g() }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "function void f(number n, §, string s) { g() }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "record R {\n  §\n  string s\n}\nrecord Below { string s }\n",
    ),
    (Entry::Body, "x = l.map((§) => g())\nz()\n"),
];

#[test]
fn each_event_type_of_react_is_the_browsers_in_the_advice() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (react, laros) in EVENTS {
        for (written, right) in [
            (format!("e: React.{react}"), format!("{laros} e")),
            // The element that it's an event of, which a `dom` type doesn't say.
            (
                format!("e: React.{react}<HTMLInputElement>"),
                format!("{laros} e"),
            ),
            (format!("e?: React.{react}"), format!("{laros}? e")),
            (format!("e: React.{react} | null"), format!("{laros}? e")),
            (format!("e: React.{react}[]"), format!("List<{laros}> e")),
        ] {
            for (entry, text) in PLACES {
                all += 1;
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    in_typescripts_order(start, &written, &right)
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// The `>` after the event's name closes the arguments around it.
#[test]
fn an_event_type_of_react_as_a_type_argument_keeps_the_brackets_around_it() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (written, right) in [
        ("e: List<React.MouseEvent>", "List<dom.MouseEvent> e"),
        ("e: Row<HTMLInputElement>", "Row<dom.HTMLInputElement> e"),
        ("e: Array<React.MouseEvent>", "List<dom.MouseEvent> e"),
        (
            "e: List<React.MouseEvent<HTMLElement>>",
            "List<dom.MouseEvent> e",
        ),
        (
            "e: List<List<React.FormEvent>>",
            "List<List<dom.SubmitEvent>> e",
        ),
        (
            "e: Map<string, React.MouseEvent>",
            "Map<string, dom.MouseEvent> e",
        ),
        (
            "e: Map<React.MouseEvent, string>",
            "Map<dom.MouseEvent, string> e",
        ),
        ("e: List<HTMLElement>", "List<dom.HTMLElement> e"),
        (
            "e: Array<HTMLInputElement> | null",
            "List<dom.HTMLInputElement>? e",
        ),
        ("e: List<React.ReactNode>", "List<Markup> e"),
        ("e: List<JSX.Element>", "List<Markup> e"),
    ] {
        for (entry, text) in PLACES {
            all += 1;
            wrong.extend(differs((entry, text), written, right, |start| {
                in_typescripts_order(start, written, right)
            }));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_parameters_with_an_event_type_of_react() {
    let input = concat!(
        "function void onClick(e: React.MouseEvent<HTMLButtonElement>) { g(e) }\n",
        "function void onSubmit(e: React.FormEvent) { g(e) }\n",
        "record R { string s }\n",
    );
    let error = |written: &str, right: &str| {
        in_typescripts_order(at(input, written, 0).start, written, right)
    };
    assert_parse(
        "parameters_with_an_event_type_of_react",
        Entry::File,
        input,
        &[
            error("e: React.MouseEvent<HTMLButtonElement>", "dom.MouseEvent e"),
            error("e: React.FormEvent", "dom.SubmitEvent e"),
        ],
    );
}
