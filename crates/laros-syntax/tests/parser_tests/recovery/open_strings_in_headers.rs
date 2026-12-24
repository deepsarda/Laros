//! A string left open in a header, a lambda or an arm swallows the `{` of the block after it.
//! "What a broken string swallowed ends at that line too, with no error of its own" (Compiler →
//! 10. The front end → The parser → Recovery, rule 3): so the lines below are still that block,
//! up to its `}`, as in the text with its quote written.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::recovery::open_strings_in_brackets::{assert_one_open, left_open};
use crate::{Entry, assert_parse, at, check, diag};

#[test]
fn the_block_of_a_statement_stays_its_own() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "if (a == \"abc) {\n  b()\n}\nc()\n",
                0,
                "if (a == \"abc\") {\n  b()\n}\nc()\n",
            ),
            (
                "while (a == \"abc) {\n  b()\n}\nc()\n",
                0,
                "while (a == \"abc\") {\n  b()\n}\nc()\n",
            ),
            (
                "after(\"5s) {\n  b()\n}\nc()\n",
                0,
                "after(\"5s\") {\n  b()\n}\nc()\n",
            ),
            (
                "if (f([a, \"abc])) {\n  b()\n}\nc()\n",
                0,
                "if (f([a, \"abc\"])) {\n  b()\n}\nc()\n",
            ),
            (
                "if (a) {\n  if (b == \"abc) {\n    d()\n  }\n}\nc()\n",
                0,
                "if (a) {\n  if (b == \"abc\") {\n    d()\n  }\n}\nc()\n",
            ),
        ],
    );
}

#[test]
fn the_block_of_a_for_stays_its_own() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "for (string a of \"abc) {\n  b()\n}\nc()\n",
                0,
                "for (string a of \"abc\") {\n  b()\n}\nc()\n",
            ),
            (
                "for (string a of f(\"abc)) {\n  b()\n}\nc()\n",
                0,
                "for (string a of f(\"abc\")) {\n  b()\n}\nc()\n",
            ),
        ],
    );
}

/// The list in the header goes on, so its `{` is on the line below, where it's written.
#[test]
fn a_header_whose_list_goes_on_keeps_its_block() {
    assert_one_open(
        Entry::Body,
        &[(
            "if (f(\"abc,\n  b)) {\n  d()\n}\nc()\n",
            0,
            "if (f(\"abc\",\n  b)) {\n  d()\n}\nc()\n",
        )],
    );
}

/// The whole block was on the string's line, so the `if` has none, and that's no second error.
#[test]
fn a_block_on_the_strings_own_line_ends_with_it() {
    let input = "if (a == \"abc) { b() }\nc()\n";
    assert_parse(
        "string_left_open_before_a_block_on_its_line",
        Entry::Body,
        input,
        &[left_open(input, 0)],
    );
}

#[test]
fn the_else_after_the_block_still_belongs_to_its_if() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "if (a == \"abc) {\n  b()\n} else {\n  d()\n}\nc()\n",
                0,
                "if (a == \"abc\") {\n  b()\n} else {\n  d()\n}\nc()\n",
            ),
            (
                "if (a) {\n  b()\n} else if (a == \"abc) {\n  c()\n} else {\n  d()\n}\ne()\n",
                0,
                "if (a) {\n  b()\n} else if (a == \"abc\") {\n  c()\n} else {\n  d()\n}\ne()\n",
            ),
        ],
    );
}

#[test]
fn a_matchs_arms_stay_its_own() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "match (a == \"abc) {\n  1 => 2\n}\nc()\n",
                0,
                "match (a == \"abc\") {\n  1 => 2\n}\nc()\n",
            ),
            (
                "number n = match (s) {\n  \"abc => {\n    c()\n  }\n  \"d\" => 2\n}\nc()\n",
                0,
                "number n = match (s) {\n  \"abc\" => {\n    c()\n  }\n  \"d\" => 2\n}\nc()\n",
            ),
            (
                "number n = match (s) {\n  Circle(\"abc) => {\n    c()\n  }\n  Dot => 2\n}\nc()\n",
                0,
                "number n = match (s) {\n  Circle(\"abc\") => {\n    c()\n  }\n  Dot => 2\n}\nc()\n",
            ),
        ],
    );
}

/// The arm's `=>` and its value were on the string's line.
#[test]
fn an_arm_swallowed_whole_is_its_pattern_alone_and_the_next_arm_stays() {
    let input = "number n = match (s) {\n  \"abc => 1\n  \"d\" => 2\n}\nc()\n";
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, [left_open(input, 0)]);
    let arms: Vec<String> = checked
        .root()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::MATCH_ARM)
        .map(|node| node.text().to_string())
        .collect();
    assert_eq!(arms, ["\"abc => 1", "\"d\" => 2"]);
}

/// The string swallowed the lambda's `() =>` too, so its block is what's left of the argument, and
/// the list goes on after its `}`.
#[test]
fn a_lambdas_block_stays_the_calls_argument() {
    let input = concat!(
        "run(\"abc, () => {\n  b()\n})\n",
        "number x = run(\"abc, () => {\n  b()\n}, 3)\n",
        "run(\n  \"abc, () => {\n    b()\n  }\n)\n",
        "run([1, \"abc], () => {\n  b()\n}, 3)\n",
        "m = { \"a\": \"abc, b: () => {\n  b()\n} }\n",
        "r = R { a: \"abc, b: () => {\n  b()\n} }\n",
        "c()\n",
    );
    assert_parse(
        "strings_left_open_before_a_lambda",
        Entry::Body,
        input,
        &[0, 1, 2, 3, 6, 7].map(|nth| left_open(input, nth)),
    );
}

#[test]
fn an_if_in_markup_keeps_its_block_and_its_else() {
    assert_one_open(
        Entry::File,
        &[(
            concat!(
                "component A() {\n  <div>\n  @if (a == \"abc) {\n    <p>x</p>\n  } else {\n",
                "    <p>y</p>\n  }\n  </div>\n}\n"
            ),
            0,
            concat!(
                "component A() {\n  <div>\n  @if (a == \"abc\") {\n    <p>x</p>\n  } else {\n",
                "    <p>y</p>\n  }\n  </div>\n}\n"
            ),
        )],
    );
}

/// An `else` that the string swallowed isn't missing: the value's `if` has no second error.
#[test]
fn an_else_on_the_strings_line_is_no_missing_else() {
    for (input, nth) in [
        ("number x = if (a) \"abc else 2\nc()\n", 0),
        ("number x = if (a) { f(\"abc) } else { 2 }\nc()\n", 0),
        ("number x = if (a) { \"abc } else { 2 }\nc()\n", 0),
        ("f(if (a) \"abc else 2)\nc()\n", 0),
        ("number x = if (a == \"abc) 1 else 2\nc()\n", 0),
    ] {
        let checked = check(Entry::Body, input);
        assert_eq!(checked.diags, [left_open(input, nth)], "{input}");
        let last = checked
            .root()
            .children()
            .last()
            .map(|node| node.text().to_string());
        assert_eq!(last.as_deref(), Some("c()"), "{input}");
    }
}

/// A string left open in single quotes swallows its line the same way.
#[test]
fn an_else_on_the_line_of_a_single_quoted_string_is_no_missing_else() {
    let input = "number x = if (a) 'abc else 2\nc()\n";
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [crate::diag(
            laros_diagnostics::Code::S043,
            crate::at(input, "'abc else 2", 0),
            "'abc else 2",
            "strings use double quotes, and 'abc else 2 uses single ones",
            "Write it between double quotes, closed where the string ends.",
        )]
    );
}

/// With its `else` nowhere, the `if` that is a value lacks one, whatever its branch is.
#[test]
fn an_else_that_no_string_swallowed_is_still_missing() {
    let input = "number x = if (a) \"abc\"\nc()\n";
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [crate::diag(
            laros_diagnostics::Code::S094,
            crate::at(input, "\"abc\"", 0),
            "\"abc\"",
            "this `if` is a value, so it needs an `else`",
            "Add the `else`, like: else \"\".",
        )]
    );
}

/// The string swallows the block's `{`, and the lines below are the block all the same. A `try` has no
/// condition, and "what the statement holds adds none", so its word is the one error. A `switch` has one,
/// and the advice "shows `…` for one that has another mistake, which keeps its own error" (Statements →
/// Statements of other languages).
#[test]
fn in_a_switch_it_keeps_its_own_error_in_a_catch_it_has_none_and_the_function_below_stays() {
    for (name, word, statement, instead, is_condition) in [
        (
            "catch_with_an_open_string",
            "try",
            "try { g() } catch (\"x) {",
            "match (…) { Ok(value) => …; Err(error) => … }",
            false,
        ),
        (
            "switch_with_an_open_string",
            "switch",
            "switch (\"x) {",
            "match (…) { … }",
            true,
        ),
    ] {
        let input = in_a_function(statement);
        let mut expected = vec![diag(
            Code::S159,
            at(&input, word, 0),
            word,
            &format!("Laros has no `{word}`"),
            &format!("Write `{instead}` instead."),
        )];
        if is_condition {
            expected.push(left_open(&input, 0));
        }
        let checked = assert_parse(name, Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2, "{input}");
    }
}

/// `statement`, whose block is the lines below it, between two others in a function.
fn in_a_function(statement: &str) -> String {
    format!(
        "function void f() {{\n  a()\n  {statement}\n    b()\n    c()\n  }}\n  d()\n}}\nfunction void h() {{ }}\n"
    )
}

/// A call takes no block, so the one after an open string there is broken text of that one mistake.
/// An `effect` takes no parentheses either, but "what a broken string swallowed ends at that line too,
/// with no error of its own" (Compiler → 10. The front end → The parser → Recovery, rule 3): so the
/// string is the one mistake, and the block below stays the effect's.
#[test]
fn a_string_left_open_before_a_block_that_nothing_takes_is_one_error() {
    let input = in_a_function("save(\"x) {");
    let checked = assert_parse(
        "call_with_an_open_string_and_a_block",
        Entry::File,
        &input,
        &[left_open(&input, 0)],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);

    let input = concat!(
        "component C() {\n",
        "  effect (\"x) {\n",
        "    b()\n",
        "  }\n",
        "  <p>a</p>\n",
        "}\n",
        "function void h() { }\n",
    );
    let checked = assert_parse(
        "effect_with_an_open_string",
        Entry::File,
        input,
        &[left_open(input, 0)],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
}
