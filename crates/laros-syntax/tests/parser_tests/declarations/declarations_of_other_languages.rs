//! A declaration written as in TypeScript, or with the words of another language (Language
//! specification → Declarations → The order of parts): "one error at its first word, which says
//! what to write here". The words aren't keywords, "so this is only for one that starts a
//! declaration, with a name after it", and anywhere else they are names like any other.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::reads_as::{assert_reads_as, outline};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// `S156` at the first word of `declaration`, with what to write for it.
fn has_no(input: &str, declaration: &str, write: &str) -> Diag {
    let start = at(input, declaration, 0).start;
    let word = declaration.split(' ').next().unwrap_or(declaration);
    diag(
        Code::S156,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write {write}."),
    )
}

/// What to write for a `class` or a `struct` named `name`.
fn record_and_impl(name: &str) -> String {
    format!(
        "a record, like record {name} {{ … }} for its data, and impl {name} {{ … }} for its methods"
    )
}

/// `S106` at `name`, the constant named by the `nth` one in the input.
fn uppercase(input: &str, name: &str, nth: usize, right: &str) -> Diag {
    diag(
        Code::S106,
        at(input, name, nth),
        name,
        "constant names start with a lowercase letter",
        &format!("Rename `{name}` to `{right}`."),
    )
}

/// `S104` over a `name: type`.
fn type_after(input: &str, written: &str, right: &str) -> Diag {
    diag(
        Code::S104,
        at(input, written, 0),
        written,
        &format!("`{written}` is in TypeScript's order: in Laros the type comes first"),
        &format!("Write `{right}`."),
    )
}

/// `S150` at `word`, which is no type, before the value `right` declares.
fn no_type(input: &str, declaration: &str, right: &str) -> Diag {
    let start = at(input, declaration, 0).start;
    let word = declaration.split(' ').next().unwrap_or(declaration);
    diag(
        Code::S150,
        start..start + word.len(),
        word,
        &format!("`{word}` isn't a type, and a declaration starts with its type"),
        &format!("Write it like `{right}`."),
    )
}

/// `S152` over `written`, a type as TypeScript writes it.
fn typescript_type(input: &str, written: &str, nth: usize, right: &str) -> Diag {
    diag(
        Code::S152,
        at(input, written, nth),
        written,
        &format!("`{written}` is how TypeScript writes this type"),
        &format!("Write `{right}`."),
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
            has_no(input, "let a", "a type, like number a = 3"),
            has_no(input, "const b", "a type, like string b = \"x\""),
            has_no(input, "var c", "a type, like boolean c = true"),
            has_no(input, "let d", "a type, like number d = 3"),
            has_no(input, "type User", "a record, like record User { … }"),
            has_no(input, "type Id", "a newtype, like newtype Id(string)"),
            has_no(input, "type Shape", "a union, like union Shape = A | B"),
            has_no(
                input,
                "enum Color",
                "a union, like union Color = Red | Green",
            ),
            has_no(input, "class Cart", &record_and_impl("Cart")),
            has_no(input, "class Big", &record_and_impl("Big")),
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
            has_no(input, "struct Point", &record_and_impl("Point")),
            has_no(
                input,
                "fn size",
                "a function, like function number size() { … }",
            ),
            has_no(
                input,
                "func area",
                "a function, like function number area() { … }",
            ),
            has_no(
                input,
                "def width",
                "a function, like function number width() { … }",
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
            has_no(input, "type Row", "a record, like record Row { … }"),
            has_no(input, "const limit", "a type, like number limit = 3"),
            has_no(input, "enum Mode", "a union, like union Mode = On"),
            has_no(input, "class Cart", &record_and_impl("Cart")),
        ],
    );
}

/// In a body a `let` or a `var` may change, so the fix writes `mut`; a `const` doesn't.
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
            has_no(input, "let a", "a type, like mut number a = 3"),
            has_no(input, "var b", "a type, like mut string b = \"x\""),
            has_no(input, "const c", "a type, like number c = 4"),
            has_no(input, "type T", "a newtype, like newtype T(string)"),
            has_no(input, "enum E", "a union, like union E = A | B"),
            has_no(input, "class K", &record_and_impl("K")),
            has_no(input, "fn g", "a function, like function number g() { … }"),
            has_no(input, "let d", "a type, like mut number d = 3"),
            has_no(input, "const e", "a type, like number e = 4"),
            has_no(input, "fn h", "a function, like function number h() { … }"),
        ],
    );
}

/// The name starts with an uppercase letter, which is a second mistake (Lexical structure → Names,
/// rule 5). No fix line suggests code that the compiler refuses, so the first one writes the name
/// as the second renames it.
#[test]
fn a_foreign_constant_with_an_uppercase_name_is_two_errors() {
    let input = concat!(
        "const MAX_SIZE = 3\n",
        "let Limit = 4\n",
        "var Total = 5\n",
        "export const API_KEY = \"a\"\n",
        "function void f() {\n",
        "  const Inner = 3\n",
        "  let Other = 4\n",
        "  number ok = 1\n",
        "}\n",
    );
    assert_parse(
        "foreign_constants_with_uppercase_names",
        Entry::File,
        input,
        &[
            has_no(input, "const MAX_SIZE", "a type, like number maxSize = 3"),
            uppercase(input, "MAX_SIZE", 0, "maxSize"),
            has_no(input, "let Limit", "a type, like number limit = 4"),
            uppercase(input, "Limit", 0, "limit"),
            has_no(input, "var Total", "a type, like number total = 5"),
            uppercase(input, "Total", 0, "total"),
            has_no(input, "const API_KEY", "a type, like string apiKey = \"a\""),
            uppercase(input, "API_KEY", 0, "apiKey"),
            has_no(input, "const Inner", "a type, like number inner = 3"),
            uppercase(input, "Inner", 0, "inner"),
            has_no(input, "let Other", "a type, like mut number other = 4"),
            uppercase(input, "Other", 0, "other"),
        ],
    );
}

/// The same two mistakes, where the first is in the type. `S106` stands first for `X: number`,
/// since both start at the name and it ends sooner.
#[test]
fn a_foreign_type_before_an_uppercase_name_is_two_errors() {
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
    assert_parse(
        "foreign_types_before_uppercase_names",
        Entry::File,
        input,
        &[
            uppercase(input, "First", 0, "first"),
            type_after(input, "First: number", "number first"),
            no_type(input, "int Second", "number second"),
            uppercase(input, "Second", 0, "second"),
            typescript_type(input, "string[]", 0, "List<string>"),
            uppercase(input, "Third", 0, "third"),
            no_type(input, "int Fourth", "number fourth"),
            uppercase(input, "Fourth", 0, "fourth"),
            uppercase(input, "Fifth", 0, "fifth"),
            type_after(input, "Fifth: number", "number fifth"),
            no_type(input, "int Sixth", "number sixth"),
            uppercase(input, "Sixth", 0, "sixth"),
            typescript_type(input, "string[]", 1, "List<string>"),
            uppercase(input, "Seventh", 0, "seventh"),
        ],
    );
}

/// `null` fits only a type with a `?`, so that's the type the fix writes.
#[test]
fn the_fix_for_a_let_that_holds_null_writes_a_nullable_type() {
    let input = "let a = null\nstring? ok = null\n";
    assert_parse(
        "foreign_constant_that_holds_null",
        Entry::File,
        input,
        &[has_no(input, "let a", "a type, like string? a = null")],
    );
}

/// The fix writes a value that's one word, one number or one string, and leaves a longer one out
/// whole: a piece of it, like the `{` of an empty map, would be no code at all.
#[test]
fn the_fix_for_a_const_that_holds_a_list_or_a_map_stops_at_the_name() {
    let no_const = |like: &str| {
        diag(
            Code::S156,
            0..5,
            "const",
            "Laros has no `const`",
            &format!("Write a type, like {like}."),
        )
    };
    for (declared, value) in [
        ("Map<string, number> a", "{}"),
        ("Map<string, number> a", "{ \"x\": 1 }"),
        ("List<string> a", "[]"),
        ("List<string> a", "[\"x\"]"),
    ] {
        let input = format!("const {declared} = {value}\nnumber ok = 1\n");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{declared} = {value}\nnumber ok = 1\n"),
            &["const"],
            &[no_const(declared)],
        );
    }
    // With no type written and none the value shows, the fix writes `string`.
    let checked = check(Entry::File, "const a = {}\nnumber ok = 1\n");
    assert_eq!(checked.diags, [no_const("string a")]);
    assert_eq!(
        outline(&checked.root()),
        [
            "SOURCE_FILE ",
            "  VALUE_DECL =",
            "    NAME_DEF a",
            "    EMPTY_BRACES_EXPR ",
            "  VALUE_DECL =",
            "    NAME_TYPE number",
            "    NAME_DEF ok",
            "    LITERAL_EXPR 1",
        ]
    );
}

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
            no_type(input, "int a", "number a"),
            no_type(input, "float b", "number b"),
            no_type(input, "bool c", "boolean c"),
            typescript_type(input, "string[]", 0, "List<string>"),
            typescript_type(input, "List<number>[]", 0, "List<List<number>>"),
            typescript_type(input, "string | null", 0, "string?"),
            no_type(input, "int h", "number h"),
            typescript_type(input, "boolean[]", 0, "List<boolean>"),
            no_type(input, "int j", "number j"),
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

/// With no name after it, the word declares nothing: it's an expression on a line of its own,
/// where the top level holds only declarations and setup statements.
#[test]
fn one_of_the_words_alone_on_its_line_is_no_declaration() {
    let input = "type\nlet\nenum\nnumber ok = 1\n";
    let alone = |word: &str| {
        diag(
            Code::S072,
            at(input, word, 0),
            word,
            &format!(
                "a file's top level holds declarations and setup statements, so `{word}` can't \
                 stand here"
            ),
            "Move it into the component or function that uses it.",
        )
    };
    assert_parse(
        "declaration_words_alone",
        Entry::File,
        input,
        &["type", "let", "enum"].map(alone),
    );
}
