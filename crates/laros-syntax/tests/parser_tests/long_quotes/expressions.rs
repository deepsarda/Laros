//! Codes that quote an expression, a statement or an arm.

use laros_diagnostics::{
    NoteId,
    messages::{
        S020, S023, S067, S068, S072, S077, S142, S145, S146, S147, S149, S154, S155, S173, S176,
    },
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
            S020 {
                expected: NoteId::Quoted.with(["("]),
                found: NoteId::Quoted.with(["f"]),
                fix: NoteId::WriteInstead.with(["if (f(NAME)) { … }"]),
            },
            Body,
            "if «f(NAME)» { b() }\n",
        ),
        row(
            S020 {
                expected: NoteId::Quoted.with(["("]),
                found: NoteId::Quoted.with(["QUOTE"]),
                fix: NoteId::WriteInstead.with(["while (NAME) { … }"]),
            },
            Body,
            "while «NAME» { b() }\n",
        ),
        row(
            S023 {
                arrow: "1",
                value: "=> CALLS",
            },
            MatchArms,
            "1 => ⟦@{⟧«CALLS»}\n",
        ),
        row(
            S067 {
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
        row(
            S072 {
                found: "QUOTE",
                fix: NoteId::MoveIntoWhatUsesIt,
            },
            File,
            "«a + CALLS»\n",
        ),
        row(S077 { found: "QUOTE" }, Body, "«* CALLS»\ng()\n"),
        row(
            S142 {
                name: "QUOTE",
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
            S146 { statement: "QUOTE" },
            MatchArms,
            "A => «return CALLS»\n_ => c()\n",
        ),
        row(
            S147 {
                found: "QUOTE",
                fix: NoteId::RemoveItOrPutAllInBraces,
            },
            MatchArms,
            "A => 5 «CALLS»\n_ => c()\n",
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
        row(
            S173::Test {
                fix: NoteId::WriteAComparison.with(["a", "CALLS"]),
            },
            Body,
            "if (a ⟦=⟧ «CALLS») { }\n",
        ),
        row(
            S173::Argument {
                fix: NoteId::WriteAColon.with(["a", "CALLS"]),
            },
            File,
            "x = g(a ⟦=⟧ «CALLS»)\n",
        ),
        row(
            S173::Field {
                fix: NoteId::WriteAColon.with(["NAME", "1"]),
            },
            File,
            "x = Todo { «NAME» ⟦=⟧ 1 }\n",
        )
        .safe(":"),
        row(
            S173::InsideAValue {
                fix: NoteId::AssignAbove.with(["a", "=", "CALLS"]),
            },
            File,
            "x = a ⟦=⟧ «CALLS»\n",
        ),
        row(
            S176 { name: "QUOTE" },
            Body,
            "if (⟦let «NAME» = find()⟧) { }\n",
        ),
    ]
}

#[test]
fn an_error_in_a_very_long_expression_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
