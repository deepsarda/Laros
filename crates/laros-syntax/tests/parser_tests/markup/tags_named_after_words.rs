//! Elements whose name starts with a word of the language. "Its name is read whole: `<is-land>` and
//! `<number-flow>` are tags, though `is` and `number` are words of the language" (Language
//! specification → Markup → Modes → Where a tag can start, rule 1). So such a tag, in every place
//! that rule names, reads as one with any other name does.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S065, S067, S082},
};
use laros_syntax::SyntaxKind;

use super::SKIPPED_TAGS;
use crate::reads_as::without_trivia;
use crate::recovery::behind_the_token_before;
use crate::{Entry, assert_parse, at, check, diag};

/// The reserved keywords (Language specification → Lexical structure → Keywords).
const RESERVED: [&str; 28] = [
    "await", "boolean", "break", "continue", "else", "export", "expose", "false", "for",
    "function", "if", "import", "is", "match", "mut", "never", "notFound", "nothing", "null",
    "number", "raise", "return", "Self", "self", "string", "true", "void", "while",
];

/// Words that are keywords only in some places, and those of a tag's own surroundings.
const CONTEXTUAL: [&str; 24] = [
    "after",
    "as",
    "catch",
    "cleanup",
    "component",
    "derived",
    "effect",
    "every",
    "from",
    "head",
    "in",
    "key",
    "mount",
    "new",
    "not",
    "of",
    "page",
    "record",
    "ref",
    "requires",
    "style",
    "test",
    "type",
    "where",
];

/// Each place where a tag can start, as the name of its tree, a word a tag there is named after,
/// and a text with `§` for the tag.
const PLACES: [(&str, &str, Entry, &str); 28] = [
    (
        "component",
        "is",
        Entry::File,
        "component C() {\n  §\n}\nrecord Below { string s }\n",
    ),
    (
        "page",
        "function",
        Entry::File,
        "page P() {\n  §\n}\nrecord Below { string s }\n",
    ),
    (
        "line_below_a_tag",
        "number",
        Entry::File,
        "component C() {\n  <p>x</p>\n  §\n}\n",
    ),
    (
        "line_above_a_tag",
        "import",
        Entry::File,
        "component C() {\n  §\n  <p>x</p>\n}\n",
    ),
    (
        "line_below_a_value",
        "string",
        Entry::Body,
        "x = a\n§\ny = 1\n",
    ),
    (
        "line_below_a_call",
        "boolean",
        Entry::Body,
        "a(b)\n§\ny = 1\n",
    ),
    (
        "statements_block",
        "while",
        Entry::Body,
        "if (a) {\n  §\n}\ny = 1\n",
    ),
    ("value", "self", Entry::Body, "x = §\ny = 1\n"),
    (
        "constants_value",
        "mut",
        Entry::File,
        "Markup m = §\nrecord Below { string s }\n",
    ),
    (
        "lambdas_value",
        "for",
        Entry::Body,
        "x = (T t) => §\ny = 1\n",
    ),
    (
        "lambdas_block",
        "match",
        Entry::Body,
        "x = l.map((T t) => {\n  §\n})\ny = 1\n",
    ),
    (
        "arms_value",
        "null",
        Entry::Body,
        "match (a) {\n  1 => §\n  _ => b\n}\ny = 1\n",
    ),
    ("parentheses", "if", Entry::Body, "x = (§)\ny = 1\n"),
    ("first_argument", "void", Entry::Body, "f(§, 1)\ny = 1\n"),
    ("later_argument", "never", Entry::Body, "f(1, §)\ny = 1\n"),
    ("named_argument", "true", Entry::Body, "f(a: §)\ny = 1\n"),
    ("list", "nothing", Entry::Body, "x = [§, 1]\ny = 1\n"),
    ("map", "notFound", Entry::Body, "x = { \"a\": § }\ny = 1\n"),
    ("returned_value", "return", Entry::Body, "return §\n"),
    (
        "operators_right_side",
        "else",
        Entry::Body,
        "x = a ?? §\ny = 1\n",
    ),
    (
        "branch",
        "await",
        Entry::Body,
        "x = if (a) § else b\ny = 1\n",
    ),
    (
        "else_branch",
        "raise",
        Entry::Body,
        "x = if (a) b else §\ny = 1\n",
    ),
    ("insertion", "break", Entry::Content, "<p>@{§}</p>\n"),
    (
        "attributes_value",
        "export",
        Entry::Content,
        "<Card a=@{§}>b</Card>\n",
    ),
    (
        "markups_if",
        "expose",
        Entry::Content,
        "<p>@if (a) { § } else { § }</p>\n",
    ),
    (
        "markups_for",
        "Self",
        Entry::Content,
        "<ul>@for (T t of l; key t) { § }</ul>\n",
    ),
    (
        "markups_match",
        "false",
        Entry::Content,
        "<p>@match (a) { A => §; _ => b }</p>\n",
    ),
    ("element", "continue", Entry::Content, "<p>a § b</p>\n"),
];

/// A tag that holds something, one that closes itself, and one over lines that holds another.
const SHAPES: [&str; 4] = [
    "<W-land>x</W-land>",
    "<W-land />",
    "<W-land/>",
    "<W-land a=\"b\" c>\n  <W-x_1>@{d}</W-x_1>\n</W-land>",
];

#[test]
fn a_tag_named_after_any_word_reads_as_any_other_tag_in_every_place_one_can_start() {
    let mut wrong = Vec::new();
    for (place, _, entry, text) in PLACES {
        for shape in SHAPES {
            let input = |word: &str| text.replace('§', &shape.replace('W', word));
            let any = check(entry, &input("my"));
            assert_eq!(any.diags, [], "{:?}", input("my"));
            let any = without_trivia(&any.root());
            for word in RESERVED.into_iter().chain(CONTEXTUAL) {
                let named = check(entry, &input(word));
                let tree: Vec<String> = without_trivia(&named.root())
                    .iter()
                    .map(|line| line.replace(&format!("\"{word}-"), "\"my-"))
                    .collect();
                if !named.diags.is_empty() || tree != any {
                    wrong.push(format!("{place}: {:?}\n  {:?}", input(word), named.diags));
                }
            }
        }
    }
    let all = PLACES.len() * SHAPES.len() * (RESERVED.len() + CONTEXTUAL.len());
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn the_tree_of_a_tag_named_after_a_word_in_every_place_one_can_start() {
    for (place, word, entry, text) in PLACES {
        let tag = format!("<{word}-land a=\"b\">x</{word}-land>");
        let input = text.replace('§', &tag);
        assert_parse(&format!("word_tag_in_{place}"), entry, &input, &[]);
    }
}

/// The tag's name is read whole where broken code is skipped too.
#[test]
fn a_tag_named_after_any_word_in_skipped_code_is_skipped_as_any_other() {
    for (entry, text) in SKIPPED_TAGS {
        let read = |word: &str| {
            let tag = format!("<{word}-land a=\"b ) ] }}\">c ) ] }} it's</{word}-land>");
            let checked = check(entry, &text.replace('§', &tag));
            let as_my = |text: &str| text.replace(&format!("{word}-"), "my-");
            let [error] = &checked.diags[..] else {
                panic!("{tag} in {text:?}: {:?}", checked.diags);
            };
            let tree: Vec<String> = without_trivia(&checked.root())
                .iter()
                .map(|line| as_my(line))
                .collect();
            (error.code, as_my(&error.text), tree)
        };
        let any = read("my");
        for word in RESERVED.into_iter().chain(CONTEXTUAL) {
            assert_eq!(read(word), any, "<{word}-land> in {text:?}");
        }
    }
}

/// Each word names a tag in a place of the table, so none is only read as part of a bigger loop.
#[test]
fn every_reserved_keyword_names_the_tag_of_a_place() {
    let mut of_places: Vec<&str> = PLACES.iter().map(|(_, word, ..)| *word).collect();
    of_places.sort_unstable();
    let mut reserved = RESERVED.to_vec();
    reserved.sort_unstable();
    assert_eq!(of_places, reserved);
}

/// "On one line `<h1>A</h1> <p>B</p>` in code is two tags, and the second gets the one error of two
/// statements on a line."
#[test]
fn a_tag_named_after_a_word_right_after_another_tag_is_a_second_statement() {
    let input = "component C() {\n  <h1>A</h1> <is-land>B</is-land>\n}\n";
    let checked = assert_parse(
        "word_tag_right_after_a_tag",
        Entry::File,
        input,
        &[diag(
            S067::AnotherItem {
                word: "<is-land>B</is-land>",
                what: NoteId::AnotherStatement,
            },
            at(input, "<is-land>B</is-land>", 0),
            "<is-land>B</is-land>",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 2);
}

/// The errors about such an element, and the fix that closes it, have its whole name too.
#[test]
fn a_tag_named_after_a_word_and_never_closed_is_one_error_with_its_whole_name() {
    let input = "component C() {\n  <self-check>x\n}\nrecord Below { string s }\n";
    let end = at(input, ">x", 0).end;
    let checked = assert_parse(
        "word_tag_never_closed",
        Entry::File,
        input,
        &[diag(
            S082 { name: "self-check" },
            at(input, "<self-check", 0),
            "<self-check",
        )
        .not_safe_over(end..end, "</self-check>")],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// "A start tag still being typed ends where its line does when the next line starts with a `<`"
/// (Language specification → Markup → Attributes).
#[test]
fn a_tag_named_after_a_word_and_still_being_typed_leaves_the_line_below_whole() {
    let input = "component C() {\n  <for-each a=\"b\"\n  <p>x</p>\n}\n";
    let checked = assert_parse(
        "word_tag_being_typed",
        Entry::File,
        input,
        &[diag(
            S021 {
                open: "<for-each",
                close: NoteId::CloseStartTag,
            },
            at(input, "<", 0),
            "<",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 2);
}

/// TypeScript's cast writes a type's word alone in the angle brackets, so it's no tag, and its one
/// error is where the value goes.
#[test]
fn a_cast_to_a_types_word_is_no_tag_and_stays_one_error() {
    for (name, input) in [
        ("a_cast_as_a_value", "x = <string>(b)\ny = 1\n"),
        ("a_cast_with_no_parentheses", "x = <number>b\ny = 1\n"),
    ] {
        let expected = diag(
            S065 {
                sign: "=",
                what: NoteId::MissingValue,
            },
            behind_the_token_before(input, "<", 0),
            "",
        );
        let checked = assert_parse(name, Entry::Body, input, &[expected]);
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 0, "{input}");
    }
    let input = "f(<number>(b), 1)\ny = 1\n";
    let expected = diag(
        S020 {
            expected: NoteId::AnArgument,
            found: NoteId::Quoted.with(["<"]),
            fix: NoteId::AddHere.with([NoteId::AnArgument]),
        },
        at(input, "<", 0),
        "<",
    );
    let checked = assert_parse("a_cast_as_an_argument", Entry::Body, input, &[expected]);
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 0);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 1);
}
