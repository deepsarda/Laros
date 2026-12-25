//! A body whose `{` is left out, with its first statement on the header's line and its `}` after
//! it: `component C()  <p>a</p> }`. The `{` is the one thing missing, so it's one error where it
//! goes, and "everything around it" is intact (Compiler → 10. The front end → The parser →
//! Recovery): the statements are the body, the `}` closes it, and the declaration below stays.

use super::missing_before;
use crate::reads_as::assert_reads_as;
use crate::{Entry, assert_parse};

/// The declaration below each body.
const BELOW: &str = "record R { string s }\n";

/// Statements that code and markup both hold, each with its first token.
const STATEMENTS: [(&str, &str); 9] = [
    ("if (a) { b() }", "if"),
    ("for (T t of l) { b() }", "for"),
    ("while (a) { b() }", "while"),
    ("match (a) { _ => b() }", "match"),
    ("mut number n = 1", "mut"),
    ("number n = 1", "number"),
    ("List<string> l = a", "List"),
    ("log.info(a)", "log"),
    ("b(a)", "b"),
];

/// Asserts that `header` and `statement` with no `{` between them are one error behind the header, before
/// `found`, the statement's first token, and read as they do with the `{`.
#[track_caller]
fn assert_only_the_brace_is_missing(header: &str, (statement, found): (&str, &str)) {
    let input = format!("{header}  {statement} }}\n{BELOW}");
    let nth = header.matches(found).count();
    assert_reads_as(
        Entry::File,
        &input,
        &format!("{header} {{ {statement} }}\n{BELOW}"),
        &[],
        &[missing_before(&input, "`{`", found, nth)],
    );
}

#[test]
fn a_tag_on_the_header_line_starts_the_body() {
    for header in ["component C()", "page P()", "layout L(Markup children)"] {
        for markup in ["<p>a</p>", "<Card/>", "<p>a</p>; <b>c</b>", "<br>"] {
            assert_only_the_brace_is_missing(header, (markup, "<"));
        }
    }
}

#[test]
fn any_statement_on_the_header_line_starts_the_body() {
    for header in [
        "component C()",
        "page P()",
        "layout L(Markup children)",
        "function void f()",
        "test \"t\"",
    ] {
        for statement in STATEMENTS {
            assert_only_the_brace_is_missing(header, statement);
        }
    }
    for statement in [("return a", "return"), ("return", "return"), ("n = 1", "n")] {
        assert_only_the_brace_is_missing("function void g()", statement);
    }
}

#[test]
fn the_tree_of_a_component_without_its_opening_brace_keeps_its_markup() {
    let input = "component C()  <p>a</p> }\nrecord R { string s }\n";
    assert_parse(
        "component_without_its_opening_brace_on_one_line",
        Entry::File,
        input,
        &[missing_before(input, "`{`", "<", 0)],
    );
}
