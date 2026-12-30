//! A mistake in markup, after an edit (Compiler → 20. The parse-back check → Queries, and what an edit rebuilds): it's
//! found again where it moved, without a check of the correct markup beside it, and it's gone once it's mended.

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::H003;

use crate::after_an_edit::{Edit, Files, NEW_MARKUP, OTHER_MARKUP, Said, assert_edits_of_markup};
use crate::markup_checked_again::NOTE;

const HELP: &str = "routes/help/page.lr";

/// Two pages hand markup to `Note`, which puts it in a `<p>`. One of them hands it a list.
const NOTES: &Files = &[
    NOTE,
    (
        HELP,
        "\
import { Note } from \"~/components/note.component\"

page Help() {
  <Note>Prices are monthly.</Note>
  <Note><ul><li>Cancel at any time.</li></ul></Note>
}
",
    ),
    (
        "routes/contact/page.lr",
        "\
import { Note } from \"~/components/note.component\"

page Contact() {
  <section><Note>Write to <b>us</b>.</Note></section>
}
",
    ),
    (
        "routes/about/page.lr",
        "\
page About() {
  <p>We sell plans.</p>
}
",
    ),
];

/// The `<ul>` of `Help`, in the `<p>` of `Note`.
fn list_in_note() -> Said {
    let message = H003::Paragraph {
        what: NoteId::ThisElement.with(["ul"]),
        around: NoteId::PutsItIn.with(["p", "Note"]),
        it: NoteId::TheElement.with(["ul"]),
        paragraph: NoteId::TheElementIn.with(["p", "Note"]),
    };
    (HELP, "<Note><«ul»>", message.into())
}

#[test]
fn another_element_around_what_a_component_is_handed_checks_who_hands_it_markup() {
    const HANDED: &[&str] = &["fit_checks"];
    assert_edits_of_markup(
        NOTES,
        &[list_in_note()],
        &[
            Edit {
                path: NOTE.0,
                from: "<p class=\"note\">@{children}</p>",
                to: "<div class=\"note\">@{children}</div>",
                runs: vec![
                    ("Note", OTHER_MARKUP),
                    ("", &["unfit_in"]),
                    ("Help", HANDED),
                    ("Contact", HANDED),
                ],
                equal: &[],
                says: vec![],
            },
            Edit {
                path: NOTE.0,
                from: "@{children}",
                to: "<b>Note:</b> @{children}",
                runs: vec![
                    ("Note", OTHER_MARKUP),
                    ("", &["unfit_in"]),
                    ("Help", HANDED),
                    ("Contact", HANDED),
                ],
                equal: &[],
                says: vec![list_in_note()],
            },
            Edit {
                path: NOTE.0,
                from: "class=\"note\"",
                to: "class=\"note small\"",
                runs: vec![("Note", &["written_markup"])],
                equal: &[],
                says: vec![list_in_note()],
            },
        ],
    );
}

#[test]
fn a_mistake_at_a_use_is_found_again_where_it_moved() {
    assert_edits_of_markup(
        NOTES,
        &[list_in_note()],
        &[
            Edit {
                path: HELP,
                from: "page Help",
                to: "<!-- What people ask. -->\npage Help",
                runs: vec![],
                equal: &[],
                says: vec![list_in_note()],
            },
            // The body is another one, so its error is made again. That needs none of the other pages.
            Edit {
                path: HELP,
                from: "Prices are monthly.",
                to: "Prices are monthly, and\n  you pay at the end.",
                runs: vec![("Help", &["written_markup", "fit_checks"])],
                equal: &[],
                says: vec![list_in_note()],
            },
        ],
    );
}

const TOTALS: &str = "components/totals.component.lr";
const CART: &str = "routes/cart/page.lr";

/// `Total` has a mistake of its own, and `Count` in the same file has none.
const CART_WITH_A_MISTAKE: &Files = &[
    (
        TOTALS,
        "\
component Total(number amount) {
  <p>In all <div>@{amount}</div></p>
}

component Count(number n, Markup unit = <b>items</b>) {
  <p>@{n} @{unit}</p>
}
",
    ),
    (
        CART,
        "\
import { Count, Total } from \"~/components/totals.component\"

page Cart() {
  <section><Count n=@{2} /></section>
  <p>Now: <Total amount=@{5} /></p>
}
",
    ),
];

/// The `<div>` of `Total`, in its own `<p>`.
fn div_in_total() -> Said {
    let message = H003::Paragraph {
        what: NoteId::ThisElement.with(["div"]),
        around: NoteId::AroundIt.with(["p"]),
        it: NoteId::TheElement.with(["div"]),
        paragraph: NoteId::TheElement.with(["p"]),
    };
    (TOTALS, "In all <«div»>", message.into())
}

/// The `<p>` that `Total` starts with, in the one of `Cart`. It's only said once `Total` has no mistake of its own.
fn total_in_cart() -> Said {
    let message = H003::OneInAnother {
        what: NoteId::StartsWith.with([NoteId::Element.with(["p"]), "Total".into()]),
        around: NoteId::AroundIt.with(["p"]),
        does: NoteId::EndsTheOuterOne,
    };
    (CART, "Now: <«Total» ", message.into())
}

#[test]
fn a_mistake_in_a_component_is_found_again_where_it_moved() {
    assert_edits_of_markup(
        CART_WITH_A_MISTAKE,
        &[div_in_total()],
        &[
            Edit {
                path: TOTALS,
                from: "component Total",
                to: "<!-- What it costs. -->\ncomponent Total",
                runs: vec![],
                equal: &[],
                says: vec![div_in_total()],
            },
            // The statement moves the number in the `<div>` to another place in the body's list.
            Edit {
                path: TOTALS,
                from: "component Total(number amount) {",
                to: "component Total(number amount) {\n  number most = 9",
                runs: vec![("Total", &["written_markup", "markup_shape", "parse_back"])],
                equal: &["Total"],
                says: vec![div_in_total()],
            },
            Edit {
                path: TOTALS,
                from: "<p>@{n} ",
                to: "<p>Of @{n} ",
                runs: vec![("Count", OTHER_MARKUP), ("", &["unfit_in"])],
                equal: &[],
                says: vec![div_in_total()],
            },
            // A new component in front of both.
            Edit {
                path: TOTALS,
                from: "component Total(number amount) {",
                to: "component Tax(number amount) {\n  <p>@{amount}</p>\n}\n\ncomponent Total(number amount) {",
                runs: vec![("Tax", NEW_MARKUP)],
                equal: &[],
                says: vec![div_in_total()],
            },
        ],
    );
}

#[test]
fn a_component_without_its_mistake_is_checked_again_where_it_is_used() {
    assert_edits_of_markup(
        CART_WITH_A_MISTAKE,
        &[div_in_total()],
        &[Edit {
            path: TOTALS,
            from: "<div>@{amount}</div>",
            to: "<b>@{amount}</b>",
            runs: vec![
                ("Total", NEW_MARKUP),
                ("", &["unfit_in"]),
                ("Cart", &["fit_checks"]),
            ],
            equal: &[],
            says: vec![total_in_cart()],
        }],
    );
}

#[test]
fn the_markup_of_a_props_default_is_checked_with_its_component() {
    let in_the_default = H003::Paragraph {
        what: NoteId::ThisElement.with(["ul"]),
        around: NoteId::AroundIt.with(["p"]),
        it: NoteId::TheElement.with(["ul"]),
        paragraph: NoteId::TheElement.with(["p"]),
    };
    assert_edits_of_markup(
        CART_WITH_A_MISTAKE,
        &[div_in_total()],
        &[
            Edit {
                path: TOTALS,
                from: "<b>items</b>",
                to: "<b class=\"unit\">pieces</b>",
                runs: vec![("Count", &["written_markup"])],
                equal: &[],
                says: vec![div_in_total()],
            },
            Edit {
                path: TOTALS,
                from: "<b>items</b>",
                to: "<p>items<ul></ul></p>",
                runs: vec![("Count", NEW_MARKUP), ("", &["unfit_in"])],
                equal: &[],
                says: vec![
                    div_in_total(),
                    (TOTALS, "items<«ul»>", in_the_default.into()),
                ],
            },
        ],
    );
}
