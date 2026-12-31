//! Whether a page fits where its layouts put it: "the page's top is checked where that layout's `@{children}` stands"
//! (Compiler → 20. The parse-back check → A page inside its layouts: `layout_fit`). The everyday mistakes stand in
//! `pages_in_layouts.txt` of `laros-test-support`.

use laros_diagnostics::messages::{F059, H003, S208, T023};
use laros_test_support::fuzz::in_time;

use crate::routes::{Told, assert_errors, says};

const ROOT: &str = "routes/layout.lr";
const SHOP: &str = "routes/(shop)/layout.lr";
const TEAS: &str = "routes/(shop)/teas/page.lr";
const CUPS: &str = "routes/(shop)/cups/page.lr";
const HOME: &str = "routes/page.lr";

/// The error in the layout `Root`, whose `<p>` can't hold what `component` starts with.
fn no_paragraph(component: &str, tag: &str) -> Told {
    let message = H003::ParagraphAroundAUse {
        what: format!("The `<{tag}>` that `{component}` starts with"),
        around: "the `<p>` that `Root` puts it in",
        paragraph: "the `<p>` in `Root`",
        component,
    };
    says(ROOT, "children", message)
}

/// The error in the layout at `ROOT`, where `what` stands in a link that `around` has already.
fn link_in_a_link(what: &str, around: &str) -> Told {
    let does = "ends that one too early";
    says(ROOT, "children", H003::OneInAnother { what, around, does })
}

/// "Each is reported once", however many pages the layout stands around.
#[test]
fn a_layout_that_does_not_fit_in_the_one_above_is_one_error_for_all_its_pages() {
    let files = [
        (ROOT, "layout Root(Markup children) { <p>@{children}</p> }"),
        (
            SHOP,
            "layout Shop(Markup children) { <section>@{children}</section> }",
        ),
        (TEAS, "page Teas() { <b>Teas</b> }"),
        (CUPS, "page Cups() { <b>Cups</b> }"),
    ];
    assert_errors(&files, &[no_paragraph("Shop", "section")]);
}

#[test]
fn each_page_that_does_not_fit_is_named_where_only_it_does_not() {
    let files = [
        (ROOT, "layout Root(Markup children) { <p>@{children}</p> }"),
        (HOME, "page Home() { <b>Home</b> }"),
        ("routes/teas/page.lr", "page Teas() { <h1>Teas</h1> }"),
    ];
    assert_errors(&files, &[no_paragraph("Teas", "h1")]);
}

/// `not-found.lr` and `forbidden.lr` show in the layouts of their folder, as a page does.
#[test]
fn a_page_for_what_is_not_there_is_checked_in_its_layout() {
    for path in ["routes/not-found.lr", "routes/forbidden.lr"] {
        let files = [
            (ROOT, "layout Root(Markup children) { <p>@{children}</p> }"),
            (path, "page Nothing() { <h1>Nothing here</h1> }"),
        ];
        assert_errors(&files, &[no_paragraph("Nothing", "h1")]);
    }
}

/// A layout's `<span>` changes nothing about the link around it. A cell of a table does: a browser opens a new link in
/// it and leaves the one outside open.
#[test]
fn a_layout_in_between_hides_what_is_around_it_only_where_a_browser_starts_over() {
    let root = (
        ROOT,
        "layout Root(Markup children) { <a href=\"https://tea.example\">@{children}</a> }",
    );
    let teas = (
        TEAS,
        "page Teas() {\n  <b>Teas</b>\n  <i><a href=\"https://cups.example\">Cups</a></i>\n}",
    );
    let span = (
        SHOP,
        "layout Shop(Markup children) { <span>@{children}</span> }",
    );
    let expected = link_in_a_link("The `<a>` in `Teas`", "the `<a>` that `Root` puts it in");
    assert_errors(&[root, span, teas], &[expected]);

    let cell = "layout Shop(Markup children) { <table><tbody><tr><td>@{children}</td></tr></tbody></table> }";
    assert_errors(&[root, (SHOP, cell), teas], &[]);
}

/// The elements that count are those of the component that shows the `children`, too.
#[test]
fn a_page_is_checked_in_the_component_that_its_layout_hands_it_to() {
    let files = [
        (
            ROOT,
            "\
import { Shell } from \"~/ui/shell.component\"
layout Root(Markup children) {
  <Shell><b>@{children}</b></Shell>
}",
        ),
        (
            "ui/shell.component.lr",
            "component Shell(Markup children) { <a href=\"https://tea.example\">@{children}</a> }",
        ),
        (
            HOME,
            "page Home() { <i><a href=\"https://cups.example\">Cups</a></i> }",
        ),
    ];
    let expected = link_in_a_link("The `<a>` in `Home`", "the `<a>` that `Shell` puts it in");
    assert_errors(&files, &[expected]);
}

/// What a page or a layout has wrong by itself is told there, and not again for the two together.
#[test]
fn a_mistake_inside_a_page_or_a_layout_is_no_second_one_where_they_meet() {
    let own = |file| {
        let message = H003::Paragraph {
            what: "This `<div>`",
            around: "the `<p>` around it",
            it: "the `<div>`",
            paragraph: "the `<p>`",
        };
        says(file, "div", message)
    };
    let files = [
        (
            ROOT,
            "layout Root(Markup children) {\n  <p><div>x</div></p>\n  <main>@{children}</main>\n}",
        ),
        (HOME, "page Home() { <p><div>x</div></p> }"),
    ];
    assert_errors(&files, &[own(ROOT), own(HOME)]);

    let empty = [
        (ROOT, "layout Root(Markup children) { <p>@{children}</p> }"),
        (HOME, ""),
    ];
    let (what, example) = ("page", "page Home() { <h1>Hello</h1> }");
    assert_errors(&empty, &[says(HOME, "", F059 { what, example })]);
}

#[test]
fn pages_that_fit_in_all_their_layouts_have_no_error() {
    let files = [
        (
            ROOT,
            "layout Root(Markup children) {\n  <header>Tea</header>\n  <main>@{children}</main>\n}",
        ),
        (
            SHOP,
            "layout Shop(Markup children) { <table><tbody>@{children}</tbody></table> }",
        ),
        (TEAS, "page Teas() { <tr><td><p>Teas</p></td></tr> }"),
        (
            HOME,
            "page Home() {\n  <h1>Home</h1>\n  <form><input name=\"a\" aria-label=\"a\" /></form>\n}",
        ),
        (
            "routes/not-found.lr",
            "page Nothing() { <h1>Nothing here</h1> }",
        ),
    ];
    assert_errors(&files, &[]);
}

/// The markup of such a layout has no end, and the check of its pages has one.
#[test]
fn a_layout_that_shows_itself_is_checked_to_the_end() {
    let component = "Root";
    let rows = [
        // The types wait until the layout has its `children`.
        (
            "<div><Root /></div>",
            says(ROOT, "children", S208::NoChildren {}),
        ),
        (
            "<main>@{children}</main>\n  <div><Root /></div>",
            says(ROOT, "Root", T023::MissingChildren { component }),
        ),
    ];
    for (markup, expected) in rows {
        let root = format!("layout Root(Markup children) {{\n  {markup}\n}}");
        let files = [(ROOT, &*root), (HOME, "page Home() {\n  <p>Hi</p>\n}")];
        in_time("a layout that shows itself", &root, || {
            assert_errors(&files, &[expected]);
        });
    }
}
