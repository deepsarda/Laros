//! Codes that quote a declaration, or a part of one other than its type.

use laros_diagnostics::{
    NoteId,
    messages::{
        S020, S032, S085, S100, S102, S103, S106, S108, S109, S110, S111, S115, S179, S188, S198,
        S202,
    },
};

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(
            S020::WithAdvice {
                expected: NoteId::ADeclaration,
                found: NoteId::Quoted.with(["QUOTE"]),
                fix: NoteId::WriteItBefore.with(["@NAME", "export"]),
            },
            File,
            "export «@NAME» function void f() { }\n",
        ),
        row(
            S032 {
                declaration: "QUOTE",
                start: "number NAME",
                value: "0",
            },
            Body,
            "number «NAME»\n",
        ),
        row(S085 { name: "QUOTE" }, Body, "save «NAME»\n"),
        row(S100 { name: "QUOTE" }, File, "function void «NAME»()\n"),
        row(S102 { name: "QUOTE" }, File, "⟦void⟧ «NAME»\n"),
        row(
            S103::FunctionWithAValue { name: "QUOTE" },
            File,
            "function «NAME»() { return 1 }\n",
        ),
        row(
            S103::Lambda { name: "QUOTE" },
            Body,
            "xs.map(«NAME» => 1)\n",
        ),
        row(
            S106::Lowercase {
                kind: NoteId::AVariable,
                right: "veryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongType",
            },
            File,
            "number «TYPENAME» = 1\n",
        ),
        row(
            S108::Parameter {
                found: "QUOTE",
                fix: NoteId::WriteAParameterForEach
                    .with(["component Card(string title, string NAME)"]),
            },
            File,
            "component Card(«{ title, NAME }») { <p>a</p> }\n",
        ),
        row(
            S109 {
                kind: NoteId::ACookie,
                what: NoteId::ADefaultValue,
                fix: NoteId::RemoveIt.with(["QUOTE"]),
            },
            File,
            "cookie string a «= CALLS»\n",
        ),
        row(
            S110 {
                of: NoteId::ALambda,
                attribute: "QUOTE",
            },
            Body,
            "xs.map((«@check(CALLS)» number x) => x)\n",
        ),
        row(S111 { name: "QUOTE" }, File, "tag «TYPENAME»⟦()⟧\n").safe(""),
        row(S115 { found: "QUOTE" }, File, "«@check(CALLS)»\n").not_safe(""),
        row(
            S202::ParenthesesAfterAName {
                kind: "component",
                name: "QUOTE",
            },
            File,
            "component «TYPENAME»⟦⟧ { <p>a</p> }\n",
        )
        .safe("()"),
        row(
            S106::Uppercase {
                kind: NoteId::ARecord,
                right: "VeryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongName",
            },
            File,
            "record «NAME» { string a }\n",
        ),
        row(
            S179 {
                name: "QUOTE",
                kind: NoteId::AComponent,
                right: "component TYPENAME(… title)",
                moved: NoteId::EachTypeFrom.with(["Props"]),
                rest: "",
            },
            File,
            "⟦function «TYPENAME»({ title }: Props)⟧ { return <p>@{title}</p> }\n",
        ),
        row(
            S188 { found: "QUOTE" },
            File,
            "impl R {\n  function void f(«self: TYPE», number n) { }\n}\n",
        ),
        row(
            S198::Limit { name: "QUOTE" },
            File,
            "function void f<«TYPENAME» ⟦extends { string a }⟧>(number n) { }\n",
        ),
    ]
}

#[test]
fn an_error_in_a_very_long_declaration_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
