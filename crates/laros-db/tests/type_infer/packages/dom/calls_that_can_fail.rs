//! Which calls of the browser can fail: `dom` follows the rule for a package's calls whole, "except on an interface the
//! `dom` binding marks `@nothrow`", which only changes or reads the page (API reference → 12.6 → Which calls can fail).

use laros_diagnostics::messages::{T014, T019};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::super::{dropped, needs_an_action, still_in_result};
use super::{COMPONENT, FUNCTION, HANDLER, mismatch};

fn on_plain_value(found: &'static str) -> Says {
    T019::OnPlainValue { found }.into()
}

/// "Drawing on a 2D canvas (`CanvasRenderingContext2D`, `Path2D`), an element's classes (`classList`), style, attributes,
/// focus, blur and scroll, `history.back()` and `forward()`, and an event's `preventDefault()` and `stopPropagation()`."
const NEVER_FAIL: [&str; 22] = [
    "box.classList.add(\"open\")",
    "box.classList.remove(\"open\")",
    "box.style.setProperty(\"color\", \"red\")",
    "box.setAttribute(\"hidden\", \"\")",
    "box.removeAttribute(\"hidden\")",
    "box.focus()",
    "box.blur()",
    "box.scrollIntoView()",
    "box.scrollTo(0, 9)",
    "box.scrollBy(0, 9)",
    "dom.window.scrollTo(0, 9)",
    "dom.window.scrollBy(0, 9)",
    "dom.scrollTo(0, 9)",
    "dom.history.back()",
    "dom.history.forward()",
    "event.preventDefault()",
    "event.stopPropagation()",
    "ctx.fillRect(0, 0, 9, 9)",
    "ctx.fillText(\"a\", 0, 9)",
    "path.moveTo(0, 9)",
    "path.lineTo(9, 9)",
    // An input has it from what's an element of HTML and one of SVG.
    "input.focus()",
];

#[test]
fn a_call_that_only_changes_the_page_gives_its_value_and_takes_no_question_mark() {
    let with_a_canvas = InProject {
        before: "\
function Result<void, JsError> change(dom.HTMLElement box, dom.Event event, dom.CanvasRenderingContext2D ctx, dom.Path2D path, dom.HTMLInputElement input) {",
        ..FUNCTION
    };
    let marked = NEVER_FAIL.map(|call| format!("«{call}?»"));
    let rows = NEVER_FAIL.iter().zip(&marked);
    with_a_canvas.assert_mistakes(
        rows.map(|(&call, marked)| (marked.as_str(), on_plain_value("void"), call))
            .collect(),
    );
}

/// What such a call reads is there right away too.
#[test]
fn a_call_that_only_reads_the_page_gives_its_value() {
    FUNCTION.assert_types(&[
        (
            "string? link = box.getAttribute(\"href\")",
            &[
                "box: dom.HTMLElement",
                "\"href\": string",
                "box.getAttribute(\"href\"): string?",
                "Ok(): Result<void, JsError>",
            ],
        ),
        (
            "boolean open = box.classList.contains(\"open\")",
            &[
                "box: dom.HTMLElement",
                "box.classList: dom.DOMTokenList",
                "\"open\": string",
                "box.classList.contains(\"open\"): boolean",
                "Ok(): Result<void, JsError>",
            ],
        ),
    ]);
}

/// "Everything else in a body where calls are waited for gives a `Result`: the network, storage, permissions, devices, the
/// clipboard."
#[test]
fn every_other_call_has_to_say_what_happens_when_it_fails() {
    FUNCTION.assert_mistakes(vec![
        (
            "dom.WebSocket socket = «dom.WebSocket(\"wss://example.com\")»",
            still_in_result("dom.WebSocket"),
            "dom.WebSocket socket = dom.WebSocket(\"wss://example.com\")?",
        ),
        (
            "«dom.navigator.clipboard.writeText(\"a\")»",
            dropped(),
            "dom.navigator.clipboard.writeText(\"a\")?",
        ),
        (
            "string copied = «dom.navigator.clipboard.readText()»",
            still_in_result("string"),
            "string copied = dom.navigator.clipboard.readText()?",
        ),
        (
            "«dom.document.exitFullscreen()»",
            dropped(),
            "dom.document.exitFullscreen()?",
        ),
        // Of the history, only `back` and `forward` never fail, and of an element, only what's on the list.
        ("«dom.history.go(-1)»", dropped(), "dom.history.back()"),
        ("«box.remove()»", dropped(), "box.remove()?"),
        ("«box.click()»", dropped(), "box.click()?"),
    ]);
}

/// "Typed exactly as TypeScript's `lib.dom.d.ts` types it", which knows the element of each tag.
#[test]
fn a_call_with_a_tags_name_gives_the_element_of_that_tag() {
    FUNCTION.assert_mistakes(vec![
        (
            "«dom.document.createElement(\"p\")»",
            dropped(),
            "dom.document.createElement(\"p\")?",
        ),
        (
            "dom.HTMLParagraphElement text = «dom.document.createElement(\"p\")»",
            still_in_result("dom.HTMLParagraphElement"),
            "dom.HTMLParagraphElement text = dom.document.createElement(\"p\")?",
        ),
        (
            "dom.HTMLHeadingElement? first = «dom.document.querySelector(\"h1\")»",
            still_in_result("dom.HTMLHeadingElement?"),
            "dom.HTMLHeadingElement? first = dom.document.querySelector(\"h1\")?",
        ),
        (
            "dom.HTMLInputElement? around = «box.closest(\"a\")?»",
            mismatch("dom.HTMLAnchorElement?", "dom.HTMLInputElement?"),
            "dom.HTMLAnchorElement? around = box.closest(\"a\")?",
        ),
        // Any other name can be any element of a page, and any other selector any element at all.
        (
            "dom.HTMLInputElement own = «dom.document.createElement(\"my-box\")?»",
            mismatch("dom.HTMLElement", "dom.HTMLInputElement"),
            "dom.HTMLElement own = dom.document.createElement(\"my-box\")?",
        ),
        (
            "dom.Element? first = «dom.document.querySelector(\".name\")»",
            still_in_result("dom.Element?"),
            "dom.Element? first = dom.document.querySelector(\".name\")?",
        ),
    ]);
    // TypeScript lets the code say which element that is.
    FUNCTION
        .assert_right(&["dom.HTMLInputElement? first = dom.document.querySelector(\".name\")?"]);
}

/// "Reading a property never fails", and neither does setting one.
#[test]
fn a_property_is_no_call_so_it_takes_no_question_mark() {
    FUNCTION.assert_mistakes(vec![(
        "string title = «dom.document.title?»",
        T019::OnField {}.into(),
        "string title = dom.document.title",
    )]);
}

/// "Its value, directly. A throw panics the part, which shows its fallback."
#[test]
fn where_nobody_waits_every_call_gives_its_value() {
    HANDLER.assert_mistakes(vec![
        (
            "dom.Text text = «dom.document.createTextNode(\"a\")?»",
            on_plain_value("dom.Text"),
            "dom.Text text = dom.document.createTextNode(\"a\")",
        ),
        (
            "«dom.window.print()?»",
            on_plain_value("void"),
            "dom.window.print()",
        ),
    ]);
    // The callback is a handler of the component.
    HANDLER.assert_right(&[
        "dom.navigator.geolocation.getCurrentPosition((dom.GeolocationPosition here) => log.info(\"a\", v: here.coords.latitude))",
    ]);
}

/// A canvas is asked for its context by the name of it, and has none where the browser can't draw.
#[test]
fn an_effect_draws_on_a_canvas() {
    COMPONENT.assert_mistakes(vec![
        (
            "ref dom.HTMLCanvasElement canvas\neffect { «canvas.getContext(\"2d\").fillRect»(0, 0, 40, 40) }\n<canvas ref=@{canvas}></canvas>",
            T014::NullableReceiver { inner: "dom.CanvasRenderingContext2D", name: "fillRect" }.into(),
            "ref dom.HTMLCanvasElement canvas\neffect { canvas.getContext(\"2d\")?.fillRect(0, 0, 40, 40) }\n<canvas ref=@{canvas}></canvas>",
        ),
        (
            "ref dom.HTMLCanvasElement canvas\neffect {\n  dom.CanvasRenderingContext2D ctx = «canvas.getContext(\"2d\")»\n  ctx.fillRect(0, 0, 40, 40)\n}\n<canvas ref=@{canvas}></canvas>",
            mismatch("dom.CanvasRenderingContext2D?", "dom.CanvasRenderingContext2D"),
            "ref dom.HTMLCanvasElement canvas\neffect {\n  dom.CanvasRenderingContext2D? ctx = canvas.getContext(\"2d\")\n  ctx?.fillRect(0, 0, 40, 40)\n}\n<canvas ref=@{canvas}></canvas>",
        ),
    ]);
}

/// "A compile error: run it as an action. As a `mount`'s value it gives an `Async<T, JsError>`."
#[test]
fn a_promise_in_a_handler_runs_as_an_action_or_in_a_mount() {
    let as_an_action = "\
ref dom.HTMLAudioElement audio
Action<void, void, JsError> play = action(() => audio.play())
<audio ref=@{audio}></audio>
<button on:click=@{() => play.run()}>Play</button>";
    let shown = |call, run| needs_an_action(call, "Action<void, void, JsError>", run);
    COMPONENT.assert_mistakes(vec![
        (
            "ref dom.HTMLAudioElement audio\n<audio ref=@{audio}></audio>\n<button on:click=@{() => «audio.play()»}>Play</button>",
            shown("audio.play", "() => audio.play()"),
            as_an_action,
        ),
        (
            "<button on:click=@{() => { «dom.navigator.clipboard.writeText(\"a\")» }}>Copy</button>",
            shown(
                "dom.navigator.clipboard.writeText",
                "() => dom.navigator.clipboard.writeText(\"a\")",
            ),
            "Action<void, void, JsError> copy = action(() => dom.navigator.clipboard.writeText(\"a\"))\n<button on:click=@{() => copy.run()}>Copy</button>",
        ),
        (
            "effect { «dom.document.exitFullscreen()» }\n<p>a</p>",
            shown(
                "dom.document.exitFullscreen",
                "() => dom.document.exitFullscreen()",
            ),
            "mount Async<string, JsError> copied = dom.navigator.clipboard.readText()\n<p>a</p>",
        ),
    ]);
}
