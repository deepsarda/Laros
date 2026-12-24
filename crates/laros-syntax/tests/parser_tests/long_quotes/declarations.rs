//! Codes that quote a declaration, or a part of one other than its type.

use laros_diagnostics::Code;

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) const ROWS: &[Row] = &[
    row(
        Code::S020,
        File,
        "export «@NAME» function void f() { }\n",
        "expected a declaration, found `QUOTE`",
        "Write `@NAME` before `export`.",
    ),
    row(
        Code::S032,
        Body,
        "number «NAME»\n",
        "`QUOTE` has no starting value",
        "Give it one, like number NAME = 0.",
    ),
    row(
        Code::S067,
        File,
        "number a = 1 «⟦number⟧ NAME = 2»\n",
        "`QUOTE` starts another declaration on this line, and nothing ends the one before it: a line break or a `;` does",
        "Put `QUOTE` on a line of its own, or write `;` before it.",
    ),
    row(
        Code::S085,
        Body,
        "save «NAME»\n",
        "`QUOTE` has no starting value",
        "Give it one: write `= value` after `QUOTE`.",
    ),
    row(
        Code::S100,
        File,
        "function void «NAME»()\n",
        "`QUOTE` has no body",
        "Write its body after its header, between `{` and `}`.",
    ),
    row(
        Code::S102,
        File,
        "⟦void⟧ «NAME»\n",
        "`QUOTE` can't have the type `void`: there would be nothing to put in it",
        "Write the type of the value it holds, or remove `QUOTE`.",
    ),
    row(
        Code::S103,
        File,
        "function «NAME»() { }\n",
        "`QUOTE` has no return type",
        "Write it before the name, like `function void NAME()`.",
    ),
    row(
        Code::S103,
        Body,
        "xs.map((«NAME») => 1)\n",
        "`QUOTE` has no type",
        "Write it before the name, like `string NAME`.",
    ),
    row(
        Code::S106,
        File,
        "number «TYPENAME» = 1\n",
        "constant names start with a lowercase letter",
        "Rename `QUOTE` to `veryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongType`.",
    ),
    row(
        Code::S108,
        File,
        "component Card(«{ title, NAME }») { <p>a</p> }\n",
        "`QUOTE` can't stand in for a parameter, which is a type and a name",
        "Write a parameter for each prop, like `component Card(string title, string NAME)`.",
    ),
    row(
        Code::S109,
        File,
        "cookie string a «= CALLS»\n",
        "a cookie is a type and a name, so it can't have a default value",
        "Remove `QUOTE`.",
    ),
    row(
        Code::S110,
        Body,
        "xs.map((«@check(CALLS)» number x) => x)\n",
        "a parameter of a lambda takes no attributes",
        "Remove `QUOTE`. A record's fields take attributes, so a record can hold a value that needs one.",
    ),
    row(
        Code::S111,
        File,
        "tag «TYPENAME»⟦()⟧\n",
        "the parentheses of `QUOTE` have nothing in them",
        "Write `TYPENAME` without them.",
    ),
    row(
        Code::S115,
        File,
        "«@check(CALLS)»\n",
        "`QUOTE` has no declaration after it",
        "Remove it, or write the declaration it belongs to after it.",
    ),
    row(
        Code::S118,
        File,
        "store S {\n  mut number n = 0\n  «n = CALLS»\n}\n",
        "a store holds values and functions, so `QUOTE` can't stand in it",
        "Move it into a function of the store.",
    ),
    row(
        Code::S156,
        File,
        "«NAME» void f() { }\n",
        "Laros has no `QUOTE`",
        "Write a function, like function void f() { … }.",
    ),
    // With a short name it's quoted as `number a(…)`.
    row(
        Code::S156,
        File,
        "«number NAME»(number a) { }\n",
        "Laros has no `QUOTE`",
        "Write a function, like function number NAME(number a) { … }.",
    ),
    row(
        Code::S177,
        File,
        "record «NAME» { string a }\n",
        "record names start with an uppercase letter",
        "Rename `QUOTE` to `VeryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongName`.",
    ),
    row(
        Code::S179,
        File,
        "⟦function «TYPENAME»({ title }: Props)⟧ { return <p>@{title}</p> }\n",
        "`QUOTE` is a component, written as in React",
        "Write `component TYPENAME(… title) { … }`, with each prop's type from `Props`, its markup in the body and no `return`.",
    ),
    row(
        Code::S188,
        File,
        "impl R {\n  function void f(«self: TYPE», number n) { }\n}\n",
        "`QUOTE` isn't written as a parameter",
        "Leave it out: a method in an `impl` has `self` already. Anywhere else, write a type and a name, like `Todo todo`.",
    ),
];

#[test]
fn an_error_in_a_very_long_declaration_quotes_100_characters_of_it() {
    assert_rows(ROWS);
}
