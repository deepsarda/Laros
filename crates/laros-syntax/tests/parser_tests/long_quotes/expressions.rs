//! Codes that quote an expression, a statement or an arm.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S072, S106, S201},
};

use super::super::Entry::{Body, File, MatchArms};
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(
            S020::Comma {
                place: NoteId::AfterWord.with(["QUOTE"]),
            },
            File,
            "f(«NAME»⟦⟧ a)\n",
        )
        .safe(","),
        row(S072::ToDo {}, File, "«a + CALLS»\n"),
        row(
            S106::Uppercase {
                kind: NoteId::ACase,
                right: "VeryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongName",
            },
            MatchArms,
            "«NAME»(r) => 1\n_ => 2\n",
        ),
        row(
            S201::NameAloneInAMap { name: "QUOTE" },
            Body,
            "x = { «NAMETWICE» }\n",
        ),
    ]
}

#[test]
fn an_error_in_a_very_long_expression_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
