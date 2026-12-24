//! Every kind of declaration that a word starts, and every word of other languages before one.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::{WORDS, no_words};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// One of each kind, and how the advice writes it: up to its name, and with `…` for what a
/// declaration with no name holds. `messages` ships later, and has an error for that.
const DECLARATIONS: [(&str, &str); 20] = [
    ("function void save() { a() }", "function void save()"),
    (
        "function string label() { return \"a\" }",
        "function string label()",
    ),
    ("union Shape = Circle(number r) | Square", "union Shape"),
    ("newtype Id(string)", "newtype Id"),
    ("record Row { string a }", "record Row"),
    ("interface Named { function void g() }", "interface Named"),
    ("impl Row { function void h() { } }", "impl Row"),
    ("impl Named for Row { function void g() { } }", "impl Named"),
    ("store Saved { mut number a = 1 }", "store Saved"),
    ("tag Todos(string a)", "tag Todos"),
    ("session Data", "session Data"),
    ("cookie string currency", "cookie string currency"),
    (
        "collection Post from \"c/*.md\" { string a }",
        "collection Post",
    ),
    ("tokens { color { a: \"x\" } }", "tokens { … }"),
    ("theme Dark { color { a: \"x\" } }", "theme Dark"),
    ("metric Counter saves", "metric Counter saves"),
    ("config { a: 1 }", "config { … }"),
    ("test \"adds\" { assert 1 == 1 }", "test \"…\" { … }"),
    ("component Card() { <p>a</p> }", "component Card"),
    ("page Home() { <p>a</p> }", "page Home"),
];

/// Where a declaration stands in a file, with `§` for the words before it and `¶` for itself.
const FILES: [&str; 5] = [
    "§ ¶\nnumber below = 1\n",
    "import { b } from \"./b\"\n\n§ ¶\n",
    "record Above { string s }\n<!-- a note -->\n§ ¶\nfunction void below() { b() }\n",
    "number above = 1\n§ ¶",
    "a.b = 1\r\n§  ¶\r\nunion Below = A | B\r\n",
];

#[test]
fn words_before_each_kind_of_declaration_are_one_error_and_the_declaration_stays() {
    let mut wrong = Vec::new();
    for file in FILES {
        for (declaration, like) in DECLARATIONS {
            let text = file.replace('¶', declaration);
            for words in WORDS {
                wrong.extend(differs((Entry::File, &text), words, "", |start| {
                    no_words(start, words, like)
                }));
            }
        }
    }
    assert_none(&wrong, FILES.len() * DECLARATIONS.len() * WORDS.len());
}

/// Every word that TypeScript, Java, C#, Kotlin, Swift, Rust or Go has there.
const EACH_WORD: [&str; 25] = [
    "abstract",
    "data",
    "declare",
    "default",
    "extern",
    "final",
    "inline",
    "inner",
    "internal",
    "open",
    "override",
    "partial",
    "private",
    "protected",
    "pub",
    "public",
    "readonly",
    "sealed",
    "static",
    "suspend",
    "unsafe",
    "value",
    "virtual",
    "case",
    "const",
];

#[test]
fn each_word_of_another_language_is_the_same_error() {
    let declarations = [
        ("function void save() { a() }", "function void save()"),
        ("component Card() { <p>a</p> }", "component Card"),
        ("store Saved { mut number a = 1 }", "store Saved"),
        ("newtype Id(string)", "newtype Id"),
    ];
    let mut wrong = Vec::new();
    for (declaration, like) in declarations {
        let text = format!("§ {declaration}\nnumber below = 1\n");
        for word in EACH_WORD {
            for words in [word.to_owned(), format!("private {word}")] {
                wrong.extend(differs((Entry::File, &text), &words, "", |start| {
                    no_words(start, &words, like)
                }));
            }
        }
    }
    assert_none(&wrong, declarations.len() * EACH_WORD.len() * 2);
}

/// "One that waits needs no word for it" is about a function. No other declaration waits.
#[test]
fn async_before_a_declaration_that_is_no_function_is_told_as_any_other_word() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (declaration, like) in DECLARATIONS {
        if declaration.starts_with("function") {
            continue;
        }
        all += 1;
        let text = format!("§ {declaration}\nnumber below = 1\n");
        wrong.extend(differs((Entry::File, &text), "async", "", |start| {
            no_words(start, "async", like)
        }));
    }
    assert_none(&wrong, all);
}

/// The type in the advice is Laros's, so a type that another language names isn't an error beside it.
#[test]
fn the_advice_writes_a_functions_type_as_laros_names_it() {
    let mut wrong = Vec::new();
    let functions = [
        (
            "function int[] all() { return [] }",
            "function List<number> all() { return [] }",
            "function List<number> all()",
        ),
        (
            "function string | null first() { return null }",
            "function string? first() { return null }",
            "function string? first()",
        ),
    ];
    let text = "§\nrecord R { string s }\n";
    for (written, right, like) in functions {
        wrong.extend(differs(
            (Entry::File, text),
            &format!("private static {written}"),
            right,
            |start| no_words(start, "private static", like),
        ));
    }
    assert_none(&wrong, functions.len());
}

#[test]
fn the_tree_of_declarations_with_words_before_them_has_the_words_alone_in_an_error_node() {
    let input = concat!(
        "private function string label() { return \"a\" }\n",
        "public static newtype Id(string)\n",
        "internal component Card() { <p>a</p> }\n",
        "export private function void save() { }\n",
        "@owner\n",
        "private static final async store Saved { mut number a = 1 }\n",
        "number below = 1\n",
    );
    let error =
        |words: &str, nth: usize, like: &str| no_words(at(input, words, nth).start, words, like);
    let expected: [Diag; 5] = [
        error("private", 0, "function string label()"),
        error("public static", 0, "newtype Id"),
        error("internal", 0, "component Card"),
        error("private", 1, "function void save()"),
        error("private static final async", 0, "store Saved"),
    ];
    let checked = assert_parse(
        "declarations_with_words_before_them",
        Entry::File,
        input,
        &expected,
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 5);
}

/// No word is a keyword, so each names a value, a function, a parameter and a field.
#[test]
fn the_words_are_names_of_your_own_anywhere_else() {
    let mut wrong = Vec::new();
    let words = EACH_WORD.into_iter().filter(|word| *word != "case");
    let mut all = 0;
    for word in words.chain(["async"]) {
        all += 1;
        let input = format!(
            "number {word} = 1\n\
             function number {word}(number {word}) {{ return {word} }}\n\
             record R {{ number {word} }}\n\
             {word}.a = 1\n\
             {word}(1)\n\
             function void f(R r) {{\n  g(r.{word})\n  {word}(1)\n  {word} = 2\n}}\n"
        );
        let found = crate::check(Entry::File, &input).diags;
        if !found.is_empty() {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, all);
}

/// A line break after a word ends its line, so it stands before nothing.
#[test]
fn a_word_alone_on_the_line_above_a_declaration_is_no_word_before_it() {
    for word in ["private", "static"] {
        let input = format!("{word}\nrecord Row {{ string a }}\n");
        assert_parse(
            &format!("{word}_alone_above_a_record"),
            Entry::File,
            &input,
            &[diag(
                Code::S072,
                0..word.len(),
                word,
                &format!(
                    "a file's top level holds declarations and setup statements, so `{word}` can't \
                     stand here"
                ),
                "Remove it, or make it a declaration, like `function void load() { … }`.",
            )],
        );
    }
}
