//! Which comment documents a declaration: "a comment directly above a declaration, on lines of
//! its own, is its documentation (one that ends a line of code documents nothing)", where
//! "directly above means the comment's last line is the line before the declaration's first
//! line", which is its first attribute's, and "a documentation text is one comment" (Language
//! specification → Lexical structure → Comments, rule 6).

use laros_diagnostics::Code;
use laros_hir::{ItemName, docs_for_item, lower_item_tree};
use laros_syntax::parse_file;

use crate::fp;

/// The codes of the syntax errors of `src`, and each declaration's name with its documentation:
/// a file's declarations in written order, an `impl`'s functions after it.
fn documented(src: &str) -> (Vec<Code>, Vec<(String, Option<String>)>) {
    let path = fp("lib/a.lr");
    let parsed = parse_file(&path, src);
    let (tree, map) = lower_item_tree(&path, &parsed.syntax());
    let docs = tree
        .all_items()
        .map(|item| {
            let name = if let ItemName::Ident(name) = &item.key.name {
                name.to_string()
            } else {
                format!("{:?}", item.kind())
            };
            let ptr = map.item_ptr(&item.key).expect("a pointer");
            (name, docs_for_item(&parsed.syntax(), &ptr))
        })
        .collect();
    (parsed.errors().iter().map(|d| d.code).collect(), docs)
}

/// Asserts that `src` has no syntax error, and its declarations' documentation.
fn assert_docs(src: &str, docs: &[(&str, Option<&str>)]) {
    let expected: Vec<(String, Option<String>)> = docs
        .iter()
        .map(|&(name, text)| (String::from(name), text.map(String::from)))
        .collect();
    assert_eq!(documented(src), (vec![], expected), "{src}");
}

#[test]
fn a_comment_on_the_line_above_is_the_documentation() {
    assert_docs(
        "<!-- Adds one. -->\nfunction void f() { }\n",
        &[("f", Some("Adds one."))],
    );
    // Indented, as in a file whose declarations are.
    assert_docs(
        "  <!-- Adds one. -->\n\tfunction void f() { }\n",
        &[("f", Some("Adds one."))],
    );
    // Spaces after the comment are no code.
    assert_docs(
        "<!-- Adds one. -->  \nfunction void f() { }\n",
        &[("f", Some("Adds one."))],
    );
    // Below another declaration, and an import.
    assert_docs(
        concat!(
            "import { Order } from \"./orders\"\n",
            "<!-- One order's lines. -->\n",
            "record Lines { Order order }\n",
            "<!-- Adds one. -->\n",
            "function void f() { }\n",
        ),
        &[
            ("Lines", Some("One order's lines.")),
            ("f", Some("Adds one.")),
        ],
    );
}

#[test]
fn a_comment_that_spans_lines_or_holds_another_is_one_documentation() {
    assert_docs(
        "<!-- Lists the posts for the blog's front page,\n     newest first. -->\nfunction void f() { }\n",
        &[(
            "f",
            Some("Lists the posts for the blog's front page,\n     newest first."),
        )],
    );
    assert_docs(
        "<!--\n  Adds one.\n-->\nfunction void f() { }\n",
        &[("f", Some("Adds one."))],
    );
    assert_docs(
        "<!-- Adds one <!-- not two --> to it. -->\nfunction void f() { }\n",
        &[("f", Some("Adds one <!-- not two --> to it."))],
    );
}

/// "Wherever a line break of the file is part of a text, in a string, in markup or in a comment
/// that documents a declaration, it's `\n`" (Lexical structure → Source text). A carriage return
/// that no line feed follows is no line break, and stays.
#[test]
fn a_line_break_inside_the_documentation_is_a_line_feed_whatever_the_file_uses() {
    for written in [
        "<!-- Lists the posts,\n     newest first.\n\n     Ten at most. -->\n",
        "<!--\n  Lists the posts,\n     newest first.\n\n     Ten at most.\n-->\n",
        "  <!-- Lists the posts,\n     newest first.\n\n     Ten at most. -->\n  @public\n",
    ] {
        let src = format!("{written}function void f() {{ }}\n");
        let docs = "Lists the posts,\n     newest first.\n\n     Ten at most.";
        assert_docs(&src, &[("f", Some(docs))]);
        assert_docs(&src.replace('\n', "\r\n"), &[("f", Some(docs))]);
        // Both in one file: only the first line ends in `\r\n`.
        assert_docs(&src.replacen('\n', "\r\n", 1), &[("f", Some(docs))]);
    }
    assert_docs(
        "<!-- One\rtwo\r\r\nthree. -->\r\nfunction void f() { }\r\n",
        &[("f", Some("One\rtwo\r\nthree."))],
    );
}

#[test]
fn a_windows_line_break_and_a_byte_order_mark_change_nothing() {
    assert_docs(
        "<!-- Adds one. -->\r\nfunction void f() { }\r\n\r\n<!-- Nothing's. -->\r\n\r\nfunction void g() { }\r\n",
        &[("f", Some("Adds one.")), ("g", None)],
    );
    assert_docs(
        "\u{feff}<!-- Adds one. -->\nfunction void f() { }\n",
        &[("f", Some("Adds one."))],
    );
    assert_docs(
        "\u{feff}<!-- Adds one. --> function void f() { }\n",
        &[("f", None)],
    );
}

/// "A declaration with attributes starts at its first attribute."
#[test]
fn a_comment_above_the_first_attribute_is_the_documentation_and_one_below_it_is_not() {
    assert_docs(
        "<!-- Adds one. -->\n@public\n@fresh(10m)\nfunction void f() { }\n",
        &[("f", Some("Adds one."))],
    );
    assert_docs(
        "@public\n<!-- Why it's public. -->\nfunction void f() { }\n",
        &[("f", None)],
    );
}

#[test]
fn of_two_comments_above_only_the_lower_is_the_documentation() {
    assert_docs(
        "<!-- A heading. -->\n<!-- Adds one. -->\nfunction void f() { }\n",
        &[("f", Some("Adds one."))],
    );
    // On one line, neither has a line of its own.
    assert_docs(
        "<!-- A heading. --> <!-- Adds one. -->\nfunction void f() { }\n",
        &[("f", None)],
    );
}

#[test]
fn a_comment_with_a_blank_line_below_it_documents_nothing() {
    assert_docs(
        "<!-- A heading. -->\n\nfunction void f() { }\n",
        &[("f", None)],
    );
    // A line of spaces is a blank line.
    assert_docs(
        "<!-- A heading. -->\n  \nfunction void f() { }\n",
        &[("f", None)],
    );
}

#[test]
fn a_comment_on_a_line_that_holds_code_documents_nothing() {
    // It ends the line of the declaration above, on one line or over two.
    assert_docs(
        "function void f() { } <!-- Done. -->\nfunction void g() { }\n",
        &[("f", None), ("g", None)],
    );
    assert_docs(
        "function void f() { } <!-- Done,\n  and gone. -->\nfunction void g() { }\n",
        &[("f", None), ("g", None)],
    );
    // It stands on the declaration's own line.
    assert_docs("<!-- Adds one. --> function void f() { }\n", &[("f", None)]);
    assert_docs(
        "<!-- Adds\n  one. --> function void f() { }\n",
        &[("f", None)],
    );
}

#[test]
fn an_impls_first_function_has_the_comment_on_the_line_above_it() {
    assert_docs(
        concat!(
            "record Money { number cents }\n",
            "<!-- What an amount can do. -->\n",
            "impl Money {\n",
            "  <!-- Whether nothing is left. -->\n",
            "  function boolean isZero() { return self.cents == 0 }\n",
            "  <!-- Without its cents. -->\n",
            "  function number whole() { return self.cents }\n",
            "}\n",
        ),
        &[
            ("Money", None),
            ("Impl", Some("What an amount can do.")),
            ("isZero", Some("Whether nothing is left.")),
            ("whole", Some("Without its cents.")),
        ],
    );
    // The comment ends the line of the `impl`'s `{`.
    assert_docs(
        concat!(
            "record Money { number cents }\n",
            "impl Money { <!-- What an amount can do. -->\n",
            "  function boolean isZero() { return self.cents == 0 }\n",
            "}\n",
        ),
        &[("Money", None), ("Impl", None), ("isZero", None)],
    );
}

/// "A `-->` outside a comment is … a compile error in code": it's trivia, and no comment.
#[test]
fn a_stray_comment_end_above_a_declaration_documents_nothing() {
    assert_eq!(
        documented("-->\nfunction void f() { }\n"),
        (vec![Code::S005], vec![(String::from("f"), None)])
    );
}
