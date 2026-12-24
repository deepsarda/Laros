//! Codes that quote an expression, a statement or an arm.

use laros_diagnostics::Code;

use super::super::Entry::{Body, File, MatchArms};
use super::{Row, assert_rows, row};

pub(super) const ROWS: &[Row] = &[
    row(
        Code::S020,
        File,
        "f(a «NAME»)\n",
        "expected `,` or `)`, found `QUOTE`",
        "Add `,` or `)` here.",
    ),
    row(
        Code::S020,
        Body,
        "if «⟦f⟧(NAME)» { b() }\n",
        "expected `(`, found `f`",
        "Write `if (f(NAME)) { … }` instead.",
    ),
    row(
        Code::S020,
        Body,
        "while «NAME» { b() }\n",
        "expected `(`, found `QUOTE`",
        "Write `while (NAME) { … }` instead.",
    ),
    row(
        Code::S023,
        MatchArms,
        "1 => ⟦@{⟧«CALLS»}\n",
        "an arm's value is code already, so @{ } isn't needed here",
        "Write the value itself: 1 => CALLS.",
    ),
    row(
        Code::S067,
        File,
        "f() «⟦f⟧(NAME)»\n",
        "`QUOTE` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does",
        "Put `QUOTE` on a line of its own, or write `;` before it.",
    ),
    row(
        Code::S068,
        File,
        "x = [⟦...«NAME»⟧, 1]\n",
        "`...` isn't valid Laros code",
        "To join lists, write NAME.appendedAll(more). To add one item, write NAME.appended(item).",
    ),
    row(
        Code::S068,
        File,
        "x = g(1, ⟦...«CALLS»⟧)\n",
        "`...` isn't valid Laros code",
        "Write each argument, or let the function take a list and pass CALLS.",
    ),
    row(
        Code::S072,
        File,
        "«a + CALLS»\n",
        "a file's top level holds declarations and setup statements, so `QUOTE` can't stand here",
        "Move it into the component or function that uses it.",
    ),
    row(
        Code::S077,
        Body,
        "«* CALLS»\ng()\n",
        "`QUOTE` can't start a statement",
        "Remove it, or complete the statement it belongs to.",
    ),
    row(
        Code::S142,
        MatchArms,
        "«NAME»(r) => 1\n_ => 2\n",
        "`QUOTE` isn't a case: a case's name starts with an uppercase letter",
        "Write it as its union declares it, like `VeryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongName`.",
    ),
    row(
        Code::S145,
        File,
        "x = () «NAME»\n",
        "a lambda's parameters are followed by `=>`, and here `QUOTE` follows them",
        "Write () => NAME.",
    ),
    row(
        Code::S146,
        MatchArms,
        "A => «return CALLS»\n_ => c()\n",
        "`QUOTE` is a statement, which an arm holds only in braces",
        "Put it in braces, like: => { return CALLS }",
    ),
    row(
        Code::S147,
        MatchArms,
        "A => 5 «CALLS»\n_ => c()\n",
        "an arm without braces holds one thing, and `QUOTE` is left over",
        "Remove it, or put all the arm holds in braces, each statement on a line of its own.",
    ),
    row(
        Code::S149,
        File,
        "x = ⟦new⟧ «TYPENAME»(1)\n",
        "Laros has no `new`",
        "Call the class's name: TYPENAME(1).",
    ),
    row(
        Code::S149,
        File,
        "x = ⟦new⟧ «Todo { a: CALLS }.b»\n",
        "Laros has no `new`",
        "Write `QUOTE` instead.",
    ),
    row(
        Code::S149,
        File,
        "x = c «⟦as⟧ TYPE»\n",
        "Laros has no `as`",
        "Remove `QUOTE` where the value has that type. To test whether it does, use `is` or `match`.",
    ),
    row(
        Code::S149,
        File,
        "x = a ⟦in⟧ «CALLS»\n",
        "Laros has no `in`",
        "Write CALLS.has(a). In a text, write CALLS.includes(a).",
    ),
    row(
        Code::S149,
        File,
        "x = «CALLS» ⟦not in⟧ list\n",
        "Laros has no `not in`",
        "Write !list.has(CALLS). In a text, write !list.includes(CALLS).",
    ),
    row(
        Code::S149,
        File,
        "x = ⟦typeof⟧ «CALLS»\n",
        "Laros has no `typeof`",
        "To test the type of a value, use `is`, like: CALLS is string",
    ),
    row(
        Code::S154,
        Body,
        "«[CALLS]» = 1\n",
        "`QUOTE` can't be assigned to",
        "Assign to a variable, or to a field or an item of one, like `todos[0].done = true`.",
    ),
    row(
        Code::S155,
        Body,
        "«‹CALLS›?.b» = 1\n",
        "`QUOTE` can't be assigned to: where `OTHER` is `null`, there's nothing to change",
        "Test the value first, like `if (CALLS != null)`, and write `.` there.",
    ),
    row(
        Code::S173,
        Body,
        "if (a ⟦=⟧ «CALLS») { }\n",
        "`=` gives a variable a value. It doesn't compare",
        "Write a == CALLS.",
    ),
    row(
        Code::S173,
        File,
        "x = g(a ⟦=⟧ «CALLS»)\n",
        "a named argument takes `:`, not `=`",
        "Write a: CALLS.",
    ),
    row(
        Code::S173,
        File,
        "x = Todo { «NAME» ⟦=⟧ 1 }\n",
        "a field takes `:`, not `=`",
        "Write NAME: 1.",
    )
    .safe(":"),
    row(
        Code::S173,
        File,
        "x = a ⟦=⟧ «CALLS»\n",
        "an assignment has no value of its own, so nothing can use it here",
        "Write a = CALLS on a line of its own, and use `a` here.",
    ),
    row(
        Code::S176,
        Body,
        "if (⟦let «NAME» = find()⟧) { }\n",
        "a condition can't declare a variable",
        "Declare `QUOTE` on the line above, and test it here.",
    ),
];

#[test]
fn an_error_in_a_very_long_expression_quotes_100_characters_of_it() {
    assert_rows(ROWS);
}
