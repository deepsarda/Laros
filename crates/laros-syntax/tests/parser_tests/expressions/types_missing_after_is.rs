//! "What follows `is` is a type, or a union's case without its fields" (Language specification →
//! Lexical structure → Operators and punctuation). A line that ends with an operator goes on below
//! it, unless "the next line starts a declaration or a statement": then what's missing is one error
//! at the line's end (Compiler → 10. The front end → The parser → Recovery, item 3). With something
//! else after it on its line, the one error is at that.

use laros_diagnostics::Code;

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::statements::values_missing_at_a_lines_end::{
    DECLARATIONS_OF_A_FILE, STATEMENTS_OF_A_BODY,
};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Statements that start with no word of their own. A call, a member and an item of a list aren't
/// types: a type's own name, after any file's name and a `.`, starts with an uppercase letter.
pub(super) const OTHER_STATEMENTS: [&str; 17] = [
    "y = 1\n",
    "y += 1\n",
    "a.b = 1\n",
    "l[0] = 1\n",
    "Todo t = b\n",
    "string t = b\n",
    "f()\n",
    "log.info(\"y\")\n",
    "todos.append(t)\n",
    "todos.map<Card>(g)\n",
    "a[0].f()\n",
    "user?.f()\n",
    "await f()\n",
    "if (b) { g() }\n",
    "match (b) { _ => g() }\n",
    "raise e\n",
    "raise\n",
];

/// The error at `found`, which starts at `start` and stands where the type goes: empty where nothing
/// does.
fn no_type_before(start: usize, found: &str) -> Diag {
    diag(
        Code::S065,
        start..start + found.len(),
        found,
        "a type is missing after `is`",
        "Write the type, or remove the `is`.",
    )
}

/// The error right after the `is` that ends at `end`.
fn no_type(end: usize) -> Diag {
    no_type_before(end, "")
}

/// What stands where the type goes when `rest` follows an `is`, and how far into `rest`: the next
/// token of the line, nothing at the end of a line with more below it, or the file's end.
fn found(rest: &str) -> (usize, &str) {
    if rest.trim().is_empty() {
        return (rest.len(), "");
    }
    let token = rest.trim_start_matches(' ');
    if token.starts_with('\n') {
        return (0, "");
    }
    let long = ["else", "&&", "||", "==", "!=", "??", "<=", ">="];
    let len = long
        .iter()
        .find(|text| token.starts_with(**text))
        .map_or(1, |text| text.len());
    (rest.len() - token.len(), &token[..len])
}

/// Asserts that `a is` is one error in each of `places`, at what stands where its type goes, and that
/// what's around it reads as it does around `a`.
#[track_caller]
fn assert_one_error_each<'a>(places: impl IntoIterator<Item = (Entry, &'a str)>) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in places {
        all += 1;
        let (_, rest) = text.split_once('§').expect("a place for the `is`");
        let (after, token) = found(rest);
        wrong.extend(differs((entry, text), "a is", "a", |start| {
            no_type_before(start + "a is".len() + after, token)
        }));
    }
    assert_none(&wrong, all);
}

#[test]
fn an_is_with_no_type_is_one_error_in_every_place() {
    assert_one_error_each(PLACES);
    assert_one_error_each([
        (Entry::Body, "x = [§, b]\nz = 1\n"),
        (Entry::Body, "x = §; z = 1\n"),
        (Entry::Body, "x = §"),
        (Entry::Body, "if (b) { x = § }\nz = 1\n"),
        (Entry::Body, "x = if (c) { § } else { d }\nz = 1\n"),
        (Entry::Body, "x = if (c) b else if (d) § else e\nz = 1\n"),
        (Entry::File, "boolean x = §"),
    ]);
}

/// What's around the value stays. What's left of it may be skipped with the error, as "one error
/// node".
#[test]
fn an_is_with_no_type_before_an_operator_is_one_error_over_the_operator() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in PLACES {
        for op in [
            "*", "/", "%", "+", "-", "<", "<=", ">", "==", "!=", "&&", "||", "??",
        ] {
            all += 1;
            let (written, right) = (format!("a is {op} b"), format!("a {op} b"));
            wrong.extend(differs((entry, text), &written, &right, |start| {
                no_type_before(start + "a is ".len(), op)
            }));
        }
    }
    assert_none(&wrong, all);
}

/// Between two types behind an `is`, a `|` has an error of its own, `a is Circle | Square`. With none
/// before it, that type is what's missing, whatever stands after it.
#[test]
fn an_is_before_a_bar_is_one_error_about_its_type() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    let bar = |start: usize| no_type_before(start + "a is ".len(), "|");
    for place in PLACES {
        for written in [
            "a is |",
            "a is | b",
            "a is | Circle",
            "a is | Circle | Square",
        ] {
            all += 1;
            wrong.extend(differs(place, written, "a", bar));
        }
    }
    for below in STATEMENTS_OF_A_BODY {
        all += 1;
        let place = format!("x = §\n{below}");
        wrong.extend(differs((Entry::Body, &place), "a is |", "a", bar));
    }
    for below in ["Circle\n", "Circle && b\n", "| Square\n"] {
        all += 1;
        let input = format!("boolean x = a is |\n{below}y = 1\n");
        let diags = check(Entry::Body, &input).diags;
        if diags != [bar("boolean x = ".len())] {
            wrong.push(format!("{input:?}\n  {diags:?}"));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn an_is_above_any_statement_or_declaration_is_one_error_where_its_type_goes() {
    let mut places: Vec<(Entry, String)> = Vec::new();
    for text in STATEMENTS_OF_A_BODY.iter().chain(&OTHER_STATEMENTS) {
        places.push((Entry::Body, format!("x = §\n{text}")));
        places.push((
            Entry::Body,
            format!("if (b) {{\n  x = §\n  {text}}}\nz = 1\n"),
        ));
    }
    for text in DECLARATIONS_OF_A_FILE {
        places.push((Entry::File, format!("number x = §\n{text}")));
    }
    places.push((
        Entry::Body,
        "x = match (c) {\n  1 => §\n  _ => d\n}\nz = 1\n".to_owned(),
    ));
    let mut wrong = Vec::new();
    for (entry, text) in &places {
        wrong.extend(differs((*entry, text), "a is", "a", |start| {
            no_type(start + "a is".len())
        }));
    }
    assert_none(&wrong, places.len());
}

#[test]
fn the_type_after_an_is_may_stand_on_the_line_below() {
    let input = concat!(
        "x = a is\n  string\n",
        "x = a is\n  Todo && b\n",
        "x = a is\n  List<string>\n",
        "x = a is\n  Todo?\n",
        "x = a is\n  lib.Todo\n",
        "x = a is\n  lib.Todo && f()\n",
        "x = a is Todo ||\n  Circle(r)\n",
        "x = match (c) {\n  1 => a is\n    Todo\n  _ => d\n}\n",
        "y = 1\n",
    );
    assert_parse("types_below_an_is", Entry::Body, input, &[]);
}

/// "`shape is Circle(r)` is one compile error", on two lines too: a case's name starts with an
/// uppercase letter, where a function's starts with a lowercase one.
#[test]
fn a_case_with_its_fields_on_the_line_below_an_is_is_a_pattern_and_no_missing_type() {
    let mut wrong = Vec::new();
    let cases = ["Circle", "lib.Circle", "Shape.Circle"];
    for case in cases {
        let (written, right) = (format!("a is\n  {case}(r)"), format!("a is\n  {case}"));
        let place = (Entry::Body, "x = §\nz = 1\n");
        wrong.extend(differs(place, &written, &right, |start| {
            let fields = start + right.len();
            diag(
                Code::S170,
                fields..fields + "(r)".len(),
                "(r)",
                "a pattern can't follow `is`",
                "To look inside a case, use `match`. To compare with a whole value, use `==`.",
            )
        }));
    }
    assert_none(&wrong, cases.len());
}

#[test]
fn the_trees_of_an_is_with_no_type() {
    let input = concat!(
        "x = a is\n",
        "Todo t = b\n",
        "x = c is\n",
        "log.info(\"y\")\n",
        "x = d is && e\n",
        "if (f is = g) { h() }\n",
        "x = { i is: 1 }\n",
        "x = [j is]\n",
        "return x\n",
    );
    let end = |text: &str| at(input, text, 0).end;
    assert_parse(
        "is_with_no_type",
        Entry::Body,
        input,
        &[
            no_type(end("a is")),
            no_type(end("c is")),
            no_type_before(end("d is "), "&&"),
            no_type_before(end("f is "), "="),
            no_type_before(end("i is"), ":"),
            no_type_before(end("j is"), "]"),
        ],
    );
}
