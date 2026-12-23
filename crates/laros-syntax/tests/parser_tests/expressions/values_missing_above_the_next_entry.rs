//! "A value missing at a line's end is one error there, after the `=` or the operator, when the next
//! line starts a declaration or a statement", and it's no part of what the next line starts (Compiler
//! → 10. The front end → The parser → Recovery, item 3). The next field, map entry or named argument
//! starts there the same way, with a `:` after its name or key on that line, and the next arm with a
//! `=>`: "an error node where the text breaks off, and everything around it intact".

use laros_diagnostics::Code;

use super::operators_with_nothing_after_them::operators_alone;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Texts with `§` for a value at the end of its line, and the next field, entry or argument below.
const PLACES: [(Entry, &str); 24] = [
    (Entry::Body, "x = Todo {\n  c: §\n  d: 1\n}\nz = 1\n"),
    (
        Entry::Body,
        "x = Todo {\n  b: 2\n  c: §\n\n  d: 1\n  e: 2\n}\nz = 1\n",
    ),
    (
        Entry::Body,
        "x = Todo {\n  c: § <!-- b -->\n  d: 1,\n}\nz = 1\n",
    ),
    // A field may have the name of another language's operator.
    (Entry::Body, "x = Todo {\n  c: §\n  in: 1\n}\nz = 1\n"),
    (Entry::Body, "x = Todo {\n  c: §\n  and: 1\n}\nz = 1\n"),
    (
        Entry::Body,
        "x = Todo {\n  b: Todo {\n    c: §\n    d: 1\n  }\n  e: 2\n}\nz = 1\n",
    ),
    (Entry::Body, "x = Todo {\n  c: () => §\n  d: 1\n}\nz = 1\n"),
    (
        Entry::Body,
        "x = Todo {\n  c: if (b) 1 else §\n  d: 1\n}\nz = 1\n",
    ),
    (Entry::Body, "f(Todo {\n  c: §\n  d: 1\n}, 2)\nz = 1\n"),
    (Entry::Body, "return Todo {\n  c: §\n  d: 1\n}\n"),
    (Entry::Body, "x = {\n  c: §\n  d: 1\n}\nz = 1\n"),
    (
        Entry::Body,
        "x = {\n  \"c\": §\n  \"d\": 1,\n  \"e\": 2\n}\nz = 1\n",
    ),
    (
        Entry::Body,
        "x = () => {\n  \"c\": §\n  \"d\": 1\n}\nz = 1\n",
    ),
    (
        Entry::Body,
        "x = if (b) {\n  \"c\": §\n  \"d\": 1\n} else { \"e\": 2 }\nz = 1\n",
    ),
    (Entry::Body, "f({\n  \"c\": §\n  \"d\": 1\n}, 2)\nz = 1\n"),
    (Entry::Body, "f(\n  c: §\n  d: 1\n)\nz = 1\n"),
    (
        Entry::Body,
        "x = f(\n  b,\n  c: §\n  d: 1,\n  e: 2,\n)\nz = 1\n",
    ),
    (Entry::Body, "f(\n  §\n  d: 1\n)\nz = 1\n"),
    (Entry::Body, "f(\n  c: §\n  in: 1\n)\nz = 1\n"),
    (Entry::Body, "x = f<Todo>(\n  c: §\n  d: 1\n)\nz = 1\n"),
    (Entry::Body, "if (f(\n  c: §\n  d: 1\n)) { g() }\nz = 1\n"),
    (
        Entry::Content,
        "<p>@{f(\n  c: §\n  d: 1\n)}</p>\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<button on:click=@{() => f(\n  c: §\n  d: 1\n)}>x</button>\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "@rateLimit(\n  5 per 1m,\n  c: §\n  d: 1\n)\nexpose function void g() { }\nrecord Below { string s }\n",
    ),
];

/// What may stand before the `:` of a map's entry: "`MapEntry = Expression \":\" Expression`".
const KEYS: [&str; 14] = [
    "\"d\"",
    "\"d${b}\"",
    "md\"d\"",
    "2",
    "-1",
    "5m",
    "true",
    "null",
    "!b",
    "(b)",
    "Color.Blue",
    "UserId(\"u_1\")",
    "\"d\".trim()",
    "b + 1",
];

/// What may stand before the `=>` of an arm.
const PATTERNS: [&str; 9] = [
    "_",
    "b",
    "2",
    "-1",
    "\"d\"",
    "null",
    "Blue",
    "Color.Blue",
    "Circle(r)",
];

/// Each place, and what stands there when nothing is missing. "The items are separated by commas" in
/// the parentheses of a call and the braces of a map, so a comma is part of it there.
fn places() -> Vec<(Entry, String, &'static str)> {
    let texts = PLACES.map(|(entry, text)| (entry, text.to_owned(), ","));
    let keys = KEYS.map(|key| {
        let text = format!("x = {{\n  \"c\": §\n  {key}: 1\n}}\nz = 1\n");
        (Entry::Body, text, ",")
    });
    let arms = PATTERNS.map(|pattern| {
        let text = format!("x = match (c) {{\n  1 => §\n  {pattern} => d\n}}\nz = 1\n");
        (Entry::Body, text, "")
    });
    texts.into_iter().chain(keys).chain(arms).collect()
}

/// The error right after `written`, which ends at `end` with nothing after it on its line.
fn missing_after(written: &str, end: usize) -> Diag {
    let what = if written == "is" { "type" } else { "value" };
    diag(
        Code::S065,
        end..end,
        "",
        &format!("a {what} is missing after `{written}`"),
        &format!("Write the {what}, or remove the `{written}`."),
    )
}

/// Each line that lacks its last value, and the operator it ends with.
const WITH_NO_RIGHT_SIDE: [(&str, &str); 13] = [
    ("a +", "+"),
    ("a -", "-"),
    ("a <", "<"),
    ("a ==", "=="),
    ("a &&", "&&"),
    ("a ??", "??"),
    ("a.b || !c ||", "||"),
    ("!", "!"),
    ("-", "-"),
    ("!!", "!"),
    ("- -", "-"),
    ("a + -", "-"),
    ("a is", "is"),
];

/// Whether the line below the `§` of `text` starts with an operator that stands before its value.
fn a_prefix_operator_is_below(text: &str) -> bool {
    ["§\n  -", "§\n  !"].iter().any(|line| text.contains(line))
}

/// Asserts that each line with no right side is one error at its end in each of `places`.
#[track_caller]
fn assert_one_error_each(places: impl Iterator<Item = (Entry, String, &'static str)>) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text, comma) in places {
        for (written, operator) in WITH_NO_RIGHT_SIDE {
            all += 1;
            let right = format!("a{comma}");
            wrong.extend(differs((entry, &text), written, &right, |start| {
                missing_after(operator, start + written.len())
            }));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_right_side_missing_above_the_next_entry_is_one_error_and_the_next_entry_stays() {
    let others = places()
        .into_iter()
        .filter(|(_, text, _)| !a_prefix_operator_is_below(text));
    assert_one_error_each(others);
}

/// `-1: 2` and `-1 => b` are the next entry and the next arm, whatever the line above ends with.
#[test]
fn a_right_side_missing_above_a_key_or_a_pattern_with_a_minus_is_one_error_too() {
    let below = places()
        .into_iter()
        .filter(|(_, text, _)| a_prefix_operator_is_below(text));
    assert_one_error_each(below);
}

#[test]
fn a_value_missing_between_a_colon_and_the_next_entry_is_one_error_and_the_next_entry_stays() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text, comma) in places() {
        if !text.contains(": §") {
            continue;
        }
        all += 1;
        let text = text.replace(": §", ":§");
        let right = format!(" a{comma}");
        wrong.extend(differs((entry, &text), "", &right, |start| {
            missing_after(":", start)
        }));
    }
    assert_none(&wrong, all);
}

/// "Where the value after such an operator is missing too, that's still the operator's one error"
/// (Language specification → Lexical structure → Operators and punctuation).
#[test]
fn an_operator_of_another_language_above_the_next_entry_is_one_error_and_the_next_entry_stays() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text, comma) in places() {
        for (op, error) in operators_alone() {
            // A `|` between an arm and the next is a pattern's.
            if op == "|" && text.contains("=> §\n") && text.contains("match") {
                continue;
            }
            all += 1;
            let (written, right) = (format!("a {op}"), format!("a{comma}"));
            wrong.extend(differs((entry, &text), &written, &right, |start| Diag {
                at: start + 2..start + 2 + op.len(),
                ..error.clone()
            }));
        }
    }
    assert_none(&wrong, all);
}

/// "Where something other than a value is missing, the error is at the first token of what's below".
#[test]
fn a_members_name_missing_above_the_next_entry_is_one_error_and_the_next_entry_stays() {
    let mut wrong = Vec::new();
    let places = [
        ("x = Todo {\n  c: §\n  d: 1\n}\nz = 1\n", "d"),
        ("x = {\n  \"c\": §\n  \"d\": 1\n}\nz = 1\n", "\""),
        ("f(\n  c: §\n  d: 1\n)\nz = 1\n", "d"),
    ];
    for (text, found) in places {
        for written in ["a.", "a?."] {
            wrong.extend(differs((Entry::Body, text), written, "a,", |start| {
                let below = start + written.len() + "\n  ".len();
                diag(
                    Code::S020,
                    below..below + found.len(),
                    found,
                    &format!("expected a member name, found `{found}`"),
                    "Add a member name here.",
                )
            }));
        }
    }
    assert_none(&wrong, 2 * places.len());
}

/// The value may stand on the line below. It's no field, entry or argument with no `:` after its
/// name on that line, or with one that's inside it, or in a string, a comment or markup.
#[test]
fn a_value_on_the_line_below_with_no_colon_after_its_name_is_the_value() {
    let input = concat!(
        "x = Todo {\n",
        "  c:\n",
        "    d,\n",
        "  e: a +\n",
        "    b.d\n",
        "  f: a ??\n",
        "    g(b: 1)\n",
        "  h: a &&\n",
        "    d <!-- e: 1 -->\n",
        "  i:\n",
        "    Todo { b: 1 }\n",
        "  j: a is\n",
        "    Todo\n",
        "}\n",
        "x = {\n",
        "  \"c\":\n",
        "    if (a) <p>x: 1</p> else <p>y</p>,\n",
        "  \"d\": a +\n",
        "    \"e: 1\",\n",
        "  \"f\": a ==\n",
        "    { \"b\": 1 },\n",
        "}\n",
        "f(\n",
        "  c:\n",
        "    d,\n",
        "  e: a +\n",
        "    g(b: 1),\n",
        ")\n",
        "f(\n",
        "  a +\n",
        "    b,\n",
        "  c: 1,\n",
        ")\n",
        "z = 1\n",
    );
    assert_parse(
        "values_below_a_colon_or_an_operator_in_brackets",
        Entry::Body,
        input,
        &[],
    );
}

/// A line break after a token that ends no statement "continues the statement" (Lexical structure →
/// Statements and line breaks, rule 1), so with no `:` or `=>` after it, what the next line starts
/// with a `-` or a `!` is the value.
#[test]
fn a_minus_or_a_not_at_a_lines_end_takes_the_value_below_that_starts_with_one() {
    let input = concat!(
        "x = -\n-1\n",
        "x = !\n!a\n",
        "x = [\n  -\n  -1,\n]\n",
        "x = {\n  \"c\": -\n    -1,\n  \"d\": 2,\n}\n",
        "z = 1\n",
    );
    assert_parse(
        "operators_above_a_value_that_starts_with_one",
        Entry::Body,
        input,
        &[],
    );
}

/// Laros has no `not`, so with no value on its line it's a name. The line below it is an arm, and
/// `!a` is no pattern.
#[test]
fn a_variable_called_not_ends_its_arm() {
    let input = "x = match (c) {\n  1 => not\n  -1 => not\n  !a => d\n  _ => e\n}\nz = 1\n";
    let no_pattern = diag(
        Code::S020,
        at(input, "!", 0),
        "!",
        "expected a pattern, found `!`",
        "Add a pattern here.",
    );
    assert_parse(
        "a_variable_called_not_in_an_arm",
        Entry::Body,
        input,
        &[no_pattern],
    );
}

/// "A map's key is any expression", and an operator at the end of its line goes on below it.
#[test]
fn a_maps_key_over_two_lines_is_one_key() {
    let input = concat!(
        "x = {\n  a +\n  b: 1\n}\n",
        "x = {\n  \"c\": 1,\n  a +\n  b: 2,\n}\n",
        "x = {\n  a is\n  Todo: 1\n}\n",
        "z = 1\n",
    );
    assert_parse("keys_over_two_lines", Entry::Body, input, &[]);
}

/// Its `:` is another language's `? :`, whose one error says so.
#[test]
fn a_colon_after_a_name_below_a_question_mark_starts_no_entry() {
    let input = "x = {\n  \"c\": a ? b +\n    d : e\n}\nz = 1\n";
    let expected = diag(
        Code::S059,
        at(input, "?", 0),
        "?",
        "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
        "Write if (c) a else b.",
    );
    assert_eq!(check(Entry::Body, input).diags, [expected]);
}

#[test]
fn the_trees_of_values_missing_above_the_next_entry() {
    let input = concat!(
        "x = Todo {\n",
        "  c:\n",
        "  d: a +\n",
        "  e: b is\n",
        "  f: c and\n",
        "  g: 1\n",
        "}\n",
        "x = {\n",
        "  \"h\":\n",
        "  \"i\": a ??\n",
        "  Color.Red: b as\n",
        "  UserId(\"u_1\"): 1\n",
        "}\n",
        "f(\n",
        "  j:\n",
        "  k: c -\n",
        "  l: 1\n",
        ")\n",
        "z = 1\n",
    );
    let after = |line: &str, written: &str| missing_after(written, at(input, line, 0).end);
    let no_such = |op: &str, fix: &str| {
        diag(
            Code::S149,
            at(input, op, 0),
            op,
            &format!("Laros has no `{op}`"),
            fix,
        )
    };
    assert_parse(
        "values_missing_above_the_next_entry",
        Entry::Body,
        input,
        &[
            after("c:", ":"),
            after("d: a +", "+"),
            after("e: b is", "is"),
            no_such("and", "Write `&&` instead.").safe("&&"),
            after("\"h\":", ":"),
            after("\"i\": a ??", "??"),
            no_such(
                "as",
                "Remove `as` where the value has that type. To test whether it does, use `is` or `match`.",
            ),
            after("j:", ":"),
            after("k: c -", "-"),
        ],
    );
}
