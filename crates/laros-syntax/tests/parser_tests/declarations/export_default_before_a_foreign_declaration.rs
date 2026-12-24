//! `export default` before a declaration of another language: `export default class User { … }`, and
//! the same with `abstract class`, `enum`, `type` and `interface`. Those words are one mistake with
//! what follows them, a declaration as TypeScript exports it, so it's one error with the advice of the
//! declaration itself, and its `export`: "what the advice already writes is no error of its own" (Language
//! specification → Declarations → The order of parts).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// The one error over `words`, which start at `start` with `export default` and end with the
/// declaration's own.
fn has_no(start: usize, words: &str, instead: &str) -> Diag {
    diag(
        Code::S156,
        start..start + words.len(),
        words,
        &format!("Laros has no `{words}`"),
        &format!("Write {instead}."),
    )
}

/// The one error over `written`, an interface whose first field is `field`, from `export` on.
fn holds_fields(start: usize, written: &str, field: &str, record: &str) -> Diag {
    diag(
        Code::S175,
        start..start + written.len(),
        written,
        &format!("an interface holds only functions, and `{field}` is a field"),
        &format!("Write `export {record}`."),
    )
}

const RECORD_AND_IMPL: &str =
    "a record, like export record User { … } for its data, and impl User { … } for its methods";
const INTERFACE: &str = "an interface, like export interface Shape { … } for its methods, and impl Shape for … { … } for each \
     type that has them";

/// The words of the declaration, what follows them, and the advice.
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
        "a record, like export record User<T> { … } for its data, and function … name<T>(User<T> user) { … } \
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
        "a union, like export union Color = Red | Green",
    ),
    (
        "type",
        "User = { name: string }",
        "a record, like export record User { … }",
    ),
    (
        "type",
        "Id = string",
        "a newtype, like export newtype Id(string)",
    ),
    (
        "type",
        "Shape = A | B",
        "a union, like export union Shape = A | B",
    ),
    (
        "type",
        "Page<T> = { rows: T[] }",
        "a record, like export record Page<T> { … }",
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
            wrong.extend(differs(
                (Entry::File, file),
                &format!("{words} {rest}"),
                "export record User { string name }",
                |start| has_no(start, &words, instead),
            ));
        }
    }
    assert_none(&wrong, FILES.len() * DECLARATIONS.len());
}

#[test]
fn an_interface_of_fields_exported_by_default_is_one_error_that_writes_the_record() {
    let mut wrong = Vec::new();
    let interfaces = [
        ("User { name: string }", "record User { string name }"),
        (
            "User {\n  name: string;\n  age?: number;\n}",
            "record User { string name; number? age }",
        ),
        (
            "User<T> { name: string; rows: T[] }",
            "record User<T> { string name; List<T> rows }",
        ),
    ];
    for file in FILES {
        for (rest, record) in interfaces {
            let written = format!("export default interface {rest}");
            let right = format!("export {record}");
            wrong.extend(differs((Entry::File, file), &written, &right, |start| {
                holds_fields(start, &written, "name: string", record)
            }));
        }
    }
    assert_none(&wrong, FILES.len() * interfaces.len());
}
