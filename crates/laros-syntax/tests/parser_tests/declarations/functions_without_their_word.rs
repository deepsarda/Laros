//! A function is declared with the word `function`, then its return type (Language specification →
//! Declarations → Functions: `FunctionDecl = "function" ReturnType identifier …`). `number g() {
//! … }`, as C and Java write it, is one error that says to write the word. `funtion`, with a letter
//! lost or out of place, is one that names it: "Did you mean `function`?" (Statements → Statements of
//! other languages). Both hold in a body, a store and at the top level alike, and the lines around
//! the function stay.

use laros_diagnostics::messages::{S189, S196};
use laros_syntax::SyntaxKind;

use crate::type_errors::no_word_function;
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

/// `S189` at the `nth` `word`, which is `function` misspelled. It's a guess, so there's no safe
/// replacement.
fn misspelled(input: &str, word: &str, nth: usize) -> Diag {
    diag(
        S189 {
            found: word,
            near: "function",
        },
        at(input, word, nth),
        word,
    )
    .not_safe("function")
}

#[test]
fn a_function_that_starts_with_its_type_is_one_error() {
    let input = concat!(
        "number a(string s) { return 1 }\n",
        "export List<string> b() { return [] }\n",
        "@public expose void c() { a(\"x\") }\n",
        "store S {\n",
        "  mut number n = 0\n",
        "  number d() { return n }\n",
        "  function void e() { n = d() }\n",
        "}\n",
        "component C(boolean open) {\n",
        "  boolean? f(number x) { return null }\n",
        "  if (open) { void g() { a(\"y\") } }\n",
        "  <p>@{f(1)}</p>\n",
        "}\n",
        "function void h() {\n",
        "  number i() { return 1 }; a(\"z\")\n",
        "  number ok = i()\n",
        "}\n",
        "record R { string s }\n",
    );
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            no_word_function(input, "number a"),
            no_word_function(input, "List<string> b"),
            no_word_function(input, "void c"),
            no_word_function(input, "number d"),
            no_word_function(input, "boolean? f"),
            no_word_function(input, "void g"),
            no_word_function(input, "number i"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 9);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// The function's own `}` doesn't close the `impl`, so what's below that is still read.
#[test]
fn a_function_without_its_word_in_an_impl_is_one_error_and_the_impl_keeps_its_brace() {
    let input = "impl Shape for Square {\n  number area() { return 1 }\n}\nnumber b = 2\n";
    let checked = assert_errors(
        Entry::File,
        input,
        &[no_word_function(input, "number area")],
    );
    assert_eq!(checked.count(SyntaxKind::IMPL_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
}

/// The quick fix writes `function` in place of the words in front.
#[test]
fn a_method_with_words_of_typescript_in_front_is_one_error_from_them_to_its_name() {
    let input = concat!(
        "impl Loader {\n",
        "  private void load(string id) { }\n",
        "  async save() { }\n",
        "  static make(a: number): Box { return a }\n",
        "  function number one() { return 1 }\n",
        "}\n",
        "record R { string s }\n",
    );
    let error = |words: &str, name: &str| {
        let written = at(input, &format!("{words}{name}"), 0);
        let words = written.start..written.start + words.len();
        diag(
            S196::FunctionWithoutItsWord {},
            written.clone(),
            &input[written],
        )
        .safe_over(words, "function ")
    };
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            error("private ", "void load"),
            error("async ", "save"),
            error("static ", "make"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::IMPL_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// The name of each header, and the words in front that `function` takes the place of.
const NEITHER_WORD_NOR_TYPE: [(&str, &str, &str); 4] = [
    ("load(string id)", "load", ""),
    ("load(id: string): void", "load", ""),
    ("reset()", "reset", ""),
    ("async load()", "load", "async "),
];

/// Where a function can stand, with `§` for its header.
const WHERE_FUNCTIONS_STAND: [&str; 3] = [
    "store S {\n  mut number n = 0\n  § { n = 1 }\n  number m = 2\n}\nrecord R { string s }\n",
    "number n = 1\n§ {\n  g()\n}\nrecord R { string s }\n",
    "impl R {\n  § { g() }\n  function number m() { return 1 }\n}\nrecord R { string s }\n",
];

/// The block behind the parentheses tells it from a call.
#[test]
fn a_function_with_neither_its_word_nor_its_type_is_one_error_and_declares_its_name() {
    for text in WHERE_FUNCTIONS_STAND {
        for (header, name, words) in NEITHER_WORD_NOR_TYPE {
            let input = text.replace('§', header);
            let written = at(&input, &format!("{words}{name}("), 0);
            let written = written.start..written.end - 1;
            let words = written.start..written.start + words.len();
            let error = diag(
                S196::FunctionWithoutItsWord {},
                written.clone(),
                &input[written],
            );
            let checked =
                assert_errors(Entry::File, &input, &[error.safe_over(words, "function ")]);
            let root = checked.root();
            let mut declared = root
                .descendants()
                .filter(|node| node.kind() == SyntaxKind::FUNCTION_DECL)
                .flat_map(|function| function.children())
                .filter(|node| node.kind() == SyntaxKind::NAME_DEF);
            let first = declared.next().map(|name| name.text().to_string());
            assert_eq!(first.as_deref(), Some(name), "{input}");
            assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input}");
        }
    }
}

/// No block stands behind these on their line.
#[test]
fn a_setup_call_is_no_function() {
    let input = concat!(
        "load(a)\n",
        "Map<string, number> ages = { \"a\": 1 }\n",
        "reset()\n",
        "record R { string s }\n",
    );
    assert_parse("setup_calls_like_functions", Entry::File, input, &[]);
}

#[test]
fn a_function_without_its_word_in_an_interface_is_one_error_and_the_one_below_stays_whole() {
    let input = "interface Shape {\n  number area()\n  function number size()\n}\n";
    let checked = assert_errors(
        Entry::File,
        input,
        &[no_word_function(input, "number area")],
    );
    assert_eq!(checked.count(SyntaxKind::INTERFACE_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}

/// `record(number b)` looks like a record without its name too, and once the parser got stuck there: each
/// reading left the line to the other.
#[test]
fn a_function_called_record_without_its_word_is_read_as_a_function() {
    for (input, declaration) in [
        (
            "impl A {\n  record(number b) { }\n}\n",
            SyntaxKind::IMPL_DECL,
        ),
        (
            "interface A {\n  record(number b)\n}\n",
            SyntaxKind::INTERFACE_DECL,
        ),
    ] {
        let checked = assert_errors(Entry::File, input, &[no_word_function(input, "record")]);
        assert_eq!(checked.count(declaration), 1, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 0, "{input:?}");
    }
}

#[test]
fn a_misspelled_function_is_one_error_at_the_word() {
    let input = concat!(
        "funtion void a() { }\n",
        "export fucntion number b(string s) { return 1 }\n",
        "@public expose functon List<string> c() { return [] }\n",
        "store S {\n",
        "  funcion number d() { return 1 }\n",
        "  mut number n = 0\n",
        "}\n",
        "function void e() {\n",
        "  funtion number f() { return 1 }\n",
        "  number ok = f()\n",
        "}\n",
    );
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            misspelled(input, "funtion", 0),
            misspelled(input, "fucntion", 0),
            misspelled(input, "functon", 0),
            misspelled(input, "funcion", 0),
            misspelled(input, "funtion", 1),
        ],
    );
    // The five of them and `e`, each with its body.
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 6);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2);
}

/// A type and a name with no `(` start a value, a call has no type before its name, and a name
/// close to `function` is a name.
#[test]
fn a_value_a_call_and_a_name_like_function_are_none() {
    let input = concat!(
        "number a = g()\n",
        "function void f(number funtion) {\n",
        "  number b = (1)\n",
        "  g(1)\n",
        "  funtion = 2\n",
        "  number functions = funtion\n",
        "  mut List<string> c = g()\n",
        "}\n",
    );
    assert_parse("values_and_calls_of_functions", Entry::File, input, &[]);
}
