//! Codes that quote a type, or a declaration for its type.

use laros_diagnostics::{
    NoteId,
    messages::{
        S032, S073, S074, S104, S105, S112, S113, S114, S140, S150, S151, S152, S153, S172, S174,
        S175,
    },
};

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(
            S032 {
                declaration: "a",
                start: "TYPE a",
                value: "[]",
            },
            Body,
            "«TYPE» ⟦a⟧\n",
        ),
        row(
            S073 {
                found: "QUOTE",
                name: "List",
            },
            File,
            "List<«NAME»\n",
        ),
        row(S074 { word: "QUOTE" }, Body, "«TYPE»\ncount = 0\n"),
        row(
            S104 {
                found: "QUOTE",
                fix: NoteId::WriteType.with(["TYPE a"]),
            },
            File,
            "«a: TYPE»\n",
        ),
        row(
            S104 {
                found: "QUOTE",
                fix: NoteId::WriteType.with(["number NAME"]),
            },
            File,
            "x = («NAME: number»): number => a\n",
        ),
        row(
            S105 {
                found: "QUOTE",
                right: "TYPE",
            },
            File,
            "«TYPE⟦??⟧» a = null\n",
        ),
        row(
            S112 {
                found: "QUOTE",
                name: "Data",
            },
            File,
            "session Data«<TYPE>»\n",
        ),
        row(
            S112 {
                found: "<string>",
                name: "TYPENAME",
            },
            File,
            "session «TYPENAME»⟦<string>⟧\n",
        ),
        row(
            S113 {
                types: "QUOTE",
                name: "Box",
            },
            File,
            "x = Box«<TYPE>» { value: 1 }\n",
        ),
        row(
            S114 {
                kind: NoteId::AStore,
                fix: NoteId::RemoveIt.with(["QUOTE"]),
            },
            File,
            "store S«<TYPENAME>» { mut number n = 1 }\n",
        ),
        row(
            S140 { types: "QUOTE" },
            File,
            "x = if (a) b\n  «<TYPENAME>»(c) else d\n",
        ),
        row(
            S150 {
                found: "QUOTE",
                example: "number a",
            },
            File,
            "«NAME» number a = 3\n",
        ),
        row(
            S151 {
                word: "QUOTE",
                right: "mut TYPE count",
            },
            Body,
            "⟦«TYPE» mut⟧ count = []\n",
        ),
        row(
            S152 {
                found: "QUOTE",
                fix: NoteId::WriteType.with(["List<TYPE>"]),
            },
            File,
            "«TYPE[]» x = []\n",
        ),
        row(
            S153 {
                found: "QUOTE",
                why: NoteId::PipesJoinTypesInUnions,
                fix: NoteId::DeclareItLike.with(["union Value = string | TYPE", "Value"]),
            },
            File,
            "«string|TYPE» x = 1\n",
        ),
        row(
            S172 {
                found: "QUOTE",
                fix: NoteId::DeclareItLike.with(["record Value { TYPE a }", "Value"]),
            },
            File,
            "function void f(«{ a: TYPE }» user) { }\n",
        ),
        row(
            S172 {
                found: "QUOTE",
                fix: NoteId::DeclareItLike
                    .with(["record Value { string first; TYPE second }", "Value"]),
            },
            File,
            "function void f(«[string, TYPE]» user) { }\n",
        ),
        row(
            S174 {
                name: "QUOTE",
                fix: NoteId::WriteType.with(["number NAME = 1"]),
            },
            File,
            "⟦number «NAME»: number⟧ = 1\n",
        )
        .safe("number NAME"),
        row(
            S175 {
                fix: NoteId::MoveFieldsIntoARecord.with(["record UserData { TYPE items }"]),
            },
            File,
            "interface User {\n  function void f()\n  «TYPE items»\n}\n",
        ),
    ]
}

#[test]
fn an_error_in_a_very_long_type_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
