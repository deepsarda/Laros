//! `lang` and `dir` on `<html>` come from the app's language, which `app.config.lr` names (API reference → 13.2, `<html>`
//! and `<body>` in the root layout).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T026, T029};

use crate::clauses::assert_errors_beside;

const ROOT: &str = "routes/layout.lr";
const PAGE: &str = "routes/page.lr";

fn from_the_settings(attribute: &str) -> Vec<Message> {
    vec![T026::FromTheSettings { attribute }.into()]
}

#[test]
fn the_root_layout_does_not_write_it() {
    let rows = vec![
        (
            ROOT,
            "layout Root(Markup children) {\n  <html «lang»=\"en\">\n    <body>@{children}</body>\n  </html>\n}",
            from_the_settings("lang"),
        ),
        (
            ROOT,
            "layout Root(Markup children) {\n  <html class=\"app\" «dir»=\"rtl\">\n    <body>@{children}</body>\n  </html>\n}",
            from_the_settings("dir"),
        ),
        (
            ROOT,
            "\
layout Root(Markup children) {
  local mut string language = \"en\"
  <html «lang»=@{language}>
    <body><button on:click=@{() => language = \"hi\"}>Hindi</button> @{children}</body>
  </html>
}",
            from_the_settings("lang"),
        ),
        (
            ROOT,
            "layout Root(Markup children) {\n  <html class=\"app\">\n    <body>@{children}</body>\n  </html>\n}",
            vec![],
        ),
    ];
    assert_errors_beside(&[], |_| String::new(), rows);
}

/// As in a file of HTML. Both tags have to go, and what's written on them goes too.
#[test]
fn a_page_that_writes_the_whole_document_has_the_errors_of_its_tags_alone() {
    let only_the_root_layout = |tag: &str| T029::OnlyInTheRootLayout { tag }.into();
    let rows = vec![(
        PAGE,
        "page Home() {\n  <«html» lang=\"en\">\n    <«body»><h1>Hello</h1></body>\n  </html>\n}",
        vec![only_the_root_layout("html"), only_the_root_layout("body")],
    )];
    assert_errors_beside(&[], |_| String::new(), rows);
}

/// "These check the `lang` attributes you write": a part in another language says so.
#[test]
fn a_part_in_another_language_does() {
    let rows = vec![
        (PAGE, "page Home() { <p lang=\"hi\">नमस्ते</p> }", vec![]),
        (
            PAGE,
            "page Home() { <blockquote lang=\"ar\" dir=\"rtl\">سلام</blockquote> }",
            vec![],
        ),
        (
            ROOT,
            "layout Root(Markup children) {\n  <html>\n    <body><p lang=\"hi\">नमस्ते</p> @{children}</body>\n  </html>\n}",
            vec![],
        ),
    ];
    assert_errors_beside(&[], |_| String::new(), rows);
}
