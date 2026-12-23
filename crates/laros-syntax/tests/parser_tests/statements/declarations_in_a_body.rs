//! A body holds values, functions and statements, and every other declaration stands at a file's
//! top level (Language specification → Declarations → The order of parts). One in a body is one
//! error at its word, over the whole of it: the statement after it is read as ever, and its name
//! stays a name in the tree, since "the name in such a declaration counts as declared".

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the word `start` starts with.
fn not_in_a_body(input: &str, start: &str) -> Diag {
    let word = start.split(' ').next().unwrap_or(start);
    let at = at(input, start, 0).start;
    diag(
        Code::S157,
        at..at + word.len(),
        word,
        &format!("`{word}` can't stand in a body: only a file's top level holds it"),
        "Move it out of the body, to the file's top level.",
    )
}

/// Every declaration of a file's top level alone, on a line each, with the name it declares.
const DECLARATIONS: [(&str, Option<&str>); 18] = [
    ("record Row { string a }", Some("Row")),
    ("union Shape = Circle(number r) | Square", Some("Shape")),
    ("newtype Id(string)", Some("Id")),
    ("interface Named { function void g() }", Some("Named")),
    ("impl Named { function void h() { } }", None),
    ("tag Todos(string a)", Some("Todos")),
    ("session Data", Some("Data")),
    ("cookie string currency", Some("currency")),
    ("collection Post from \"c/*.md\" { string a }", Some("Post")),
    ("tokens { color { a: \"x\" } }", None),
    ("theme Dark { color { a: \"x\" } }", Some("Dark")),
    ("metric Counter saves", Some("saves")),
    ("config { a: 1 }", None),
    ("test \"adds\" { assert 1 == 1 }", None),
    ("component Card() { <p>a</p> }", Some("Card")),
    ("page Home() { <p>a</p> }", Some("Home")),
    ("layout Frame() { <p>a</p> }", Some("Frame")),
    ("store Saved { mut number a = 1 }", Some("Saved")),
];

#[test]
fn a_declaration_of_the_top_level_in_a_body_is_one_error_and_keeps_its_name() {
    for (declaration, name) in DECLARATIONS {
        let input = format!("function void f() {{\n  a()\n  {declaration}\n  b()\n}}\n");
        let checked = check(Entry::File, &input);
        assert_eq!(
            checked.diags,
            [not_in_a_body(&input, declaration)],
            "{input}"
        );

        let block = checked
            .root()
            .descendants()
            .find(|node| node.kind() == SyntaxKind::BLOCK)
            .expect("the function's body");
        let statements: Vec<(SyntaxKind, String)> = block
            .children()
            .map(|node| (node.kind(), node.text().to_string()))
            .collect();
        assert_eq!(
            statements,
            [
                (SyntaxKind::EXPR_STMT, String::from("a()")),
                (SyntaxKind::ERROR, String::from(declaration)),
                (SyntaxKind::EXPR_STMT, String::from("b()")),
            ]
        );
        let refused = block.children().nth(1).expect("the declaration");
        let names: Vec<String> = refused
            .children()
            .filter(|node| node.kind() == SyntaxKind::NAME_DEF)
            .map(|node| node.text().to_string())
            .collect();
        assert_eq!(names, Vec::from_iter(name), "{input}");
    }
}

#[test]
fn an_import_or_an_export_in_a_body_is_one_error() {
    let input = concat!(
        "function void f() {\n",
        "  import { a, b as c } from \"./b\"\n",
        "  export function void g() { }\n",
        "  export number d = 1\n",
        "  number e = 1\n",
        "}\n",
    );
    assert_parse(
        "import_and_export_in_a_body",
        Entry::File,
        input,
        &[
            not_in_a_body(input, "import {"),
            not_in_a_body(input, "export function"),
            not_in_a_body(input, "export number"),
        ],
    );
}

#[test]
fn a_component_and_a_lambda_hold_no_declaration_of_the_top_level_either() {
    let input = concat!(
        "component C() {\n",
        "  record Row {\n",
        "    string a\n",
        "  }\n",
        "  cookie string currency\n",
        "  <p on:click=@{() => {\n",
        "    union Shape = Circle | Square\n",
        "    save()\n",
        "  }}>a</p>\n",
        "}\n",
    );
    assert_parse(
        "top_level_declarations_in_a_component",
        Entry::File,
        input,
        &[
            not_in_a_body(input, "record Row"),
            not_in_a_body(input, "cookie string"),
            not_in_a_body(input, "union Shape"),
        ],
    );
}

/// The words are names anywhere they start no declaration.
#[test]
fn the_words_of_those_declarations_are_names_in_a_body() {
    assert_parse(
        "declaration_words_as_names_in_a_body",
        Entry::Body,
        concat!(
            "number record = 1\n",
            "record = 2\n",
            "tag(1)\n",
            "store.a = 1\n",
            "test\n",
            "for (string page of pages) { save(page, theme, config.a) }\n",
        ),
        &[],
    );
}

/// A `;` ends the item before it, a tag too, so the declaration after it is read as one.
#[test]
fn a_declaration_after_a_tag_and_a_semicolon_is_the_same_one_error() {
    let input = "page P() { <p>a</p>; record Q { string s } }\nrecord R { string s }\n";
    assert_parse(
        "record_after_a_tag_and_a_semicolon",
        Entry::File,
        input,
        &[not_in_a_body(input, "record Q { string s }")],
    );
}

/// Two mistakes: where it stands, and its missing `{`. Its `}` closes the function's block, the
/// one open there, so the function's own is the one left over (Compiler → 10. The front end → The
/// parser → Recovery, item 2).
#[test]
fn a_record_in_a_body_that_lost_its_opening_brace_leaves_its_closing_one_over() {
    let input = "function void f() {\n  a()\n  record Row string a }\n  b()\n}\n";
    assert_parse(
        "record_in_a_body_without_its_opening_brace",
        Entry::File,
        input,
        &[
            not_in_a_body(input, "record Row"),
            diag(
                Code::S022,
                at(input, "}", 1),
                "}",
                "this `}` closes nothing: no `{` is open here",
                "Remove it, or add the `{` it was meant to close.",
            ),
        ],
    );
}
