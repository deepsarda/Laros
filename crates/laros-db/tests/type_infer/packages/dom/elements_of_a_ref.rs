//! "A `ref`'s type must be its element's interface or a wider one" (API reference → 12.6 The `dom` module).

use crate::programs::Says;

use super::{COMPONENT, mismatch};

/// What's said of a `ref` that takes `takes` on an element that's an `element`.
fn on_another(element: &'static str, takes: &'static str) -> Says {
    mismatch(element, takes)
}

#[test]
fn a_ref_has_the_type_of_its_element() {
    COMPONENT.assert_mistakes(vec![
        (
            "ref dom.HTMLInputElement box\n<div ref=@{«box»}>a</div>",
            on_another("dom.HTMLDivElement", "dom.HTMLInputElement"),
            "ref dom.HTMLDivElement box\n<div ref=@{box}>a</div>",
        ),
        (
            "ref dom.HTMLButtonElement box\n<input aria-label=\"a\" ref=@{«box»} />",
            on_another("dom.HTMLInputElement", "dom.HTMLButtonElement"),
            "ref dom.HTMLInputElement box\n<input aria-label=\"a\" ref=@{box} />",
        ),
        // The browser has no type of its own for some elements.
        (
            "ref dom.HTMLDivElement box\n<section ref=@{«box»}>a</section>",
            on_another("dom.HTMLElement", "dom.HTMLDivElement"),
            "ref dom.HTMLElement box\n<section ref=@{box}>a</section>",
        ),
        (
            "ref dom.HTMLElement box\n<svg viewBox=\"0 0 1 1\" ref=@{«box»}></svg>",
            on_another("dom.SVGSVGElement", "dom.HTMLElement"),
            "ref dom.SVGSVGElement box\n<svg viewBox=\"0 0 1 1\" ref=@{box}></svg>",
        ),
        (
            "ref dom.HTMLInputElement box\n<my-box ref=@{«box»}></my-box>",
            on_another("dom.HTMLElement", "dom.HTMLInputElement"),
            "ref dom.HTMLElement box\n<my-box ref=@{box}></my-box>",
        ),
        // One under a branch can be missing, and is an element all the same.
        (
            "mut boolean open = false\nref dom.HTMLInputElement? box\n<button on:click=@{() => open = true}>a</button>\nif (open) { <div ref=@{«box»}>a</div> }",
            on_another("dom.HTMLDivElement", "dom.HTMLInputElement?"),
            "mut boolean open = false\nref dom.HTMLInputElement? box\n<button on:click=@{() => open = true}>a</button>\nif (open) { <input aria-label=\"a\" ref=@{box} /> }",
        ),
    ]);
}

#[test]
fn a_ref_may_have_a_wider_type_than_its_element() {
    COMPONENT.assert_right(&[
        "ref dom.HTMLElement box\n<div ref=@{box}>a</div>",
        "ref dom.Element box\n<div ref=@{box}>a</div>",
        "ref dom.Node box\n<div ref=@{box}>a</div>",
        "ref dom.HTMLMediaElement sound\n<audio ref=@{sound}></audio>",
        "ref dom.SVGElement dot\n<svg viewBox=\"0 0 1 1\"><circle r=\"1\" ref=@{dot} /></svg>",
    ]);
}

/// An `<a>` in an `<svg>` is another element than one in a paragraph.
#[test]
fn a_link_is_one_type_in_html_and_another_in_svg() {
    COMPONENT.assert_right(&[
        "ref dom.HTMLAnchorElement link\n<p><a href=\"/\" ref=@{link}>a</a></p>",
        "ref dom.SVGAElement link\n<svg viewBox=\"0 0 1 1\"><a href=\"/\" ref=@{link}><circle r=\"1\" /></a></svg>",
    ]);
    COMPONENT.assert_mistakes(vec![(
        "ref dom.HTMLButtonElement link\n<p><a href=\"/\" ref=@{«link»}>a</a></p>",
        on_another("dom.HTMLAnchorElement", "dom.HTMLButtonElement"),
        "ref dom.HTMLAnchorElement link\n<p><a href=\"/\" ref=@{link}>a</a></p>",
    )]);
}
