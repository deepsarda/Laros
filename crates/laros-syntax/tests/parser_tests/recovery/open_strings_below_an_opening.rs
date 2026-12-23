//! A string left open whose text closes a bracket of a line above. "A bracket opened on an earlier
//! line ends there too when the string's text closes it and opens a block after it: `"x) {` below
//! `function void f(` is one error, and the lines after it are the function's body" (Compiler →
//! 10. The front end → The parser → Recovery, rule 3).

use laros_syntax::SyntaxKind;

use crate::recovery::open_strings_in_brackets::{assert_one_open, left_open};
use crate::{Entry, assert_parse};

#[test]
fn the_body_of_a_declaration_whose_parameters_it_closes_is_the_lines_below() {
    let input = concat!(
        "function void f(\n  \"x) {\n  g()\n  h()\n}\n",
        "component C(\n  \"x) {\n  number n = 1\n  <p>@{n}</p>\n}\n",
        "function void k(\n  string a,\n  \"x) {\n  g()\n}\n",
        "number last = 1\n",
    );
    let checked = assert_parse(
        "string_that_closes_the_parameters_above",
        Entry::File,
        input,
        &[
            left_open(input, 0),
            left_open(input, 1),
            left_open(input, 2),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::BLOCK), 3);
}

/// The clause is in the string's text too, and its `{` after it.
#[test]
fn a_clause_between_the_parameters_and_the_body_is_swallowed_with_them() {
    let input = concat!(
        "expose function void f(\n  \"x) requires Admin {\n  g()\n  h()\n}\n",
        "component C(\n  \"x) uses Theme, Cart {\n  number n = 1\n  <p>@{n}</p>\n}\n",
        "number last = 1\n",
    );
    let checked = assert_parse(
        "string_that_closes_the_parameters_above_a_clause",
        Entry::File,
        input,
        &[left_open(input, 0), left_open(input, 1)],
    );
    assert_eq!(checked.count(SyntaxKind::BLOCK), 2);
}

#[test]
fn the_block_of_a_statement_whose_header_it_closes_is_the_lines_below() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "if (\n  \"x) {\n  b()\n}\nc()\n",
                0,
                "if (\n  \"x\") {\n  b()\n}\nc()\n",
            ),
            (
                "if (a &&\n    b == \"x) {\n  b()\n} else {\n  d()\n}\nc()\n",
                0,
                "if (a &&\n    b == \"x\") {\n  b()\n} else {\n  d()\n}\nc()\n",
            ),
            (
                "while (\n  \"x) {\n  b()\n}\nc()\n",
                0,
                "while (\n  \"x\") {\n  b()\n}\nc()\n",
            ),
            (
                "for (string a of\n    \"x) {\n  b()\n}\nc()\n",
                0,
                "for (string a of\n    \"x\") {\n  b()\n}\nc()\n",
            ),
            (
                "match (\n  \"x) {\n  1 => b()\n  _ => d()\n}\nc()\n",
                0,
                "match (\n  \"x\") {\n  1 => b()\n  _ => d()\n}\nc()\n",
            ),
            (
                "after(\n  \"x) {\n  b()\n}\nc()\n",
                0,
                "after(\n  \"x\") {\n  b()\n}\nc()\n",
            ),
        ],
    );
}

/// Its text closes the call's `(` and opens a `(` or a `[` that ends with its line, and no block.
/// "A list goes on when the line after plainly continues it, as after a trailing `,`", so the
/// arguments below are the call's.
#[test]
fn a_call_goes_on_below_a_string_that_closes_it_and_opens_no_block() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "f(\n  \"a) (b,\n  c,\n  d\n)\nh()\n",
                0,
                "f(\n  \"a\",\n  c,\n  d\n)\nh()\n",
            ),
            (
                "f(\n  \"a) [b,\n  c,\n  d\n)\nh()\n",
                0,
                "f(\n  \"a\",\n  c,\n  d\n)\nh()\n",
            ),
            (
                "l = [\n  \"a] (b,\n  c,\n  d\n]\nh()\n",
                0,
                "l = [\n  \"a\",\n  c,\n  d\n]\nh()\n",
            ),
            (
                "f(\n  1, \"a),\n  c\n)\nh()\n",
                0,
                "f(\n  1, \"a\",\n  c\n)\nh()\n",
            ),
        ],
    );
}
