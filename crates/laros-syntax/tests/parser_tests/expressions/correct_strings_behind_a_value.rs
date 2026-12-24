//! Correct code that looks most like a string in backticks behind a value, or like one behind type
//! arguments: it has no error. "A name written directly before a string literal, with no space, tags it",
//! and "behind a member, a call, an index or type arguments the string is an argument" (Language
//! specification → Lexical structure → Literals → Strings → Tagged strings). A `<` whose `>` stands before
//! a string compares (Language specification → Markup → Where a tag can start, rule 3).

use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

/// Tagged strings, calls whose argument is a string, and comparisons with one.
const CORRECT: [&str; 32] = [
    "sql\"x\"",
    "sql\"\"",
    "sql\"x ${a} y\"",
    "sql\"x ${f(\"y\")}\"",
    "sql\"\"\"\n  x ${a}\n  \"\"\"",
    "sql\"x\".trim()",
    "f(sql\"x\", \"y\")",
    "[sql\"x\", sql\"y\"]",
    "f(\"x\")",
    "f(\"x ${sql\"y\"}\")",
    "styled.button(\"color: red\")",
    "styled.button(\"color: ${a}\").trim()",
    "styled.button(\"\"\"\n  color: red;\n  \"\"\")",
    "styled(Link)(\"a\")",
    "tags[0](\"a\")",
    "a?.b(\"c\")",
    "css<Props>(\"a\")",
    "css<Map<string, A>, B?>(\"a\")",
    "styled.h1<Props>(\"a\")",
    "m[\"a\"]",
    "\"styled.button`color: red`\"",
    "\"css<Props>`a`\"",
    "a > \"d\"",
    "a >\"d\"",
    "a<b && c>\"d\"",
    "a<b || c>\"d\"",
    "a < b && c > \"d\"",
    "f(a < b, c > \"d\")",
    "f(a<b, c>\"d\")",
    "[a < b, c > \"d\"]",
    "f(a < b, \"d\")",
    "if (a < b) \"c\" else \"d\"",
];

/// Places with `§` for a value.
const PLACES: [(Entry, &str); 9] = [
    (Entry::Body, "x = §\ny = \"a\"\n"),
    (Entry::Body, "x = §"),
    (Entry::Body, "x = g(§, 1)\ny = \"a\"\n"),
    (Entry::Body, "x = [§, \"a\"]\ny = \"a\"\n"),
    (Entry::Body, "x = (§)\ny = \"a\"\n"),
    (Entry::Body, "x = { a: §, b: \"a\" }\ny = \"a\"\n"),
    (Entry::Body, "return §\n"),
    (Entry::File, "T b = §\nstring c = \"a\"\n"),
    (
        Entry::File,
        "component C() {\n  <p title=@{§} id=\"a\">x</p>\n  <b>y</b>\n}\n",
    ),
];

#[test]
fn a_correct_string_behind_a_name_a_call_or_a_comparison_has_no_error() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for correct in CORRECT {
            let input = text.replace('§', correct);
            let found = check(entry, &input).diags;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * CORRECT.len());
}

/// Backticks are only text in a page's text, in a quoted value and in a comment.
#[test]
fn a_tagged_string_of_javascript_in_text_has_no_error() {
    for input in [
        "<p>Write styled.button`color: red` or css<b>x</b>`a`</p>\n",
        "<p title=\"styled(Link)`a`\">x</p>\n",
        "<p>x</p>\n<!-- styled.button`color: red` -->\n",
    ] {
        assert_eq!(check(Entry::Content, input).diags, [], "{input}");
    }
}

#[test]
fn the_tree_of_correct_strings_behind_names_calls_and_comparisons() {
    assert_parse(
        "correct_strings_behind_values",
        Entry::Body,
        concat!(
            "x = f(sql\"a ${b}\", styled.h1<Props>(\"c\"))\n",
            "y = styled(Link)(\"d\")\n",
            "z = a<b && c>\"d\"\n",
            "f(a < b, c > \"d\")\n",
        ),
        &[],
    );
}
