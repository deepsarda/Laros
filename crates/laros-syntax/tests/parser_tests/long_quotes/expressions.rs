//! Codes that quote an expression, a statement or an arm.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S067, S068, S072, S077, S106, S145, S149, S154, S155},
};

use super::super::Entry::{Body, File, MatchArms};
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(
            S020 {
                expected: NoteId::EitherQuoted.with([",", ")"]),
                found: NoteId::Quoted.with(["QUOTE"]),
                fix: NoteId::AddHere.with([NoteId::EitherQuoted.with([",", ")"])]),
            },
            File,
            "f(a⟦⟧ «NAME»)\n",
        ),
        row(
            S067::AnotherItem {
                word: "QUOTE",
                what: NoteId::AnotherStatement,
            },
            File,
            "f() «f(NAME)»\n",
        ),
        row(
            S068 {
                fix: NoteId::SpreadInList.with(["NAME"]),
            },
            File,
            "x = [⟦...«NAME»⟧, 1]\n",
        ),
        row(
            S068 {
                fix: NoteId::SpreadInCall.with(["CALLS"]),
            },
            File,
            "x = g(1, ⟦...«CALLS»⟧)\n",
        ),
        row(S072::ToDo {}, File, "«a + CALLS»\n"),
        row(S077 { found: "QUOTE" }, Body, "«* CALLS»\ng()\n"),
        row(
            S106::Uppercase {
                kind: NoteId::ACase,
                right: "VeryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongName",
            },
            MatchArms,
            "«NAME»(r) => 1\n_ => 2\n",
        ),
        row(
            S145 {
                found: "QUOTE",
                parameters: "()",
                body: "NAME",
            },
            File,
            "x = () «NAME»\n",
        ),
        row(
            S149 {
                word: "new",
                fix: NoteId::CallTheClassName.with(["", "TYPENAME(1)"]),
            },
            File,
            "x = ⟦new⟧ «TYPENAME»(1)\n",
        ),
        row(
            S149 {
                word: "new",
                fix: NoteId::WriteInstead.with(["QUOTE"]),
            },
            File,
            "x = ⟦new⟧ «Todo { a: CALLS }.b»\n",
        ),
        row(
            S149 {
                word: "as",
                fix: NoteId::NoCast.with(["QUOTE"]),
            },
            File,
            "x = c «⟦as⟧ TYPE»\n",
        ),
        row(
            S149 {
                word: "in",
                fix: NoteId::TestWhatHasIt.with(["CALLS", "a"]),
            },
            File,
            "x = a ⟦in⟧ «CALLS»\n",
        ),
        row(
            S149 {
                word: "not in",
                fix: NoteId::TestThatNoneHas.with(["list", "CALLS"]),
            },
            File,
            "x = «CALLS» ⟦not in⟧ list\n",
        ),
        row(
            S149 {
                word: "typeof",
                fix: NoteId::TestTheTypeWithIs.with(["CALLS"]),
            },
            File,
            "x = ⟦typeof⟧ «CALLS»\n",
        ),
        row(S154 { found: "QUOTE" }, Body, "«[CALLS]» = 1\n"),
        row(
            S155 {
                found: "QUOTE",
                before: "OTHER",
                tested: "CALLS",
            },
            Body,
            "«‹CALLS›?.b» = 1\n",
        ),
    ]
}

#[test]
fn an_error_in_a_very_long_expression_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
