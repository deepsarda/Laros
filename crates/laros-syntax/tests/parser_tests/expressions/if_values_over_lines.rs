//! "An `if` that gives a value isn't complete before its `else` either. So between its condition
//! and the `else`, a value without braces goes on over line breaks as it does in brackets, and a
//! line there may start with `(`, `[` or `-` too: `b` above `(c) else d` is the call `b(c)`. Only
//! in an arm of a `match` does a line that starts with `-` still start the next arm" (Language
//! specification → Lexical structure → Statements and line breaks).

use laros_diagnostics::Code;

use crate::reads_as::{assert_goes_on, without_trivia};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What the line below a value may start with, and go on with it: each makes it a call, an index
/// or a subtraction.
const GOES_ON: [&str; 7] = ["(c)", "[c]", "- c", "-c", "(c, 1).d", "[0](c)", "- c - 1"];

#[test]
fn a_call_an_index_and_a_subtraction_go_on_below_an_ifs_value() {
    assert_parse(
        "if_values_that_go_on_below",
        Entry::Body,
        concat!(
            "x = if (a) b\n  (c) else d\n",
            "x = if (a) b\n  [c] else d\n",
            "x = if (a) b\n  - c else d\n",
        ),
        &[],
    );
}

/// Each line goes on with the value above it, however many there are.
#[test]
fn an_ifs_value_goes_on_over_many_lines() {
    assert_parse(
        "if_value_over_many_lines",
        Entry::Body,
        concat!(
            "x = if (a)\n",
            "  b\n",
            "  (c)\n",
            "\n",
            "  [0] <!-- the first -->\n",
            "  .d\n",
            "  - 1\n",
            "  else\n",
            "  e\n",
            "end()\n",
        ),
        &[],
    );
}

/// The rule is the `if`'s, wherever it gives its value.
#[test]
fn an_ifs_value_goes_on_below_wherever_the_if_stands() {
    for (entry, before, after) in [
        (Entry::Body, "x = if (a) b", "else d"),
        (Entry::Body, "x += if (a) b", "else d"),
        (Entry::Body, "number x = if (a) b", "else d"),
        (Entry::Body, "return if (a) b", "else d"),
        (Entry::Body, "x = 1 + if (a) b", "else d"),
        // An `else if`, whose own condition is behind the value.
        (Entry::Body, "x = if (a) 1 else if (b) c", "else d"),
        (Entry::Body, "x = if (a) b", "else if (d) e else f"),
        // An `if` in an `if`: before its own `else`, and before the outer one's.
        (Entry::Body, "x = if (a) if (b) c", "else d else e"),
        (Entry::Body, "x = if (a) if (b) c else d", "else e"),
        // A lambda's value, and a lambda that is the `if`'s.
        (Entry::Body, "f = () => if (a) b", "else d"),
        (Entry::Body, "x = if (a) () => b", "else d"),
        (Entry::Body, "x = if (a) (number n) => n + b", "else d"),
        // In brackets, and as the value of a field, whose own items end at line breaks.
        (Entry::Body, "f(1, if (a) b", "else d)"),
        (Entry::Body, "x = { \"a\": if (a) b", "else d }"),
        (
            Entry::Body,
            "x = Todo {\n  a: if (a) b",
            "else d\n  e: 1\n}",
        ),
        // An insertion's value, a constant's of the file and a setting's.
        (Entry::Content, "<p>@{ if (a) b", "else d }</p>"),
        (Entry::File, "number x = if (a) b", "else d"),
        (Entry::Config, "x: if (a) b", "else d"),
    ] {
        for line in GOES_ON {
            goes_on(entry, before, &format!("{line} {after}"));
        }
    }
}

/// [`assert_goes_on`], with the line that follows it as `entry` has it.
fn goes_on(entry: Entry, first: &str, second: &str) {
    if entry == Entry::Body {
        return assert_goes_on(entry, first, second);
    }
    let whole = check(entry, &format!("{first} {second}\n"));
    assert_eq!(whole.diags, [], "{first} {second}");
    for between in ["\n", "\n  ", "\r\n\r\n  ", " <!-- a note -->\n  "] {
        let input = format!("{first}{between}{second}\n");
        let checked = check(entry, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&whole.root()),
            "{input:?}"
        );
    }
}

/// "As it does in brackets": what goes on below there goes on here too.
#[test]
fn whatever_goes_on_in_brackets_goes_on_below_an_ifs_value() {
    for (first, second) in [
        ("x = if (a) Todo", "{ a: 1 } else d"),
        ("x = if (a) 5", "per 1m else d"),
        ("x = if (a) b", "< c else d"),
        // The value's first line, below the condition.
        ("x = if (a)", "b else d"),
        ("x = if (a)", "(b) else d"),
        ("x = if (a)", "[b] else d"),
        ("x = if (a)", "- b else d"),
        ("x = if (a) 1 else if (b)", "- c else d"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// A call and an index go on in an arm as anywhere else, since no arm starts with a `(` or a `[`.
#[test]
fn a_call_and_an_index_go_on_below_the_value_of_an_if_in_an_arm() {
    for line in ["(c)", "[c]", "(c, 1).d", "[0](c)"] {
        for (before, after) in [
            ("1 => if (a) b", "else d"),
            ("1 => if (a) 1 else if (b) c", "else d"),
            ("1 => if (a) { 1 } else if (b) c", "else d"),
            ("1 => () => if (a) b", "else d"),
        ] {
            assert_goes_on(
                Entry::Body,
                &format!("x = match (k) {{\n  0 => 1\n  {before}"),
                &format!("{line} {after}\n  _ => e\n}}"),
            );
        }
    }
    assert_parse(
        "if_values_of_arms_that_go_on_below",
        Entry::MatchArms,
        "1 => if (a) b\n  (c) else d\n2 => if (a) b\n  [c] else d\n_ => e\n",
        &[],
    );
}

/// The innermost braces or brackets decide: an `if` in a block or in parentheses inside an arm is
/// no arm's, so a `-` subtracts there.
#[test]
fn a_minus_subtracts_below_an_ifs_value_in_a_block_or_brackets_inside_an_arm() {
    for (before, after) in [
        ("1 => { x = if (a) b", "else d }"),
        ("1 => f(if (a) b", "else d)"),
        ("1 => [if (a) b", "else d]"),
        ("1 => (if (a) b", "else d)"),
    ] {
        assert_goes_on(
            Entry::Body,
            &format!("match (k) {{\n  {before}"),
            &format!("- c {after}\n  -1 => c\n  _ => e\n}}"),
        );
    }
}

/// Braces inside the value have their own rules: a block's statements, a `match`'s arms and a
/// record's fields end at line breaks there, and the value goes on after the `}`.
#[test]
fn braces_inside_an_ifs_value_end_what_they_hold_at_line_breaks() {
    assert_parse(
        "braces_inside_if_values_over_lines",
        Entry::Body,
        concat!(
            "x = if (a) {\n  b\n  (c)\n} else d\n",
            "x = if (a) () => {\n  b\n  [c]\n} else d\n",
            "x = if (a) match (k) {\n  1 => b\n  -1 => c\n  _ => d\n}\n  .e else f\n",
            "x = if (a) Todo {\n  b: c\n  d: 1\n}\n  .e else f\n",
        ),
        &[],
    );
    let input = "x = if (a) () => {\n  b\n  - c\n} else d\nend()\n";
    assert_eq!(
        check(Entry::Body, input).diags,
        [minus_below(at(input, "-", 0), "c")]
    );
}

fn minus_below(at: std::ops::Range<usize>, value: &str) -> Diag {
    diag(
        Code::S017,
        at,
        "-",
        "this line starts with `-`, which could subtract from the line above or start a new value",
        &format!("Put the `-` at the end of the line above, or write `(-{value})`."),
    )
}

/// "Type arguments and type parameters open on the line of the name they belong to, in a header
/// and inside parentheses too", so `<Todo>` is no part of the name above it.
#[test]
fn type_arguments_below_an_ifs_value_are_one_error() {
    let input = "x = if (a) b\n  <Todo>(c) else d\nend()\n";
    assert_parse(
        "type_arguments_below_an_if_value",
        Entry::Body,
        input,
        &[diag(
            Code::S140,
            at(input, "<Todo>", 0),
            "<Todo>",
            "`<Todo>` can't stand here: type arguments go right after a function's name",
            "Call the function by its name, like `name<Todo>(…)`, or remove `<Todo>`.",
        )],
    );
}

/// The `-` starts the next arm, so the `if` above it has no `else`, and is a statement whose
/// branch needs its braces. That's one error, and `- c`, which is no pattern, is another.
#[test]
fn a_minus_below_the_value_of_an_if_in_an_arm_starts_the_next_arm() {
    let input = "x = match (k) {\n  1 => if (a) b\n  - c else d\n  _ => e\n}\nend()\n";
    let expected = |item: &str, found: &str| {
        diag(
            Code::S020,
            at(input, found, 0),
            found,
            &format!("expected {item}, found `{found}`"),
            &format!("Add {item} here."),
        )
    };
    assert_parse(
        "minus_below_the_value_of_an_if_in_an_arm",
        Entry::Body,
        input,
        &[expected("`{`", "b"), expected("a pattern", "-")],
    );
}

/// The error of an `if` whose `else` was forgotten: at the value the `else` should follow.
fn no_else(input: &str, value: &str) -> Diag {
    diag(
        Code::S094,
        at(input, value, 0),
        value,
        "this `if` is a value, so it needs an `else`",
        "Add the `else`, like: else \"\".",
    )
}

/// The trees of `statements`, each parsed alone, one below the other.
fn trees(statements: &[&str]) -> Vec<String> {
    let mut lines = Vec::new();
    for statement in statements {
        let alone = without_trivia(&check(Entry::Body, statement).root());
        let skip = usize::from(!lines.is_empty());
        lines.extend_from_slice(&alone[skip..]);
    }
    lines
}

/// A line that goes on with the value is part of it, `else` or not, and any other is a statement of
/// its own. Either way what stands below is as written.
#[test]
fn a_forgotten_else_is_one_error_whatever_the_next_line_starts_with() {
    for next in [
        "c",
        "c()",
        "c = 1",
        "number y = 1",
        "List<string> y = []",
        "mut string y = \"\"",
        "\"t\"",
        "2",
        "!c",
        "await c()",
        "self.c()",
        "() => 1",
        "{ \"c\": 1 }",
        "<p>x</p>",
        "<p/>",
        "if (c) { d() }",
        "if (c) { d() } else { e() }",
        "for (string s of l) { d() }",
        "match (c) { _ => 1 }",
        "return c",
        "function void h() { }",
    ] {
        for value in ["b", "f(1)", "1", "if (c) 1 else 2"] {
            let first = format!("x = if (a) {value}");
            let input = format!("{first}\n{next}\nend()\nz = 3\n");
            let checked = check(Entry::Body, &input);
            assert_eq!(checked.diags, [no_else(&input, value)], "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()),
                trees(&[&first, next, "end()", "z = 3"]),
                "{input:?}"
            );
        }
    }
    for line in GOES_ON {
        let value = format!("b\n{line}");
        let input = format!("x = if (a) {value}\nend()\nz = 3\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [no_else(&input, &value)], "{input:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            trees(&[&format!("x = if (a) b {line}"), "end()", "z = 3"]),
            "{input:?}"
        );
    }
}

/// Braces around the value: nothing goes on with them, and the error is the same.
#[test]
fn a_forgotten_else_after_a_block_is_one_error_whatever_the_next_line_starts_with() {
    for next in ["c()", "(c)", "[c]", "{ \"c\": 1 }", "<p>x</p>", "y = 2"] {
        let input = format!("x = if (a) {{ 1 }}\n{next}\nend()\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [no_else(&input, "{ 1 }")], "{input:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            trees(&["x = if (a) { 1 }", next, "end()"]),
            "{input:?}"
        );
    }
}

/// After the last `else` the `if` can be complete, so the ordinary rules hold: a `(` and a `[`
/// start a statement, and a `-` is the error of a line that starts with one.
#[test]
fn below_the_value_after_the_else_a_line_is_a_statement_of_its_own() {
    for first in [
        "x = if (a) b else d",
        "x = if (a) 1 else if (b) 2 else d",
        "x = if (a) if (b) 1 else 2 else d",
        "return if (a) b else d",
        "f = () => if (a) b else d",
    ] {
        for next in ["(c)", "[c]", "{ \"c\": 1 }", "c()"] {
            let input = format!("{first}\n{next}\nend()\n");
            let checked = check(Entry::Body, &input);
            assert_eq!(checked.diags, [], "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()),
                trees(&[first, next, "end()"]),
                "{input:?}"
            );
        }
        let input = format!("{first}\n- c\nend()\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(
            checked.diags,
            [minus_below(first.len() + 1..first.len() + 2, "c")],
            "{input:?}"
        );
        assert_eq!(
            without_trivia(&checked.root()),
            trees(&[first, "-c", "end()"]),
            "{input:?}"
        );
    }
}
