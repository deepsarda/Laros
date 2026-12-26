//! Codes that quote markup, or code inside it.

use laros_diagnostics::{
    NoteId,
    messages::{S021, S060, S061, S082, S122, S183, S185, S191},
};

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(
            S021 {
                open: "QUOTE",
                close: NoteId::CloseStartTag,
            },
            Body,
            "«⟦<⟧NAME»\n",
        ),
        row(S061::Named { name: "QUOTE" }, Body, "<p>⟦</«NAME»>⟧</p>\n").not_safe(""),
        row(S082 { name: "QUOTE" }, Body, "⟦<«NAME»⟧>\n"),
        row(
            S060 {
                address: "QUOTE",
                what: NoteId::AnOpenParen,
                right: "url(\"/NAME(1).png\")",
            },
            File,
            "component C() {\n  <p>x</p>\n  style { p { background: «url(/NAME(1).png)»; } }\n}\n",
        ),
        row(
            S122 {
                name: "",
                open: "QUOTE",
            },
            Body,
            "<«NAME»>a⟦</>⟧\n",
        )
        .safe("</NAME>"),
        row(
            S191::TwoPairs { value: "QUOTE" },
            Body,
            "<p>@{⟦{ «CALLS» }⟧}</p>\n",
        )
        .not_safe("CALLS"),
        row(
            S183 {
                address: "QUOTE",
                right: "url(\"https://example.com/NAME\")",
            },
            File,
            "component C() {\n  <p>x</p>\n  style { p { background: «https://example.com/NAME»; } }\n}\n",
        ),
        row(
            S185 {
                found: "QUOTE",
                property: "OTHER",
            },
            File,
            "component C() {\n  <p>x</p>\n  style { p { background: «url(var(‹--NAME›))»; } }\n}\n",
        ),
    ]
}

#[test]
fn an_error_in_very_long_markup_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
