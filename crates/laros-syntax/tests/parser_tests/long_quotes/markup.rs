//! Codes that quote markup, or code inside it.

use laros_diagnostics::{
    NoteId,
    messages::{
        S021, S024, S025, S031, S060, S061, S078, S082, S084, S092, S097, S121, S122, S159, S183,
        S185, S191,
    },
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
        row(
            S024 {
                text: "QUOTE",
                fix: NoteId::PutInATagOrAString
                    .with(["These are the words of NAME", "These are the words of NAME"]),
            },
            File,
            "page P() {\n  «These are the words of NAME»\n}\n",
        ),
        row(
            S025 {
                found: "QUOTE",
                word: "an @if",
                missing: NoteId::ParensAroundCondition,
                fix: NoteId::WriteIt.with(["@if (NAME) {"]),
                text: "@if",
                escaped: "\\@if",
            },
            Body,
            "<p>«⟦@if⟧ NAME» { a }</p>\n",
        ),
        row(
            S025 {
                found: "QUOTE",
                word: "an @if",
                missing: NoteId::ParensAroundCondition,
                fix: NoteId::WriteIt.with(["@if (a == CALLS) {"]),
                text: "@if",
                escaped: "\\@if",
            },
            Body,
            "<p>«⟦@if⟧ a == CALLS» { a }</p>\n",
        ),
        row(
            S025 {
                found: "QUOTE",
                word: "a @catch",
                missing: NoteId::ParensAroundParameters,
                fix: NoteId::WriteIt.with(["@catch (NAME, ctx) {"]),
                text: "@catch",
                escaped: "\\@catch",
            },
            Body,
            "<Boundary>«⟦@catch⟧ NAME» { x }</Boundary>\n",
        ),
        row(
            S025 {
                found: "QUOTE",
                word: "an else",
                missing: NoteId::ItsBraces,
                fix: NoteId::WriteIt.with(["else { … }"]),
                text: "else",
                escaped: "@{\"else\"}",
            },
            Body,
            "<p>@if (a) { b } «⟦else⟧ CALLS»</p>\n",
        ),
        row(
            S025 {
                found: "QUOTE",
                word: "an else if",
                missing: NoteId::ItsIf,
                fix: NoteId::WriteIt.with(["else if (NAME) { … }"]),
                text: "else",
                escaped: "@{\"else\"}",
            },
            Body,
            "<p>@if (a) { b } «⟦else⟧ (NAME)» { c }</p>\n",
        ),
        row(
            S031 { found: "QUOTE" },
            Body,
            "<h1>@{ «x = CALLS»; x }</h1>\n",
        ),
        row(S061 { name: "QUOTE" }, Body, "<p>⟦</«NAME»>⟧</p>\n"),
        row(S078 { found: "QUOTE" }, Body, "<a «{...CALLS}»>hi</a>\n"),
        row(S082 { name: "QUOTE" }, Body, "⟦<«NAME»⟧>\n"),
        row(
            S084 {
                name: "QUOTE",
                outer: "p",
            },
            Body,
            "<p>⟦<«NAME»⟧></p>\n",
        ),
        row(S092 { found: "QUOTE" }, Body, "<p>@{ «CALLS»\n y }</p>\n"),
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
            S097 { found: "QUOTE" },
            File,
            "page P() {\n  head { «1 + CALLS» }\n}\n",
        ),
        row(
            S121 {
                name: "QUOTE",
                fix: NoteId::WriteOneName.with(["NAME"]),
            },
            Body,
            "<«svg:NAME» />\n",
        ),
        row(
            S122 {
                name: "",
                open: "QUOTE",
            },
            Body,
            "<«NAME»>a⟦</>⟧\n",
        ),
        row(
            S191::TwoPairs { value: "QUOTE" },
            Body,
            "<p>@{⟦{ «CALLS» }⟧}</p>\n",
        )
        .not_safe("CALLS"),
        // Any word may follow an `@` in text, so what's after this one is read for a short way.
        row(
            S159 {
                word: "QUOTE",
                fix: NoteId::WriteInstead.with(["@if (!CALLS) { … }"]),
            },
            Body,
            "<p>«@unless» (CALLS) { <b>a</b> }</p>\n",
        )
        .while_its_short(),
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
