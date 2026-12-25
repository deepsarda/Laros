//! "A line break ends a statement when the last token on the line can end one" (Language
//! specification → Lexical structure → Statements and line breaks), and "a `;` may stand in its
//! place". So two complete lines are two statements, though the second starts with a token that
//! could go on with the first on one line: a `(`, a `[`, a `{` or a tag.

use laros_diagnostics::Code;

use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, at, check, diag};

/// Statements that end with each token that can end one.
const COMPLETE: [&str; 39] = [
    // A name, a type's too, a member that is a reserved word, and the words that are values.
    "a",
    "x = Todo",
    "a.b",
    "a.if",
    "true",
    "null",
    "nothing",
    "notFound",
    "self",
    // Literals.
    "1",
    "2.5",
    "\"s\"",
    "\"s @{a}\"",
    "css\".a { }\"",
    "5m",
    "10MB",
    "50pct",
    // Closing brackets, a `?` and a tag.
    "f(1)",
    "(a)",
    "l[0]",
    "[1, 2]",
    "{ \"a\": 1 }",
    "Todo { a: 1 }",
    "load()?",
    "<b/>",
    "<b>x</b>",
    // A type after `is`, and type arguments.
    "x = a is number",
    "x = a is List<string>",
    // Words that stand alone.
    "return",
    "raise",
    "break",
    "continue",
    // Declarations, an assignment, and statements with a body.
    "number n = 1",
    "x += a",
    "if (a) { b() }",
    "if (a) { b() } else { c() }",
    "while (a) { b() }",
    "match (a) { _ => b() }",
    "function void g() { }",
];

/// Lines that start a statement of their own after a complete one.
const NEXT: [&str; 28] = [
    "b",
    "b()",
    "(b)",
    "(b).c()",
    "[b]",
    "[b].first",
    "{ \"b\": 1 }",
    "!b",
    "await b()",
    "\"t\"",
    "2",
    "5s",
    "self.b()",
    "<p>x</p>",
    "<p/>",
    "b = 1",
    "number y = 1",
    "List<string> y = []",
    "mut string y = \"\"",
    "() => 1",
    "(number m) => m",
    "if (b) { c() }",
    "match (b) { _ => 1 }",
    "return b",
    "function void h() { }",
    // "The clause words and `cleanup` are ordinary names anywhere else."
    "cleanup()",
    "requires = 1",
    "where",
];

#[test]
fn two_complete_lines_are_two_statements() {
    for first in COMPLETE {
        let alone = check(Entry::Body, first);
        assert_eq!(alone.diags, [], "{first:?}");
        let first_tree = without_trivia(&alone.root());
        for second in NEXT {
            let alone = check(Entry::Body, second);
            assert_eq!(alone.diags, [], "{second:?}");
            // The root's own line, then the statements of both.
            let mut expected = first_tree.clone();
            expected.extend_from_slice(&without_trivia(&alone.root())[1..]);
            for between in ["\n", "\r\n", "\n\n  ", " <!-- a note -->\n", "; ", ";\n"] {
                let input = format!("{first}{between}{second}\n");
                let checked = check(Entry::Body, &input);
                assert_eq!(checked.diags, [], "{input:?}");
                assert_eq!(without_trivia(&checked.root()), expected, "{input:?}");
            }
        }
    }
}

/// "The innermost brackets decide: a block inside parentheses, like the body of a lambda passed as
/// an argument, ends its statements at line breaks as usual."
#[test]
fn a_block_inside_brackets_ends_its_statements_at_line_breaks() {
    assert_parse(
        "statements_of_a_block_inside_brackets",
        Entry::Body,
        concat!(
            "f(() => {\n  a\n  (b)\n  c\n  [0]\n}, 1)\n",
            "x = [match (a) {\n  1 => b\n  -1 => c\n  _ => d\n}]\n",
            "y = { \"a\": () => {\n  b()\n  <p>x</p>\n} }\n",
        ),
        &[],
    );
}

/// "The one token that reads two ways is `-`", so such a line is an error, and what it holds is a
/// value of its own.
#[test]
fn a_line_that_starts_with_a_minus_after_a_complete_one_is_an_error_at_it() {
    for (above, minus, value) in [
        ("a", "- ", "b"),
        ("f(1)", "-", "b"),
        ("(a)", "- ", "b"),
        ("l[0]", "-", "b"),
        ("number x = a", "  - ", "b"),
        ("x += a", "- ", "b"),
        ("return a", "- ", "b"),
        ("{ \"a\": 1 }", "-", "b"),
    ] {
        let input = format!("{above}\n{minus}{value}\nend()\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(
            checked.diags,
            [diag(
                Code::S017,
                at(&input, "\n", 0).end + minus.len() - minus.trim_start().len()
                    ..at(&input, "\n", 0).end + minus.trim_end().len(),
                "-",
                "this line starts with `-`, which could subtract from the line above or start a new value",
                &format!("Put the `-` at the end of the line above, or write `(-{value})`."),
            )],
            "{input:?}"
        );
    }
}

/// "The tree holds the declaration of `change`, complete, then an `EXPR_STMT` holding `-discount`
/// as a negation" (Compiler → 10. The front end → The parser → Where a statement ends).
#[test]
fn a_line_that_starts_with_a_minus_is_a_statement_that_negates() {
    let input = "number change = paid\n  - discount\nend()\n";
    assert_parse(
        "minus_below_a_complete_line",
        Entry::Body,
        input,
        &[diag(
            Code::S017,
            at(input, "-", 0),
            "-",
            "this line starts with `-`, which could subtract from the line above or start a new value",
            "Put the `-` at the end of the line above, or write `(-discount)`.",
        )],
    );
}

/// "Where a line break separates the items, rule 2 holds between them as it does between
/// statements: a line that starts with `-` below a complete field of a record literal is the same
/// error." A value alone is no field, so `(-c)` is no way to write it there. What separates the
/// entries of a map is a comma alone, so there a `-` subtracts.
#[test]
fn a_line_that_starts_with_a_minus_below_a_field_of_a_record_literal_is_the_same_error() {
    let input = "x = Todo {\n  a: b\n  - c\n  d: 1\n}\ny = 2\n";
    assert_parse(
        "minus_below_a_field_of_a_record_literal",
        Entry::Body,
        input,
        &[diag(
            Code::S017,
            at(input, "-", 0),
            "-",
            "this line starts with `-`, which could subtract from the line above or start a new value",
            "Put the `-` at the end of the line above.",
        )],
    );
    assert_parse(
        "minus_below_a_value_of_a_map",
        Entry::Body,
        "x = {\n  \"a\": b\n  - c,\n  \"d\": 1\n}\n",
        &[],
    );
}

/// "Inside the braces of a `match`, a line that starts with `-` starts an arm."
#[test]
fn a_line_that_starts_with_a_minus_in_a_match_is_an_arm() {
    for value in [
        "a",
        "f(1)",
        "1",
        "(a)",
        "l[0]",
        "\"s\"",
        "{ \"a\": 1 }",
        "<b/>",
    ] {
        let below = format!("match (x) {{\n  1 => {value}\n  -1 => b\n  - 2 => c\n  _ => d\n}}\n");
        let on_one_line = format!("match (x) {{ 1 => {value}; -1 => b; - 2 => c; _ => d }}\n");
        let (below_, one) = (check(Entry::Body, &below), check(Entry::Body, &on_one_line));
        assert_eq!(below_.diags, [], "{below:?}");
        assert_eq!(one.diags, [], "{on_one_line:?}");
        assert_eq!(
            without_trivia(&below_.root()),
            without_trivia(&one.root()),
            "{below:?}"
        );
    }
}

/// The value is whole in the fix, as `-discount` is in the spec's.
#[test]
fn the_fix_for_a_line_that_starts_with_a_minus_writes_its_whole_value() {
    for value in ["1", "b.c", "f(1)", "l[0]", "b.c(1).d"] {
        let input = format!("a\n-{value}\n");
        assert_eq!(
            check(Entry::Body, &input).diags,
            [diag(
                Code::S017,
                2..3,
                "-",
                "this line starts with `-`, which could subtract from the line above or start a new value",
                &format!("Put the `-` at the end of the line above, or write `(-{value})`."),
            )],
            "{input:?}"
        );
    }
}

/// `per` is a name but between a number and a duration, and it isn't one of the tokens that go on
/// from a complete line.
#[test]
fn a_line_that_starts_with_per_below_a_number_is_a_statement_of_its_own() {
    let input = "x = 10\nper = 1m\ny = 5\nper.z()\n";
    let checked = assert_parse("per_as_a_name_below_a_number", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 4);

    let input = "x = 10\nper 1m\ny = 2\n";
    let expected = [diag(
        Code::S067,
        at(input, "1m", 0),
        "1m",
        "`1m` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does",
        "Put `1m` on a line of its own, or write `;` before it.",
    )];
    assert_parse("rate_broken_before_its_per", Entry::Body, input, &expected);
}
