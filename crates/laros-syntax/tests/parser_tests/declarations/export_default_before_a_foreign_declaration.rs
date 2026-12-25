//! `export default` before a declaration of another language: `export default class User { … }`, and
//! the same with `abstract class`, `enum`, `type` and `interface`. Those words are one mistake with
//! what follows them, a declaration as TypeScript exports it, so it's one error with the advice of the
//! declaration itself, and its `export` where the file takes one: "what the advice already writes is
//! no error of its own" (Language specification → Declarations → The order of parts). An interface that
//! only holds fields has the error that it has without them, over both.

use laros_diagnostics::messages::S156;

use super::holds_only_fields;
use crate::around::{assert_none, differs};
use crate::{Diag, EXPORTS, diag};

/// The one error over `words`, which start at `start` with `export default` and end with the
/// declaration's own.
fn has_no(start: usize, words: &str, instead: &str) -> Diag {
    diag(
        S156 {
            word: words,
            fix: format!("Write {instead}."),
        },
        start..start + words.len(),
        words,
    )
}

const RECORD_AND_IMPL: &str =
    "a record, like record User { … } for its data, and impl User { … } for its methods";
const INTERFACE: &str = "an interface, like interface Shape { … } for its methods, and impl Shape for … { … } for each \
     type that has them";

/// The words of the declaration, what follows them, and the advice, which has `export` after its `like` in
/// a file that takes one.
const DECLARATIONS: [(&str, &str, &str); 14] = [
    ("class", "User { }", RECORD_AND_IMPL),
    ("class", "User { name: string }", RECORD_AND_IMPL),
    (
        "class",
        "User {\n  private name = \"a\";\n\n  constructor(name) {\n    this.name = name;\n  }\n\n  greet() { return `Hi ${this.name}`; }\n}",
        RECORD_AND_IMPL,
    ),
    ("class", "User extends Base { }", RECORD_AND_IMPL),
    (
        "class",
        "User\n  extends Base\n  implements Named { }",
        RECORD_AND_IMPL,
    ),
    (
        "class",
        "User<T> { value: T }",
        "a record, like record User<T> { … } for its data, and function … name<T>(User<T> user) { … } \
         for each of its methods",
    ),
    ("abstract class", "Shape { }", INTERFACE),
    (
        "abstract class",
        "Shape {\n  abstract area(): number;\n}",
        INTERFACE,
    ),
    ("abstract class", "Shape extends Base { }", INTERFACE),
    (
        "enum",
        "Color { Red, Green }",
        "a union, like union Color = Red | Green",
    ),
    (
        "type",
        "User = { name: string }",
        "a record, like record User { … }",
    ),
    ("type", "Id = string", "a newtype, like newtype Id(string)"),
    ("type", "Shape = A | B", "a union, like union Shape = A | B"),
    (
        "type",
        "Page<T> = { rows: T[] }",
        "a record, like record Page<T> { … }",
    ),
];

const FILES: [&str; 5] = [
    "§\nrecord R { string s }\n",
    "import { a } from \"./a\"\n§\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
    "component C() { <p>a</p> }\n§\ncomponent D() { <C /> }\n",
    "record R { string s }\n§",
];

#[test]
fn a_foreign_declaration_exported_by_default_is_one_error_with_its_own_advice() {
    let mut wrong = Vec::new();
    for file in FILES {
        for (word, rest, instead) in DECLARATIONS {
            let words = format!("export default {word}");
            for (entry, export) in EXPORTS {
                let instead = instead.replacen("like ", &format!("like {export}"), 1);
                wrong.extend(differs(
                    (entry, file),
                    &format!("{words} {rest}"),
                    &format!("{export}record User {{ string name }}"),
                    |start| has_no(start, &words, &instead),
                ));
            }
        }
    }
    assert_none(&wrong, FILES.len() * DECLARATIONS.len() * EXPORTS.len());
}

#[test]
fn an_interface_of_fields_exported_by_default_is_one_error_over_both() {
    let mut wrong = Vec::new();
    let interfaces = [
        "User { name: string }",
        "User {\n  name: string;\n  age?: number;\n}",
        "User<T> { name: string; rows: T[] }",
        "User extends Base { name: string }",
    ];
    for file in FILES {
        for interface in interfaces {
            let written = format!("export default interface {interface}");
            for (entry, export) in EXPORTS {
                let right = format!("{export}record User {{ string name }}");
                wrong.extend(differs((entry, file), &written, &right, |start| {
                    holds_only_fields(start, &written)
                }));
            }
        }
    }
    assert_none(&wrong, FILES.len() * interfaces.len() * EXPORTS.len());
}
