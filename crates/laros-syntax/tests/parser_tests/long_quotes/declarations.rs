//! Codes that quote a declaration, or a part of one other than its type.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{
        S020, S032, S067, S085, S100, S102, S103, S106, S108, S109, S110, S111, S115, S118, S156,
        S179, S188,
    },
};

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(
            S020 {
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
        row(
            S067::AnotherItem {
                word: "QUOTE",
                what: NoteId::AnotherDeclaration,
            },
            File,
            "number a = 1 «number NAME = 2»\n",
        ),
        row(S085 { name: "QUOTE" }, Body, "save «NAME»\n"),
        row(S100 { name: "QUOTE" }, File, "function void «NAME»()\n"),
        row(S102 { name: "QUOTE" }, File, "⟦void⟧ «NAME»\n"),
        row(
            S103 {
                name: "QUOTE",
                what: NoteId::ReturnType,
                fix: NoteId::WriteItBeforeTheName.with(["function void NAME()"]),
            },
            File,
            "function «NAME»() { }\n",
        ),
        row(
            S103 {
                name: "QUOTE",
                what: NoteId::Type,
                fix: NoteId::WriteItBeforeTheName.with(["string NAME"]),
            },
            Body,
            "xs.map((«NAME») => 1)\n",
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
            S118 {
                found: "QUOTE",
                fix: NoteId::MoveToAStoreFunction,
            },
            File,
            "store S {\n  mut number n = 0\n  «n = CALLS»\n}\n",
        ),
        row(
            S156 {
                word: "QUOTE",
                fix: NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void f() { … }"),
                ]),
            },
            File,
            "«NAME» void f() { }\n",
        ),
        // With a short name it's quoted as `number a(…)`.
        row(
            S156 {
                word: "QUOTE",
                fix: NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function number NAME(number a) { … }"),
                ]),
            },
            File,
            "«number NAME»(number a) { }\n",
        ),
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
    ]
}

#[test]
fn an_error_in_a_very_long_declaration_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
