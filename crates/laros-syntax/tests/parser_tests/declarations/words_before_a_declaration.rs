//! The words that other languages write before a declaration: "`private function void save()`,
//! `public static function …`, `pub`, `internal`, `default` and other such words, before any
//! declaration" are "The declaration without them. It's one error over the words, and the declaration
//! counts as declared" (Language specification → Declarations → The order of parts).

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::{S020, S072};
use laros_diagnostics::words::Place;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::recovery::text_in_code;
use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, check, diag, of_word};

/// The one error over `words`, which start at `start`: the row of the `first` of them. Where that has a quick
/// fix, it takes the `blanks` behind the words out too.
fn in_front(first: &str, words: &str, start: usize, blanks: usize) -> Diag {
    let range = start..start + words.len();
    let with_the_blanks = start..range.end + blanks;
    let error = Diag {
        text: words.to_owned(),
        ..of_word(first, Place::Declaration, range)
    };
    if error.safe.is_some() {
        error.safe_over(with_the_blanks, "")
    } else {
        error
    }
}

/// The words in front of a declaration, and the first of them, whose row the one error has.
const WORDS: [(&str, &str); 4] = [
    ("private", "private"),
    ("static", "static"),
    ("public static", "public"),
    ("protected static async", "protected"),
];

/// Each place that holds a declaration, with `§` for the words in front of it.
const PLACES: [(Entry, &str); 14] = [
    (Entry::File, "§ record Row { string a }\nnumber n = 1\n"),
    (
        Entry::File,
        "number n = 1\r\n§  number limit = 3\r\nunion Below = A | B\r\n",
    ),
    (
        Entry::File,
        "record R { string s }\n§ component C() { <p>a</p> }",
    ),
    (
        Entry::File,
        "@allow(\"x\")\n§ function void g() { a() }\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "@allow(\"x\") § function void g() { a() }\nnumber n = 1\n",
    ),
    (
        Entry::ServerFile,
        "§ export function void g() { a() }\nnumber n = 1\n",
    ),
    (
        Entry::ServerFile,
        "@public\nexpose § function void g() { a() }\nnumber n = 1\n",
    ),
    (Entry::Body, "a()\n§ function void g() { a() }\nb()\n"),
    (
        Entry::Body,
        "if (a) {\n  § mut number n = 1\n  n = 2\n}\nb()\n",
    ),
    (
        Entry::File,
        "component C() {\n  § function void g() { a() }\n  <p on:click=@{g}>x</p>\n}\n",
    ),
    (
        Entry::File,
        "store S {\n  § mut number n = 1\n  function void g() { n = 2 }\n}\n",
    ),
    (
        Entry::File,
        "impl R {\n  § function void g() { a() }\n  function void h() { a() }\n}\n",
    ),
    (
        Entry::File,
        "interface N { function void h(); § function void g() }\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "record R { string a; § string b }\nnumber n = 1\n",
    ),
];

/// The quick fix takes the blanks behind the words too, so the declaration stands where they stood.
#[test]
fn words_in_front_are_one_error_wherever_a_declaration_stands_and_it_reads_as_without_them() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        let (_, behind) = text.split_once('§').expect("a place for the words");
        let blanks = behind.len() - behind.trim_start_matches(' ').len();
        for (words, first) in WORDS {
            wrong.extend(differs((entry, text), words, "", |start| {
                in_front(first, words, start, blanks)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * WORDS.len());
}

/// The error at the `mut` that stands `nth` in `input`, where nothing that changes is declared.
fn left_over_mut(input: &str, nth: usize) -> Diag {
    let found = NoteId::Quoted.with(["mut"]);
    diag(S020::Leftover { found }, at(input, "mut", nth), "mut")
}

/// Laros has the word `mut` itself, so it's left over where other languages' words are refused.
#[test]
fn a_mut_before_a_field_or_a_variable_of_env_is_one_error_and_the_rest_is_read() {
    for (entry, input, kind) in [
        (
            Entry::File,
            "record T {\n  mut number x\n  number y\n}\n",
            SyntaxKind::FIELD_DECL,
        ),
        (
            Entry::File,
            "collection C from \"c/*.md\" { mut number x, number y }\n",
            SyntaxKind::FIELD_DECL,
        ),
        (
            Entry::Config,
            "env {\n  public mut number x\n  number y\n}\n",
            SyntaxKind::ENV_DECL,
        ),
    ] {
        let checked = assert_errors(entry, input, &[left_over_mut(input, 0)]);
        assert_eq!(checked.count(kind), 2, "{input}");
    }
}

/// The last record's fields are both read, though a `,` is missing between them.
#[test]
fn the_tree_of_declarations_with_words_before_them_has_the_words_alone_in_an_error_node() {
    let input = concat!(
        "private function string label() { return \"a\" }\n",
        "public static newtype Id(string)\n",
        "internal component Card() { <p>a</p> }\n",
        "export private function void save() { }\n",
        "@owner\n",
        "private static async store Saved { mut number a = 1 }\n",
        "function void f() {\n  async function void g() { }\n}\n",
        "impl R {\n  public function void h() { }\n}\n",
        "record Fields {\n  mut number x\n  number y number z\n}\n",
        "number below = 1\n",
    );
    let error = |words: &str, nth: usize| {
        let first = words.split(' ').next().unwrap_or(words);
        in_front(first, words, at(input, words, nth).start, 1)
    };
    let checked = assert_parse(
        "declarations_with_words_before_them",
        Entry::File,
        input,
        &[
            error("private", 0),
            error("public static", 0),
            error("internal", 0),
            error("private", 1),
            error("private static async", 0),
            error("async", 1),
            error("public", 1),
            left_over_mut(input, 1),
            diag(
                S020::CommaOrNewLine {
                    place: NoteId::AfterWord.with(["y"]),
                },
                behind(input, "number y", 0),
                "",
            )
            .safe(","),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 8);
}

/// The type stands behind the name in TypeScript, which is a mistake of its own on the same line, so people see the
/// first of the two.
#[test]
fn a_word_in_front_of_a_field_as_in_typescript_is_the_first_error_of_its_line() {
    let input = "record P {\n  readonly id: string\n  number n\n}\n";
    let readonly = in_front("readonly", "readonly", at(input, "readonly", 0).start, 1);
    let checked = assert_errors(Entry::File, input, &[readonly]);
    assert_eq!(checked.count(SyntaxKind::FIELD_DECL), 2);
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

/// No word is a keyword, so each names a value, a function, a parameter and a field.
#[test]
fn the_words_are_names_of_your_own_anywhere_else() {
    let mut wrong = Vec::new();
    let words = EACH_WORD.into_iter().filter(|word| *word != "case");
    let mut all = 0;
    for word in words {
        all += 1;
        let input = format!(
            "number {word} = 1\n\
             function number {word}(number {word}) {{ return {word} }}\n\
             record R {{ number {word} }}\n\
             {word}.a = 1\n\
             {word}(1)\n\
             function void f(R r) {{\n  g(r.{word})\n  {word}(1)\n  {word} = 2\n}}\n"
        );
        let found = check(Entry::File, &input).diags;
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
            &[diag(S072::Unfinished {}, 0..word.len(), word)],
        );
    }
}

/// In a body that gives markup, a line of nothing but words is text, whatever its words are.
#[test]
fn a_line_of_words_in_markup_is_text_whatever_its_words() {
    for line in [
        "public page views are up",
        "private store hours, and more",
        "open page",
        "the final test of value",
    ] {
        let input = format!("component C() {{\n  {line}\n  <p>b</p>\n}}\nnumber n = 1\n");
        let expected = text_in_code(&input, line);
        assert_eq!(check(Entry::File, &input).diags, [expected], "{input:?}");
    }
}
