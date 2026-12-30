//! The event that a handler gets is "typed by the DOM's event map: `on:keydown` gives a `dom.KeyboardEvent`", and
//! "`e.currentTarget` has the element's own type, never `null`" (API reference → 12.5 Events).

use laros_diagnostics::messages::{T010, T014};

use crate::programs::Says;

use super::{COMPONENT, mismatch};

/// The type of an event, and a tag with a handler for one.
const EVENTS: [(&str, &str); 14] = [
    ("dom.PointerEvent", "<button on:click=HANDLER>a</button>"),
    ("dom.PointerEvent", "<div on:pointerdown=HANDLER>a</div>"),
    ("dom.MouseEvent", "<div on:mousemove=HANDLER>a</div>"),
    (
        "dom.KeyboardEvent",
        "<input aria-label=\"a\" on:keydown=HANDLER />",
    ),
    (
        "dom.InputEvent",
        "<input aria-label=\"a\" on:input=HANDLER />",
    ),
    ("dom.Event", "<input aria-label=\"a\" on:change=HANDLER />"),
    ("dom.SubmitEvent", "<form on:submit=HANDLER>a</form>"),
    ("dom.DragEvent", "<li on:dragstart=HANDLER>a</li>"),
    ("dom.ToggleEvent", "<details on:toggle=HANDLER>a</details>"),
    ("dom.Event", "<video on:play=HANDLER></video>"),
    (
        "dom.PointerEvent",
        "<svg viewBox=\"0 0 1 1\"><circle r=\"1\" on:click=HANDLER /></svg>",
    ),
    ("dom.KeyboardEvent", "<Window on:keydown=HANDLER />"),
    (
        "dom.BeforeUnloadEvent",
        "<Window on:beforeunload=HANDLER />",
    ),
    ("dom.Event", "<Document on:visibilitychange=HANDLER />"),
];

/// What's said at the event `e` of a handler, which has the type `written` and is `given`.
fn another_event(written: &str, given: &str) -> Says {
    T010::LambdaParam {
        name: "e",
        written,
        given,
    }
    .into()
}

#[test]
fn a_handler_takes_its_event_and_no_other() {
    // None of the tags gets it.
    let other = "dom.StorageEvent";
    let with = |tag: &str, event: &str, name: &str| {
        let handler = format!("@{{({event} {name}) => log.info(\"a\", kind: e.type)}}");
        tag.replace("HANDLER", &handler)
    };
    let rows = EVENTS.map(|(event, tag)| (event, with(tag, other, "«e»"), with(tag, event, "e")));
    let rows = rows
        .iter()
        .map(|(event, mistake, right)| (&**mistake, another_event(other, event), &**right));
    COMPONENT.assert_mistakes(rows.collect());
}

#[test]
fn a_handler_may_take_a_wider_type_than_its_event() {
    COMPONENT.assert_right(&[
        // A click is a `dom.PointerEvent`.
        "<button on:click=@{(dom.MouseEvent e) => log.info(\"a\", x: e.clientX)}>a</button>",
        "<button on:click=@{(dom.UIEvent e) => log.info(\"a\", x: e.detail)}>a</button>",
        "<button on:click=@{(dom.Event e) => e.preventDefault()}>a</button>",
        "<input aria-label=\"a\" on:keydown=@{(dom.Event e) => e.preventDefault()} />",
        "<Window on:keydown=@{(dom.Event e) => e.preventDefault()} />",
    ]);
    COMPONENT.assert_mistakes(vec![
        (
            "<input aria-label=\"a\" on:keydown=@{(dom.MouseEvent «e») => log.info(\"a\", x: e.clientX)} />",
            another_event("dom.MouseEvent", "dom.KeyboardEvent"),
            "<input aria-label=\"a\" on:mousedown=@{(dom.MouseEvent e) => log.info(\"a\", x: e.clientX)} />",
        ),
        // A type that has nothing to do with events.
        (
            "<input aria-label=\"a\" on:input=@{(string «e») => log.info(\"a\", typed: e)} />",
            another_event("string", "dom.InputEvent"),
            "<input aria-label=\"a\" on:input=@{(dom.InputEvent e) => log.info(\"a\", typed: e.data)} />",
        ),
        // A narrower one could get an event that it doesn't expect.
        (
            "<video on:play=@{(dom.MouseEvent «e») => log.info(\"a\", x: e.clientX)}></video>",
            another_event("dom.MouseEvent", "dom.Event"),
            "<video on:play=@{(dom.Event e) => log.info(\"a\", at: e.timeStamp)}></video>",
        ),
    ]);
}

#[test]
fn a_function_that_a_handler_names_takes_the_event_too() {
    COMPONENT.assert_mistakes(vec![(
        "function void typed(dom.MouseEvent e) { log.info(\"a\", x: e.clientX) }\n<input aria-label=\"a\" on:keydown=@{«typed»} />",
        mismatch("(dom.MouseEvent) => void", "(dom.KeyboardEvent) => void"),
        "function void typed(dom.KeyboardEvent e) { log.info(\"a\", key: e.key) }\n<input aria-label=\"a\" on:keydown=@{typed} />",
    )]);
    COMPONENT.assert_right(&[
        "function void seen(dom.Event e) { log.info(\"a\", kind: e.type) }\n<input aria-label=\"a\" on:keydown=@{seen} on:click=@{seen} />",
    ]);
}

/// "A custom element gives `dom.Event` unless a binding file describes it."
#[test]
fn an_element_with_a_name_of_its_own_gives_any_event() {
    COMPONENT.assert_mistakes(vec![(
        "<my-box on:opened=@{(dom.KeyboardEvent «e») => log.info(\"a\", key: e.key)}></my-box>",
        another_event("dom.KeyboardEvent", "dom.Event"),
        "<my-box on:opened=@{(dom.Event e) => log.info(\"a\", kind: e.type)}></my-box>",
    )]);
}

fn no_value(ty: &'static str) -> Says {
    T014::NoSuchMember { ty, name: "value" }.into()
}

#[test]
fn the_current_target_is_the_element_of_the_handler() {
    COMPONENT.assert_types(&[
        (
            "<input aria-label=\"a\" on:input=@{(dom.InputEvent e) => log.info(\"a\", v: e.currentTarget.value)} />",
            &[
                "\"a\": string",
                "e: dom.InputEvent",
                "e.currentTarget: dom.HTMLInputElement",
                "e.currentTarget.value: string",
                "log.info(\"a\", v: e.currentTarget.value): void",
                "(dom.InputEvent e) => log.info(\"a\", v: e.currentTarget.value): (dom.InputEvent) => void",
            ],
        ),
        // SVG has an `<a>` too, whose `href` is no text.
        (
            "<a href=\"/x\" on:click=@{(dom.MouseEvent e) => log.info(\"a\", v: e.currentTarget.href)}>a</a>",
            &[
                "\"a\": string",
                "e: dom.MouseEvent",
                "e.currentTarget: dom.HTMLAnchorElement",
                "e.currentTarget.href: string",
                "log.info(\"a\", v: e.currentTarget.href): void",
                "(dom.MouseEvent e) => log.info(\"a\", v: e.currentTarget.href): (dom.MouseEvent) => void",
            ],
        ),
        (
            "<video on:play=@{(dom.Event e) => log.info(\"a\", v: e.currentTarget.currentTime)}></video>",
            &[
                "\"a\": string",
                "e: dom.Event",
                "e.currentTarget: dom.HTMLVideoElement",
                "e.currentTarget.currentTime: number",
                "log.info(\"a\", v: e.currentTarget.currentTime): void",
                "(dom.Event e) => log.info(\"a\", v: e.currentTarget.currentTime): (dom.Event) => void",
            ],
        ),
        (
            "<svg viewBox=\"0 0 1 1\"><circle r=\"1\" on:click=@{(dom.MouseEvent e) => log.info(\"a\", v: e.currentTarget.getTotalLength())} /></svg>",
            &[
                "\"a\": string",
                "e: dom.MouseEvent",
                "e.currentTarget: dom.SVGCircleElement",
                "e.currentTarget.getTotalLength(): number",
                "log.info(\"a\", v: e.currentTarget.getTotalLength()): void",
                "(dom.MouseEvent e) => log.info(\"a\", v: e.currentTarget.getTotalLength()): (dom.MouseEvent) => void",
            ],
        ),
        (
            "<Window on:resize=@{(dom.UIEvent e) => log.info(\"a\", v: e.currentTarget.innerWidth)} />",
            &[
                "\"a\": string",
                "e: dom.UIEvent",
                "e.currentTarget: dom.Window",
                "e.currentTarget.innerWidth: number",
                "log.info(\"a\", v: e.currentTarget.innerWidth): void",
                "(dom.UIEvent e) => log.info(\"a\", v: e.currentTarget.innerWidth): (dom.UIEvent) => void",
            ],
        ),
        (
            "<Document on:visibilitychange=@{(dom.Event e) => log.info(\"a\", v: e.currentTarget.title)} />",
            &[
                "\"a\": string",
                "e: dom.Event",
                "e.currentTarget: dom.Document",
                "e.currentTarget.title: string",
                "log.info(\"a\", v: e.currentTarget.title): void",
                "(dom.Event e) => log.info(\"a\", v: e.currentTarget.title): (dom.Event) => void",
            ],
        ),
        (
            "<my-box on:opened=@{(dom.Event e) => log.info(\"a\", v: e.currentTarget.id)}></my-box>",
            &[
                "\"a\": string",
                "e: dom.Event",
                "e.currentTarget: dom.HTMLElement",
                "e.currentTarget.id: string",
                "log.info(\"a\", v: e.currentTarget.id): void",
                "(dom.Event e) => log.info(\"a\", v: e.currentTarget.id): (dom.Event) => void",
            ],
        ),
    ]);
    COMPONENT.assert_mistakes(vec![(
        "<div on:click=@{(dom.MouseEvent e) => log.info(\"a\", v: «e.currentTarget.value»)}>a</div>",
        no_value("dom.HTMLDivElement"),
        "<div on:click=@{(dom.MouseEvent e) => log.info(\"a\", v: e.currentTarget.id)}>a</div>",
    )]);
}

/// Each handler has its own element, also one inside another's.
#[test]
fn the_current_target_of_an_element_is_not_that_of_the_one_around_it() {
    COMPONENT.assert_mistakes(vec![(
        "<form on:click=@{(dom.MouseEvent e) => e.currentTarget.reset()}>\n<input aria-label=\"a\" on:click=@{(dom.MouseEvent e) => «e.currentTarget.reset»()} />\n</form>",
        T014::NoSuchMember { ty: "dom.HTMLInputElement", name: "reset" }.into(),
        "<form on:click=@{(dom.MouseEvent e) => e.currentTarget.reset()}>\n<input aria-label=\"a\" on:click=@{(dom.MouseEvent e) => e.currentTarget.select()} />\n</form>",
    )]);
}

/// The function doesn't know which element it's for, and neither does `target` in a handler: it's whatever was hit.
#[test]
fn elsewhere_the_target_of_an_event_is_anything_or_nothing() {
    COMPONENT.assert_mistakes(vec![
        (
            "function void typed(dom.InputEvent e) { dom.HTMLInputElement input = «e.currentTarget» }\n<input aria-label=\"a\" on:input=@{typed} />",
            mismatch("dom.EventTarget?", "dom.HTMLInputElement"),
            "function void typed(dom.InputEvent e) { dom.EventTarget? input = e.currentTarget }\n<input aria-label=\"a\" on:input=@{typed} />",
        ),
        (
            "<input aria-label=\"a\" on:input=@{(dom.InputEvent e) => { dom.HTMLInputElement input = «e.target» }} />",
            mismatch("dom.EventTarget?", "dom.HTMLInputElement"),
            "<input aria-label=\"a\" on:input=@{(dom.InputEvent e) => { if (e.target is dom.HTMLInputElement) { log.info(\"a\", typed: e.target.value) } }} />",
        ),
    ]);
}
