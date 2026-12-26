//! A `union` beside every other declaration, and `enum` and `case` as names of your own (Language
//! specification → Types → Unions, and Lexical structure → Names).

use crate::{Entry, check};

/// `union Color = Red | Green` right below and right above every other declaration, with its members on
/// one line or on lines of their own.
#[test]
fn a_union_beside_another_declaration_has_no_error() {
    let others = [
        "import { a } from \"./a\"",
        "record User { A a }",
        "record User {\n  A a\n  B b\n}",
        "union Shape = Circle(number radius) | Square",
        "union Shape =\n  | Circle\n  | Square",
        "interface Named {\n  function string name()\n}",
        "newtype Id(string)",
        "function void f() { g() }",
        "number n = 1",
        "List<string> l = []",
        "component A(Color c) { <p>a</p> }",
    ];
    let unions = [
        "union Color = Red | Green",
        "union Color = Red",
        "union Color<T> = Red(T value) | Green",
        "union Color =\n  | Red\n  | Green",
        "union Color = Red |\n  Green",
        "union Color = Red | type User | string",
    ];
    for other in others {
        for union in unions {
            for (above, below) in [(other, union), (union, other)] {
                if below.starts_with("import") {
                    continue; // Imports come first.
                }
                for gap in ["\n", "\n\n"] {
                    let input = format!("{above}{gap}{below}\n");
                    let checked = check(Entry::File, &input);
                    assert_eq!(checked.diags, [], "{input:?}");
                    assert_eq!(checked.root().children().count(), 2, "{input:?}");
                }
            }
        }
    }
}

/// "The words aren't keywords, so this is only for one that starts a declaration, with a name after it."
#[test]
fn enum_and_case_are_names_where_no_enum_stands() {
    let input = concat!(
        "enum = 1\n",
        "case = enum + 2\n",
        "enum.case(1)\n",
        "f(case: enum)\n",
        "number case = 1\n",
        "x = [enum, case]\n",
        "x = Todo { case: 1, enum: 2 }\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.root().children().count(), 7);
}
