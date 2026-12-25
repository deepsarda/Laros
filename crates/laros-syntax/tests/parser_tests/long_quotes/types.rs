//! Codes that quote a type, or a declaration for its type.

use laros_diagnostics::Code;

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) const ROWS: &[Row] = &[
    row(
        Code::S032,
        Body,
        "«TYPE» ⟦a⟧\n",
        "`a` has no starting value",
        "Give it one, like TYPE a = [].",
    ),
    row(
        Code::S073,
        File,
        "List<«NAME»\n",
        "`QUOTE` isn't a type: at the start of a statement, `List <` opens type arguments, never a comparison",
        "Write the comparison where its value is used: after `=`, in a condition, or as an argument.",
    ),
    row(
        Code::S074,
        Body,
        "«TYPE»\ncount = 0\n",
        "`QUOTE` declares nothing: its line ends before the name",
        "Write the name on the same line, like `TYPE total = 0`.",
    ),
    row(
        Code::S104,
        File,
        "«a: TYPE»\n",
        "`QUOTE` is in TypeScript's order: in Laros the type comes first",
        "Write `TYPE a`.",
    ),
    row(
        Code::S104,
        File,
        "x = («NAME: number»): number => a\n",
        "`QUOTE` is in TypeScript's order: in Laros the type comes first",
        "Write `number NAME`.",
    ),
    row(
        Code::S105,
        File,
        "«TYPE⟦??⟧» a = null\n",
        "`QUOTE` has a `?` too many: a type takes one",
        "Write `TYPE?`.",
    ),
    row(
        Code::S112,
        File,
        "session Data«<TYPE>»\n",
        "only a type's name goes here, so `QUOTE` can't follow it",
        "Write `Data` alone.",
    ),
    row(
        Code::S112,
        File,
        "session «TYPENAME»⟦<string>⟧\n",
        "only a type's name goes here, so `<string>` can't follow it",
        "Write `TYPENAME` alone.",
    ),
    row(
        Code::S113,
        File,
        "x = Box«<TYPE>» { value: 1 }\n",
        "a record is built by its name alone, so `QUOTE` can't stand between `Box` and its fields",
        "Declare the value with its type instead, like `Box<TYPE> value = Box { … }`.",
    ),
    row(
        Code::S114,
        File,
        "store S«<TYPENAME>» { mut number n = 1 }\n",
        "a store takes no type parameters",
        "Remove `QUOTE`.",
    ),
    row(
        Code::S140,
        File,
        "x = if (a) b\n  «<TYPENAME>»(c) else d\n",
        "`QUOTE` can't stand here: type arguments go right after a function's name",
        "Call the function by its name, like `name<TYPENAME>(…)`, or remove `QUOTE`.",
    ),
    row(
        Code::S150,
        File,
        "«NAME» number a = 3\n",
        "`QUOTE` isn't a type, and a declaration starts with its type",
        "Write it like `number a`.",
    ),
    row(
        Code::S151,
        Body,
        "⟦«TYPE» mut⟧ count = []\n",
        "a value can't be declared with `QUOTE`",
        "Write `mut TYPE count`.",
    ),
    row(
        Code::S152,
        File,
        "«TYPE[]» x = []\n",
        "`QUOTE` is how TypeScript writes this type",
        "Write `List<TYPE>`.",
    ),
    row(
        Code::S153,
        File,
        "«string|TYPE» x = 1\n",
        "`QUOTE` isn't a type: `|` joins types only where a `union` is declared",
        "Declare it at the file's top level, like `union Value = string | TYPE`, and write `Value` here.",
    ),
    row(
        Code::S172,
        File,
        "function void f(«{ a: TYPE }» user) { }\n",
        "`QUOTE` isn't a type: a record is declared, and has a name",
        "Declare it at the file's top level, like `record Value { TYPE a }`, and write `Value` here.",
    ),
    row(
        Code::S172,
        File,
        "function void f(«[string, TYPE]» user) { }\n",
        "`QUOTE` isn't a type: a record is declared, and has a name",
        "Declare it at the file's top level, like `record Value { string first; TYPE second }`, and write `Value` here.",
    ),
    row(
        Code::S174,
        File,
        "⟦number «NAME»: number⟧ = 1\n",
        "the type of `QUOTE` is written twice",
        "Write `number NAME = 1`.",
    )
    .safe("number NAME"),
    row(
        Code::S175,
        File,
        "interface User {\n  function void f()\n  «TYPE items»\n}\n",
        "An `interface` only holds functions in Laros, and this one has fields",
        "Move its fields into a record, like `record UserData { TYPE items }`.",
    ),
];

#[test]
fn an_error_in_a_very_long_type_quotes_100_characters_of_it() {
    assert_rows(ROWS);
}
