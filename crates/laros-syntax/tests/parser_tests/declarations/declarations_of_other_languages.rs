//! A declaration written as in TypeScript, or with the words of another language (Language
//! specification → Declarations → The order of parts): "one error at its first word, which says
//! what to write here". The words aren't keywords, "so this is only for one that starts a
//! declaration, with a name after it", and anywhere else they are names like any other.

use laros_diagnostics::{
    NoteId,
    messages::{S072, S104, S106, S152},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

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
    assert_errors(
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
    assert_errors(Entry::File, input, &["type", "let", "enum"].map(alone));
}
