//! The members of the browser's objects, and the names behind `dom.`: the types, and what a browser's window has.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T014, T015};
use laros_diagnostics::words::{MemberWord, Place, member_word, row};

use crate::programs::Says;
use crate::rows_in_a_project::{InProject, assert_files};

use super::{FUNCTION, HANDLER, mismatch};

const CLIENT: &str = FUNCTION.path;

/// A row is a line of a function that only reads. `dom` alone is a module, and has no type.
const READING: InProject<'static> = InProject {
    before: "function void change(dom.HTMLElement box, dom.HTMLInputElement input) {",
    after: "}\n",
    without_a_type: &["dom"],
    ..FUNCTION
};

fn near(ty: &'static str, name: &'static str, near: &'static str) -> Says {
    T014::Near { ty, name, near }.into()
}

fn near_type(name: &str, near: &str) -> Message {
    T014::Near {
        ty: "dom",
        name,
        near,
    }
    .into()
}

fn no_member(ty: &'static str, name: &'static str) -> Says {
    T014::NoSuchMember { ty, name }.into()
}

#[test]
fn a_property_has_the_type_that_the_browser_declares() {
    READING.assert_types(&[
        (
            "string title = dom.document.title",
            &["dom.document: dom.Document", "dom.document.title: string"],
        ),
        (
            "number wide = dom.window.innerWidth",
            &["dom.window: dom.Window", "dom.window.innerWidth: number"],
        ),
        (
            "boolean online = dom.navigator.onLine",
            &[
                "dom.navigator: dom.Navigator",
                "dom.navigator.onLine: boolean",
            ],
        ),
        // What the window has is behind `dom` itself too.
        ("number wide = dom.innerWidth", &["dom.innerWidth: number"]),
        // One that can be `null` in the browser is nullable.
        (
            "string? id = dom.document.activeElement?.id",
            &[
                "dom.document: dom.Document",
                "dom.document.activeElement: dom.Element?",
                "dom.document.activeElement?.id: string?",
            ],
        ),
        // From the type itself, from `HTMLElement`, from `Element` and from `Node`.
        (
            "List<string> all = [input.value, input.title, input.className, input.nodeName]",
            &[
                "input: dom.HTMLInputElement",
                "input.value: string",
                "input: dom.HTMLInputElement",
                "input.title: string",
                "input: dom.HTMLInputElement",
                "input.className: string",
                "input: dom.HTMLInputElement",
                "input.nodeName: string",
                "[input.value, input.title, input.className, input.nodeName]: List<string>",
            ],
        ),
        // An object with any names is a map.
        (
            "string? id = box.dataset.get(\"id\")",
            &[
                "box: dom.HTMLElement",
                "box.dataset: Map<string, string?>",
                "\"id\": string",
                "box.dataset.get(\"id\"): string?",
            ],
        ),
        // Of the browser's texts, each is a case.
        (
            "boolean hidden = dom.document.visibilityState == \"hidden\"",
            &[
                "dom.document: dom.Document",
                "dom.document.visibilityState: \"hidden\" | \"visible\"",
                "\"hidden\": \"hidden\" | \"visible\"",
                "dom.document.visibilityState == \"hidden\": boolean",
            ],
        ),
    ]);
}

#[test]
fn a_misspelled_member_names_the_right_one() {
    FUNCTION.assert_mistakes(vec![
        (
            "log.info(\"a\", v: «dom.document.titel»)",
            near("dom.Document", "titel", "title"),
            "log.info(\"a\", v: dom.document.title)",
        ),
        (
            "«dom.document.titel» = \"Notes\"",
            near("dom.Document", "titel", "title"),
            "dom.document.title = \"Notes\"",
        ),
        (
            "«box.innerTxt» = \"Saved\"",
            near("dom.HTMLElement", "innerTxt", "innerText"),
            "box.innerText = \"Saved\"",
        ),
        (
            "«box.scrolIntoView»()",
            near("dom.HTMLElement", "scrolIntoView", "scrollIntoView"),
            "box.scrollIntoView()",
        ),
        (
            "«dom.documnt».title = \"Notes\"",
            near("dom", "documnt", "document"),
            "dom.document.title = \"Notes\"",
        ),
        // Nothing has a name like it.
        (
            "log.info(\"a\", v: «box.price»)",
            no_member("dom.HTMLElement", "price"),
            "log.info(\"a\", v: box.id)",
        ),
        // Only an input has it.
        (
            "log.info(\"a\", v: «box.value»)",
            no_member("dom.HTMLElement", "value"),
            "if (box is dom.HTMLInputElement) { log.info(\"a\", v: box.value) }",
        ),
    ]);
}

#[test]
fn what_a_member_takes_and_gives_is_checked() {
    FUNCTION.assert_mistakes(vec![
        (
            "number tall = «box.innerText»",
            mismatch("string", "number"),
            "number tall = box.offsetHeight",
        ),
        (
            "dom.document.title = «3»",
            mismatch("number", "string"),
            "dom.document.title = \"3\"",
        ),
        (
            "box.setAttribute(\"tabindex\", «0»)",
            mismatch("number", "string"),
            "box.setAttribute(\"tabindex\", \"0\")",
        ),
        // It takes a `boolean` or an object, so the braces are the object.
        (
            "box.scrollIntoView({ «behaviour»: \"smooth\" })",
            T015::NearField {
                record: "dom.ScrollIntoViewOptions",
                field: "behaviour",
                near: "behavior",
            }
            .into(),
            "box.scrollIntoView({ behavior: \"smooth\", block: \"start\" })",
        ),
    ]);
}

/// "**Types** anywhere": in a parameter, a list and a `ref`. Nothing is known of such a type, so what's done with it is no
/// second error.
#[test]
fn a_type_that_the_browser_does_not_have_is_one_error_wherever_it_is_written() {
    assert_files(
        &[],
        vec![
            (
                CLIENT,
                "function void change(«dom.HTMLInputElemnt» input) {\n  string typed = input.value\n  input.focus()\n  log.info(\"a\", v: typed)\n}\n",
                vec![near_type("HTMLInputElemnt", "HTMLInputElement")],
            ),
            (
                CLIENT,
                "function void change(dom.HTMLInputElement input) {\n  string typed = input.value\n  input.focus()\n  log.info(\"a\", v: typed)\n}\n",
                vec![],
            ),
            (
                CLIENT,
                "function number seen(List<«dom.MouseEvnt»> events) { return events.length }\n",
                vec![near_type("MouseEvnt", "MouseEvent")],
            ),
            (
                CLIENT,
                "function number seen(List<dom.MouseEvent> events) { return events.length }\n",
                vec![],
            ),
            // Nothing has a name like it.
            (
                CLIENT,
                "function void show(«dom.Todo» todo) { log.info(\"a\") }\n",
                vec![
                    T014::NoSuchMember {
                        ty: "dom",
                        name: "Todo",
                    }
                    .into(),
                ],
            ),
            (
                "ui/box.component.lr",
                "component Box() {\n  ref «dom.HTMLButonElement» button\n  <button ref=@{button}>a</button>\n}\n",
                vec![near_type("HTMLButonElement", "HTMLButtonElement")],
            ),
            (
                "ui/box.component.lr",
                "component Box() {\n  ref dom.HTMLButtonElement button\n  <button ref=@{button}>a</button>\n}\n",
                vec![],
            ),
        ],
    );
}

/// "Your own `Event`, `File`, `Location` or `Notification` never collides with the browser's."
#[test]
fn a_type_of_the_project_may_have_the_name_of_one_of_the_browser() {
    let calendar = InProject {
        before: "\
record Event { string name; PlainDate day }
component Box(Event event) {
  <button on:click=@{(dom.Event e) => {",
        ..HANDLER
    };
    calendar.assert_types(&[(
        "log.info(\"a\", name: event.name, kind: e.type)",
        &[
            "\"a\": string",
            "event: Event",
            "event.name: string",
            "e: dom.Event",
            "e.type: string",
            "log.info(\"a\", name: event.name, kind: e.type): void",
            "(dom.Event e) => { log.info(\"a\", name: event.name, kind: e.type) }: (dom.Event) => void",
        ],
    )]);
    calendar.assert_mistakes(vec![
        (
            "log.info(\"a\", kind: «event.type»)",
            no_member("Event", "type"),
            "log.info(\"a\", kind: e.type)",
        ),
        (
            "Event last = «e»",
            T010::FieldNotReceived {
                to: "Event",
                field: "name",
                from: "dom.Event",
            }
            .into(),
            "Event last = event",
        ),
    ]);
}

/// `dom.Element` leaves them out, so each kind of element does.
#[test]
fn what_an_element_leaves_out_is_left_out_of_every_element() {
    let left_out = |owner, foreign| {
        let Some(MemberWord::Guidance(guidance)) = member_word("dom.Element", foreign) else {
            panic!("no advice for `{foreign}`");
        };
        T014::ForeignGuidance {
            owner,
            foreign,
            guidance,
        }
        .into()
    };
    READING.assert_mistakes(vec![
        (
            "«box.innerHTML» = \"\"",
            left_out("dom.HTMLElement", "innerHTML ="),
            "box.textContent = \"\"",
        ),
        (
            "«input.innerHTML» = \"a\"",
            left_out("dom.HTMLInputElement", "innerHTML ="),
            "input.value = \"a\"",
        ),
        (
            "«box.insertAdjacentHTML»(\"beforeend\", \"a\")",
            left_out("dom.HTMLElement", "insertAdjacentHTML"),
            "box.textContent = \"a\"",
        ),
    ]);
}

/// Only the assignment is left out (`names_of_other_languages`).
#[test]
fn what_nobody_may_assign_can_be_read() {
    READING.assert_types(&[
        (
            "string html = box.innerHTML",
            &["box: dom.HTMLElement", "box.innerHTML: string"],
        ),
        (
            "string here = dom.location.href",
            &["dom.location: dom.Location", "dom.location.href: string"],
        ),
    ]);
}

/// "The types of `dom` leave out `fetch`, the timers, `eval`, `console` and the others, so `dom.window.fetch(...)` gets the
/// same error as the bare form" (Language specification → Modules → Replaced JavaScript built-ins, rule 3). The name has
/// that error alone, so its member isn't missing as well.
#[test]
fn what_laros_replaces_is_one_error_behind_dom_too() {
    let word = |name| {
        vec![Message::of_word(
            row(name, Place::Name).expect("a row"),
            name,
        )]
    };
    assert_files(
        &[],
        vec![
            (
                CLIENT,
                "function void save() { dom.window.«fetch»(\"/a\") }\n",
                word("fetch"),
            ),
            (
                CLIENT,
                "function void save() { dom.window.«setTimeout»(() => {}, 5) }\n",
                word("setTimeout"),
            ),
            (
                CLIENT,
                "function void save() { dom.«localStorage».clear() }\n",
                word("localStorage"),
            ),
            (
                CLIENT,
                "function void save() { dom.window.focus() }\n",
                vec![],
            ),
        ],
    );
}
