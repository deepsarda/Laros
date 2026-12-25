//! "The browser's types are in `dom`: `HTMLDivElement` gets `dom.HTMLDivElement`, and `MouseEvent` gets
//! `dom.MouseEvent`. React's types, with `React.` or without it, get `Markup` for `ReactNode`,
//! `ReactElement` and `JSX.Element`, `dom.Event` for `ChangeEvent`, `dom.SubmitEvent` for `FormEvent`,
//! and the event of the same name in `dom` for the others, each without its type argument" (Language
//! specification → Declarations → Scope). They stand before the name here, as Laros has a type.

use crate::generic_types_of_other_languages::{assert_in_every_place, errors_of_names};
use crate::{assert_errors, assert_no_errors, no_foreign_type};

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

/// Those of React's own names, which the browser has under another one.
const RENAMED: [&str; 2] = ["ChangeEvent", "FormEvent"];

/// "For the rest of them, like `React.FC` and `CSSProperties`": each marked behind its `§`, where a
/// `React.` may stand.
const REST: [&str; 11] = [
    "«§ReactNode»",
    "«§ReactElement»",
    "«§CSSProperties»",
    "«§FC»<User>",
    "«§FC»",
    "«§VFC»",
    "«§RefObject»<«HTMLDivElement»>",
    "«§Dispatch»<«§SetStateAction»<string>>",
    "«§PropsWithChildren»<User>",
    "«§HTMLAttributes»<«HTMLDivElement»>",
    "«§ComponentProps»<User>",
];

#[test]
fn an_elements_type_is_told_with_the_module_it_is_in() {
    for name in ELEMENTS {
        assert_in_every_place(&format!("«{name}»"), &[no_foreign_type(name)]);
    }
}

/// The element that React's event is made with goes with the quick fix, as the browser's has none.
#[test]
fn an_events_type_with_react_before_it_and_its_element_behind_it_is_the_browsers() {
    for name in EVENTS.into_iter().chain(RENAMED) {
        let event = no_foreign_type(name);
        let with_its_element = match event.rewrite.as_deref() {
            Some(laros) => event.clone().rewritten_with("<HTMLInputElement>", laros),
            // With more than one thing to write, only the reader knows which.
            None => event.clone(),
        };
        for written in [format!("«{name}»"), format!("«React.{name}»")] {
            assert_in_every_place(&written, std::slice::from_ref(&event));
            assert_in_every_place(
                &format!("{written}<«HTMLInputElement»>"),
                &[
                    with_its_element.clone(),
                    no_foreign_type("HTMLInputElement"),
                ],
            );
        }
    }
    for written in ["«JSX.Element»", "«React.JSX.Element»"] {
        assert_in_every_place(written, &[no_foreign_type("JSX.Element")]);
    }
}

#[test]
fn a_type_of_reacts_has_the_error_of_its_row_with_react_before_it_and_without() {
    for written in REST {
        for react in ["", "React."] {
            let written = written.replace('§', react);
            assert_in_every_place(&written, &errors_of_names(&written));
        }
    }
}

#[test]
fn a_list_of_a_browsers_type_has_an_error_at_each_name() {
    for written in [
        "«Array»<«HTMLDivElement»>",
        "«Array»<«ReactNode»>",
        "«Array»<«React.ReactNode»>",
        "«Array»<«JSX.Element»>",
        "«Vec»<«MouseEvent»>",
        "«Record»<string, «HTMLElement»>",
        "«Readonly»<«HTMLElement»>",
    ] {
        assert_in_every_place(written, &errors_of_names(written));
    }
}

/// A component's props and state, its `ref` and its handlers.
#[test]
fn the_types_of_a_component_as_in_react_are_told_in_laros() {
    for written in ["HTMLInputElement", "React.KeyboardEvent", "ChangeEvent"] {
        let file = concat!(
            "component A(«§»? a, («§») => void onDone) {\n",
            "  mut «§»? b = null\n",
            "  function void go(«§» c) { onDone(c) }\n",
            "  <button on:click=@{(«§» d) => go(d)}>@{a == b}</button>\n",
            "}\n",
        );
        let file = file.replace('§', written);
        assert_errors(&[(COMPONENT, &file)], &errors_of_names(&file));
    }
    let written = "component A() {\n  ref «HTMLInputElement» box\n  <input ref=@{box} />\n}\n";
    assert_errors(
        &[(COMPONENT, written)],
        &[no_foreign_type("HTMLInputElement")],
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
            ("lib/b.lr", &declared),
        ]);
    }
}
