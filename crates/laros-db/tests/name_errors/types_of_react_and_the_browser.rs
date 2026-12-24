//! "The browser's types are in `dom`: `HTMLDivElement` gets `dom.HTMLDivElement`, and `MouseEvent` gets
//! `dom.MouseEvent`. React's types, with `React.` or without it, get `Markup` for `ReactNode`,
//! `ReactElement` and `JSX.Element`, `dom.Event` for `ChangeEvent`, `dom.SubmitEvent` for `FormEvent`,
//! and the event of the same name in `dom` for the others, each without its type argument" (Language
//! specification → Declarations → Scope). They stand before the name here, as Laros has a type, so the
//! error is the one for an unknown type.

use laros_diagnostics::Code;

use crate::generic_types_of_other_languages::assert_one_error;
use crate::types_of_other_languages::write_instead;
use crate::{Expected, assert_errors, assert_no_errors, error};

const COMPONENT: &str = "components/a.component.lr";

const ELEMENTS: [&str; 8] = [
    "HTMLElement",
    "HTMLDivElement",
    "HTMLInputElement",
    "HTMLButtonElement",
    "HTMLFormElement",
    "HTMLCanvasElement",
    "SVGElement",
    "SVGSVGElement",
];

/// The browser's events that React has under the same name.
const EVENTS: [&str; 12] = [
    "AnimationEvent",
    "ClipboardEvent",
    "CompositionEvent",
    "DragEvent",
    "FocusEvent",
    "KeyboardEvent",
    "MouseEvent",
    "PointerEvent",
    "TouchEvent",
    "TransitionEvent",
    "UIEvent",
    "WheelEvent",
];

/// Those of React's own names, and what Laros has.
const RENAMED: [(&str, &str); 4] = [
    ("ChangeEvent", "dom.Event"),
    ("FormEvent", "dom.SubmitEvent"),
    ("ReactNode", "Markup"),
    ("ReactElement", "Markup"),
];

/// "For the rest of them, like `React.FC` and `CSSProperties`".
const REST: [&str; 9] = [
    "CSSProperties",
    "FC<User>",
    "FC",
    "VFC",
    "RefObject<HTMLDivElement>",
    "Dispatch<SetStateAction<string>>",
    "PropsWithChildren<User>",
    "HTMLAttributes<HTMLDivElement>",
    "ComponentProps<User>",
];

/// The error for a type of React's that Laros has nothing for.
fn none_of_reacts(name: &str) -> Expected {
    error(
        Code::F034,
        &format!("no type named {name} is declared or imported"),
        "Laros has none of React's types, so write the type it holds.",
    )
}

fn name_of(written: &str) -> &str {
    written.split('<').next().expect("a name")
}

#[test]
fn an_elements_type_is_told_with_the_module_it_is_in() {
    for name in ELEMENTS {
        assert_one_error(name, &write_instead(name, &format!("dom.{name}")));
    }
}

#[test]
fn an_events_type_with_react_before_it_and_its_element_behind_it_is_the_browsers() {
    let same = EVENTS.map(|name| (name, format!("dom.{name}")));
    let renamed = RENAMED.map(|(name, laros)| (name, laros.to_owned()));
    for (name, laros) in same.into_iter().chain(renamed) {
        let react = format!("React.{name}");
        assert_one_error(name, &write_instead(name, &laros));
        assert_one_error(&react, &write_instead(&react, &laros));
        if name.ends_with("Event") {
            let of = "<HTMLInputElement>";
            assert_one_error(&format!("{name}{of}"), &write_instead(name, &laros));
            assert_one_error(&format!("{react}{of}"), &write_instead(&react, &laros));
        }
    }
    for name in ["JSX.Element", "React.JSX.Element"] {
        assert_one_error(name, &write_instead(name, "Markup"));
    }
}

#[test]
fn a_type_of_reacts_that_laros_has_nothing_for_is_told_so() {
    for written in REST {
        assert_one_error(written, &none_of_reacts(name_of(written)));
        let react = format!("React.{written}");
        assert_one_error(&react, &none_of_reacts(name_of(&react)));
    }
}

/// `Array<HTMLElement>` is one mistake, whose advice has both in Laros.
#[test]
fn a_list_of_a_browsers_type_is_told_whole() {
    for (written, laros) in [
        ("Array<HTMLDivElement>", "List<dom.HTMLDivElement>"),
        ("Array<ReactNode>", "List<Markup>"),
        ("Array<React.ReactNode>", "List<Markup>"),
        ("Array<JSX.Element>", "List<Markup>"),
        ("Vec<MouseEvent>", "List<dom.MouseEvent>"),
        (
            "Array<React.ChangeEvent<HTMLInputElement>>",
            "List<dom.Event>",
        ),
        (
            "Record<string, HTMLElement>",
            "Map<string, dom.HTMLElement>",
        ),
        ("Readonly<HTMLElement>", "dom.HTMLElement"),
    ] {
        assert_one_error(written, &write_instead(name_of(written), laros));
    }
}

/// A component's props and state, its `ref` and its handlers.
#[test]
fn the_types_of_a_component_as_in_react_are_told_in_laros() {
    for (written, laros) in [
        ("HTMLInputElement", "dom.HTMLInputElement"),
        ("React.KeyboardEvent", "dom.KeyboardEvent"),
        ("ChangeEvent", "dom.Event"),
    ] {
        let file = concat!(
            "component A(«§»? a, («§») => void onDone) {\n",
            "  mut «§»? b = null\n",
            "  function void go(«§» c) { onDone(c) }\n",
            "  <button on:click=@{(«§» d) => go(d)}>@{a == b}</button>\n",
            "}\n",
        );
        assert_errors(
            &[(COMPONENT, &file.replace('§', written))],
            &vec![write_instead(written, laros); 5],
        );
    }
    let written = "component A() {\n  ref «HTMLInputElement» box\n  <input ref=@{box} />\n}\n";
    assert_errors(
        &[(COMPONENT, written)],
        &[write_instead("HTMLInputElement", "dom.HTMLInputElement")],
    );
}

/// What the advice says has no error in the same places, and neither has a type of the program's own with
/// one of these names, declared below its use too: "A type of yours with such a name is found first".
#[test]
fn the_browsers_types_through_dom_and_own_types_with_their_names_have_no_error() {
    let uses = concat!(
        "function void f(§ a, List<§> b, Map<string, §>? c, (§) => § d) { log.info(b, c, d(a)) }\n",
        "record R { § a; List<§?> b }\n",
        "union U = A(§ a) | B\n",
        "component C(§ a, (§) => void onDone, §? last = null) {\n",
        "  mut §? e = null\n",
        "  <button on:click=@{() => onDone(a)}>@{e == last}</button>\n",
        "}\n",
    );
    for ty in ELEMENTS.iter().chain(&EVENTS) {
        assert_no_errors(&[(COMPONENT, &uses.replace('§', &format!("dom.{ty}")))]);
    }
    let own = [
        "Event",
        "Element",
        "Node",
        "FC",
        "ChangeEvent",
        "FormEvent",
        "ReactNode",
    ];
    for name in own.into_iter().chain(ELEMENTS).chain(EVENTS) {
        let declared = format!("record {name} {{ string id }}\n");
        let file = uses.replace('§', name);
        assert_no_errors(&[(COMPONENT, &format!("{declared}{file}"))]);
        assert_no_errors(&[(COMPONENT, &format!("{file}{declared}"))]);
        assert_no_errors(&[
            (
                COMPONENT,
                &format!("import {{ {name} }} from \"../lib/b\"\n{file}"),
            ),
            ("lib/b.lr", &format!("export {declared}")),
        ]);
    }
}
