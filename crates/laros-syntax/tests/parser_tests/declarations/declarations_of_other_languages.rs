//! A declaration written as in TypeScript, or with the words of another language (Language
//! specification → Declarations → The order of parts): "one error at its first word, which says
//! what to write here". The words aren't keywords, "so this is only for one that starts a
//! declaration, with a name after it", and anywhere else they are names like any other.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S072, S104, S106, S152, S156},
    words::Place,
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag, of_word};

/// `S156` at the first word of `declaration`, with what to write for it.
fn has_no(input: &str, declaration: &str, write: impl Into<Arg>) -> Diag {
    let start = at(input, declaration, 0).start;
    let word = declaration.split(' ').next().unwrap_or(declaration);
    diag(S156 { word, fix: write }, start..start + word.len(), word)
}

/// The error of the row that the first word of `declaration` has.
fn not_needed(input: &str, declaration: &str) -> Diag {
    let start = at(input, declaration, 0).start;
    let word = declaration.split(' ').next().unwrap_or(declaration);
    of_word(word, Place::Statement, start..start + word.len())
}

/// What to write for a `class` or a `struct` named `name`.
fn record_and_impl(name: &str) -> Arg {
    NoteId::WriteOneLike.with([
        Arg::from(NoteId::ARecord),
        Arg::from(format!(
            "record {name} {{ … }} for its data, and impl {name} {{ … }} for its methods"
        )),
    ])
}

/// `S106` at `name`, the constant named by the `nth` one in the input.
fn uppercase(input: &str, name: &str, nth: usize, right: &str) -> Diag {
    diag(
        S106::Lowercase {
            kind: NoteId::AVariable,
            right,
        },
        at(input, name, nth),
        name,
    )
}

/// `S104` over a `name: type`.
fn type_after(input: &str, written: &str, right: &str) -> Diag {
    diag(
        S104 {
            found: written,
            fix: NoteId::WriteType.with([right]),
        },
        at(input, written, 0),
        written,
    )
}

/// `S152` over `written`, a type as TypeScript writes it.
fn typescript_type(input: &str, written: &str, nth: usize, right: &str) -> Diag {
    diag(
        S152 {
            found: written,
            fix: NoteId::WriteType.with([right]),
        },
        at(input, written, nth),
        written,
    )
}

#[test]
fn each_declaration_of_typescript_is_one_error_that_writes_it_as_laros_does() {
    let input = concat!(
        "let a = 3\n",
        "const b = \"x\"\n",
        "var c = true\n",
        "let d: number = 3\n",
        "type User = { name: string }\n",
        "type Id = string\n",
        "type Shape = A | B\n",
        "enum Color { Red, Green }\n",
        "class Cart { items = 1 }\n",
        "class Big extends Cart {\n",
        "  constructor(a) { this.x = a }\n",
        "}\n",
        "number ok = 1\n",
        "function void fine() { }\n",
    );
    let checked = assert_parse(
        "declarations_of_typescript",
        Entry::File,
        input,
        &[
            not_needed(input, "let a"),
            not_needed(input, "const b"),
            not_needed(input, "var c"),
            not_needed(input, "let d"),
            has_no(
                input,
                "type User",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::ARecord), Arg::from("record User { … }")]),
            ),
            has_no(
                input,
                "type Id",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::ANewtype), Arg::from("newtype Id(string)")]),
            ),
            has_no(
                input,
                "type Shape",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::AUnion), Arg::from("union Shape = A | B")]),
            ),
            has_no(
                input,
                "enum Color",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AUnion),
                    Arg::from("union Color = Red | Green"),
                ]),
            ),
            has_no(input, "class Cart", record_and_impl("Cart")),
            has_no(input, "class Big", record_and_impl("Big")),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
}

#[test]
fn the_declaration_words_of_other_languages_are_one_error_each() {
    let input = concat!(
        "struct Point { x: number, y: number }\n",
        "fn size(a: number) -> number { a }\n",
        "func area(a int) int { return a }\n",
        "def width(x) { return x }\n",
        "function void ok() { }\n",
    );
    let checked = assert_parse(
        "declaration_words_of_other_languages",
        Entry::File,
        input,
        &[
            has_no(input, "struct Point", record_and_impl("Point")),
            has_no(
                input,
                "fn size",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function number size(number a) { … }"),
                ]),
            ),
            has_no(
                input,
                "func area",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function number area(number a) { … }"),
                ]),
            ),
            has_no(
                input,
                "def width",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function … width(… x) { … }"),
                ]),
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
}

#[test]
fn export_and_attributes_before_a_foreign_declaration_add_no_error() {
    let input = concat!(
        "export type Row = { id: string }\n",
        "export const limit = 3\n",
        "@public enum Mode { On }\n",
        "@public\n",
        "export class Cart { }\n",
        "export number ok = 1\n",
    );
    assert_parse(
        "foreign_declarations_after_export",
        Entry::File,
        input,
        &[
            has_no(
                input,
                "type Row",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::ARecord), Arg::from("record Row { … }")]),
            ),
            not_needed(input, "const limit"),
            has_no(
                input,
                "enum Mode",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::AUnion), Arg::from("union Mode = On")]),
            ),
            has_no(input, "class Cart", record_and_impl("Cart")),
        ],
    );
}

#[test]
fn a_foreign_declaration_in_a_body_or_a_store_is_one_error() {
    let input = concat!(
        "function void f() {\n",
        "  let a = 3\n",
        "  var b = \"x\"\n",
        "  const c = 4\n",
        "  type T = string\n",
        "  enum E { A, B }\n",
        "  class K { }\n",
        "  fn g() { }\n",
        "  number ok = 1\n",
        "}\n",
        "store S {\n",
        "  let d = 3\n",
        "  const e = 4\n",
        "  fn h() { }\n",
        "  mut number ok = 1\n",
        "}\n",
    );
    assert_parse(
        "foreign_declarations_in_bodies",
        Entry::File,
        input,
        &[
            not_needed(input, "let a"),
            not_needed(input, "var b"),
            not_needed(input, "const c"),
            has_no(
                input,
                "type T",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::ANewtype), Arg::from("newtype T(string)")]),
            ),
            has_no(
                input,
                "enum E",
                NoteId::WriteOneLike
                    .with([Arg::from(NoteId::AUnion), Arg::from("union E = A | B")]),
            ),
            has_no(input, "class K", record_and_impl("K")),
            has_no(
                input,
                "fn g",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void g() { … }"),
                ]),
            ),
            not_needed(input, "let d"),
            not_needed(input, "const e"),
            has_no(
                input,
                "fn h",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function void h() { … }"),
                ]),
            ),
        ],
    );
}

/// The name starts with an uppercase letter, which is a second mistake (Lexical structure → Names, rule 5). A
/// line shows its first error (docs/errors.md → One error for a line). For `X: number` both start at the name,
/// and the longer one is shown, whose advice writes the name as it must be. `int` is written where a type of yours
/// could be, so its error is name lookup's: "no type named int is declared or imported", and the name's is
/// shown. Each is recorded.
#[test]
fn a_foreign_type_before_an_uppercase_name_is_the_error_that_stands_first() {
    let input = concat!(
        "First: number = 3\n",
        "int Second = 3\n",
        "string[] Third = []\n",
        "export int Fourth = 3\n",
        "function void f() {\n",
        "  Fifth: number = 3\n",
        "  int Sixth = 3\n",
        "  string[] Seventh = []\n",
        "  number ok = 1\n",
        "}\n",
    );
    let first = type_after(input, "First: number", "number first");
    let second = uppercase(input, "Second", 0, "second");
    let third = typescript_type(input, "string[]", 0, "List<string>");
    let fourth = uppercase(input, "Fourth", 0, "fourth");
    let fifth = type_after(input, "Fifth: number", "number fifth");
    let sixth = uppercase(input, "Sixth", 0, "sixth");
    let seventh = typescript_type(input, "string[]", 1, "List<string>");
    let checked = assert_parse(
        "foreign_types_before_uppercase_names",
        Entry::File,
        input,
        &[
            first.clone(),
            second.clone(),
            third.clone(),
            fourth.clone(),
            fifth.clone(),
            sixth.clone(),
            seventh.clone(),
        ],
    );
    assert_eq!(
        checked.found,
        [
            first,
            third,
            fifth,
            seventh,
            // The names are looked at once the whole tree is there.
            uppercase(input, "First", 0, "first"),
            second,
            uppercase(input, "Third", 0, "third"),
            fourth,
            uppercase(input, "Fifth", 0, "fifth"),
            sixth,
            uppercase(input, "Seventh", 0, "seventh"),
        ]
    );
}

/// TypeScript's form of a type is the parser's error. A type's name, like `int`, reads as a type of
/// yours does, and its one error is name lookup's (Declarations → Scope).
#[test]
fn a_type_of_another_language_before_a_value_is_one_error() {
    let input = concat!(
        "int a = 3\n",
        "float b = 1.5\n",
        "bool c = true\n",
        "string[] d = []\n",
        "List<number>[] e = []\n",
        "string | null f = null\n",
        "function void g() {\n",
        "  int h = 3\n",
        "  boolean[] i = []\n",
        "}\n",
        "store S { int j = 3; number[] k = [] }\n",
        "List<string> ok = []\n",
        "string? fine = null\n",
    );
    assert_parse(
        "types_of_other_languages",
        Entry::File,
        input,
        &[
            typescript_type(input, "string[]", 0, "List<string>"),
            typescript_type(input, "List<number>[]", 0, "List<List<number>>"),
            typescript_type(input, "string | null", 0, "string?"),
            typescript_type(input, "boolean[]", 0, "List<boolean>"),
            typescript_type(input, "number[]", 0, "List<number>"),
        ],
    );
}

/// "No name is a reserved word" (Lexical structure → Names, rule 1), so each word may name a
/// value, a parameter, a field, an import or a call.
#[test]
fn the_words_of_other_languages_are_names_anywhere_else() {
    let input = concat!(
        "import { type, let, const, class, struct, fn, enum, def, func, var } from \"pkg\"\n",
        "type(1)\n",
        "enum.a = 1\n",
        "let()\n",
        "fn(a)\n",
        "def = 2\n",
        "class.b()\n",
        "record Row { string type; number let; string enum; string class }\n",
        "component C(string type) { <p class=\"a\" title=@{type}>a</p> }\n",
        "function void f(string type, number let, Row class) {\n",
        "  number enum = 1\n",
        "  type = \"a\"\n",
        "  fn(type)\n",
        "  let.go()\n",
        "  x = { \"a\": type }\n",
        "  y = Row { type: type, let: const, enum: \"\", class: \"\" }\n",
        "  class.type = \"b\"\n",
        "}\n",
        "number struct = 1\n",
        "function void def(number var) { }\n",
    );
    let checked = assert_parse("words_of_other_languages_as_names", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::SETUP_STMT), 6);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}

/// With no name after it, the word declares nothing: it's a name on a line of its own, where the top
/// level holds only declarations and setup statements. That's no statement either, so no component or
/// function is told to hold it.
#[test]
fn one_of_the_words_alone_on_its_line_is_no_declaration() {
    let input = "type\nlet\nenum\nnumber ok = 1\n";
    let alone = |word: &str| diag(S072::Unfinished {}, at(input, word, 0), word);
    assert_parse(
        "declaration_words_alone",
        Entry::File,
        input,
        &["type", "let", "enum"].map(alone),
    );
}
