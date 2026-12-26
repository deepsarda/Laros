//! `IfExpr = "if" "(" Expression ")" Branch "else" Branch`, and a `Branch` is any `Expression` (Language
//! specification → Expressions → Grammar). So what follows the `)` may be a `-`, a `(`, a `[`, a `!` or a
//! `<`, each of which could go on with the condition in another language: `if (a) - 1 > b {`. So could the
//! name of a function, as in `if (a) and (b) {`. Only what stands behind the value tells the two apart, and
//! a brace in the value's own strings, comments, maps and lambdas is no block.
//!
//! With a block behind it, the same text is one error: `statements/conditions_over_comments_and_strings`.

use super::correct_values_in_every_place::assert_no_error_where;
use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, check};

/// Values that start with what could go on after a `)`, or with a brace.
const ALONE: [&str; 43] = [
    "-a",
    "- a",
    "-1",
    "- 1",
    "- -a",
    "- a * b",
    "- 1 > b",
    "-a.b(1)",
    "(a)",
    "(a).b",
    "(a)(b)",
    "(a) - b",
    "(a) && b",
    "(a || b) && c",
    "[1]",
    "[1][0]",
    "[a, b].length - 1",
    "!a",
    "!a && b",
    "!(a) || b",
    "<b>a</b>",
    "<b>\\{a\\}</b>",
    "<b>@{a}</b>",
    "<b>a: b; c</b>",
    "<b>a > b</b>",
    "<b>it's</b>",
    "<b>@if (a) { <i>x</i> }</b>",
    "<br />",
    "and",
    "and(b)",
    "or(a, b) + 1",
    "<A b=@{c} />",
    "<A b=@{{ \"a\": 1 }}>c</A>",
    "{ \"a\": 1 }",
    "{ \"a\": 1 }.size - 1",
    "() => a",
    "() => { g(a) }",
    "(number n) => n - 1",
    "- match (b) { 1 => 2; _ => 3 }",
    "- 1 + match (b) { 1 => 2; _ => 3 }",
    "- if (b) { 1 } else { 2 }",
    "- Todo { a: 1 }.a",
    "- 1 == Todo { a: 1 }.a",
];

/// Values with another one in them, at `¤`.
const AROUND_ANOTHER: [&str; 13] = [
    "¤",
    "- ¤",
    "!¤",
    "- 1 != ¤",
    "- a * f(¤)",
    "-f(b, ¤).c",
    "(a) != ¤",
    "(¤)",
    "(¤).b",
    "[¤]",
    "[b, ¤].length - 1",
    "!a && b == ¤",
    "<b title=@{¤}>@{a}</b>",
];

/// Values that have a brace in them, or a sign that stands before a block in another language.
const WITH_A_BRACE: [&str; 19] = [
    "\"{\"",
    "\"{b}\"",
    "\"@{b}\"",
    "\"a: @{b} {\"",
    "\"@{f({ \"a\": 1 })}\"",
    "\"\"\"\n{b}\n\"\"\"",
    "\"\"\"\n@{b}\n\"\"\"",
    "\"\"\"\n  a: 1; }\n  {\n\"\"\"",
    "\"\"\"\n<!-- {\n\"\"\"",
    "css\"a { b: @{c} }\"",
    "css\"\"\"\na { b: @{c} }\n\"\"\"",
    "f({ \"a\": 1 })",
    "f({ a: 1, b: { c: 2 } })",
    "f({\n  \"a\": 1\n})",
    "f({\n    \"a\": \"{b}\",\n    \"c\": { \"d\": 2 }\n  })",
    "f(Todo { a: 1 })",
    "f(() => { g(b) })",
    "f((number n) => {\n    g(n)\n  })",
    "f(match (b) { 1 => 2; _ => 3 })",
];

/// What the value of the `else` may be, too.
const ELSES: [&str; 4] = [
    "2",
    "- 1 != \"\"\"\n{b}\n\"\"\"",
    "if (b) - a else (c)",
    "<b>\\{a\\}</b>",
];

/// Each value of the tables above, with the ones around another filled in.
fn values() -> Vec<String> {
    let filled = AROUND_ANOTHER
        .iter()
        .flat_map(|around| WITH_A_BRACE.map(|brace| around.replace('¤', brace)));
    ALONE.map(str::to_owned).into_iter().chain(filled).collect()
}

/// The lines of the tree of a statement `x = …` behind its `=`.
fn behind_the_equals(input: &str) -> Vec<String> {
    let mut lines = without_trivia(&check(Entry::Body, input).root());
    let equals = lines
        .iter()
        .position(|line| line.trim_start() == "EQ \"=\"");
    lines.split_off(equals.expect("a `=`") + 1)
}

/// The lines of the tree of `value`, which has no error behind a `=`.
fn lines_of(value: &str) -> Vec<String> {
    let input = format!("x = {value}\n");
    assert_eq!(check(Entry::Body, &input).diags, [], "{input:?}");
    behind_the_equals(&input)
}

/// The lines of the tree of `if (a) value else other`: the ones of `if (a) v else w`, with those of each
/// value in the place of its name.
fn lines_of_an_if(value: &str, other: &str) -> Vec<String> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let mut lines = lines_of("if (a) v else w");
    for (name, value) in [("v", value), ("w", other)] {
        let name = format!("NAME {name:?}");
        let at = lines.iter().position(|line| line.trim_start() == name);
        // The name stands in a path of its own.
        let path = at.expect("the name") - 1;
        let of_the_value = lines_of(value);
        let (from, to) = (depth(&of_the_value[0]), depth(&lines[path]));
        let moved = of_the_value.iter().map(|line| {
            let depth = depth(line) + to - from;
            format!("{:depth$}{}", "", line.trim_start())
        });
        lines.splice(path..path + 2, moved);
    }
    lines
}

/// What's wrong with `x = written`, if anything: it has an error, or isn't read as `lines`.
fn wrong_with(written: &str, lines: &[String]) -> Option<String> {
    let input = format!("x = {written}\n");
    let diags = check(Entry::Body, &input).diags;
    let same = behind_the_equals(&input) == lines;
    (!diags.is_empty() || !same).then(|| format!("{input:?}, same tree: {same}\n  {diags:?}"))
}

#[test]
fn a_value_that_could_go_on_with_the_condition_is_the_branch() {
    let values = values();
    let mut wrong = Vec::new();
    for value in &values {
        for other in ELSES {
            let written = format!("if (a) {value} else {other}");
            wrong.extend(wrong_with(&written, &lines_of_an_if(value, other)));
        }
    }
    assert_none(&wrong, values.len() * ELSES.len());
}

/// Neither a comment, with a brace in it or not, nor a line break ends the value.
#[test]
fn comments_and_line_breaks_around_the_value_change_nothing() {
    let gaps = [
        "\n  ",
        "\r\n  ",
        " <!-- why --> ",
        " <!-- { --> ",
        " <!-- a\n  { b: c } --> ",
        " <!-- { -->\n  ",
    ];
    let values = [
        "- a",
        "- 1 != \"\"\"\n{b}\n\"\"\"",
        "(a) != \"@{b}\"",
        "[1]",
        "!a",
        "<b>\\{a\\}</b>",
    ];
    let mut wrong = Vec::new();
    for value in values {
        let lines = lines_of_an_if(value, "2");
        for gap in gaps {
            for written in [
                format!("if (a){gap}{value} else 2"),
                format!("if (a) {value}{gap}else 2"),
                format!("if (a) {value} else{gap}2"),
                format!("if (a){gap}{value}{gap}else{gap}2"),
            ] {
                wrong.extend(wrong_with(&written, &lines));
            }
        }
    }
    assert_none(&wrong, values.len() * gaps.len() * 4);
}

#[test]
fn a_comment_inside_the_value_changes_nothing() {
    let comments = ["<!-- why -->", "<!-- { -->", "<!-- a\n{ b -->"];
    let written = [
        ("- ¤ a", "- a"),
        ("- a ¤ > b", "- a > b"),
        ("- a > ¤ b", "- a > b"),
        ("(a) ¤ - b", "(a) - b"),
        ("[1, ¤ 2]", "[1, 2]"),
        ("! ¤ a", "! a"),
    ];
    let mut wrong = Vec::new();
    for comment in comments {
        for (written, value) in written {
            let written = format!("if (a) {} else 2", written.replace('¤', comment));
            wrong.extend(wrong_with(&written, &lines_of_an_if(value, "2")));
        }
    }
    assert_none(&wrong, comments.len() * written.len());
}

/// As an argument, behind a `return`, in an arm, in a string's hole, in markup and the like. "A string or
/// a hole ends at its line" (Compiler → 10. The front end → The parser → Recovery), so a value over
/// several lines isn't tried in the hole of a string between single `"`.
#[test]
fn such_an_if_has_no_error_in_any_place() {
    let ifs: Vec<String> = values()
        .iter()
        .flat_map(|v| ["2", "- 1 != \"{b}\""].map(|w| format!("if (a) {v} else {w}")))
        .collect();
    let (over_lines, on_one_line): (Vec<&str>, Vec<&str>) = ifs
        .iter()
        .map(String::as_str)
        .partition(|value| value.contains('\n'));
    // Where a statement starts, an `if` is a statement.
    let is_value = |place: &str| !place.contains("{ §") && !place.contains("\n    §\n  })");
    assert_no_error_where(&on_one_line, is_value);
    assert_no_error_where(&over_lines, |place| {
        is_value(place) && !place.contains("\"a @{") && !place.contains("class=\"")
    });
}

/// However long the value is, and wherever in it a reader that looks ahead stops.
#[test]
fn a_value_of_any_length_is_the_branch() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for length in (0..40).chain(200..330).chain([1000, 5000]) {
        for letter in ["a", "é"] {
            let text = letter.repeat(length / letter.len());
            for value in [
                format!("- 1 != \"{text}{{b}}\""),
                format!("- 1 != \"\"\"\n{text}\n{{b}}\n\"\"\""),
                format!("- f(\"{text}\", {{ \"a\": 1 }})"),
                format!("- 1 <!-- {text} {{ -->"),
            ] {
                let written = format!("if (a) {value} else 2");
                all += 1;
                if wrong_with(&written, &lines_of_an_if(&value, "2")).is_some() {
                    let start: String = value.chars().take(12).collect();
                    wrong.push(format!("{start:?} with {length} bytes of {letter:?}"));
                }
            }
        }
    }
    assert_none(&wrong, all);
}
