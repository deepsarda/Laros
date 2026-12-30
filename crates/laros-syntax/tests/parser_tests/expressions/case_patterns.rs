//! The patterns that name a union's case or hold a string (Language specification → Patterns →
//! Grammar: "`CasePattern = ( [ TypeName "." ] type_identifier | "string" | "number" | "boolean" ) [ "(" List(Pattern)
//! ")" ]`").

use std::ops::Range;

use laros_diagnostics::{
    NoteId,
    messages::{S006, S065, S095, S106, S143},
};

use crate::reads_as::without_trivia;
use crate::type_errors::joined_types;
use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, check, diag};

/// The error at `name`, written `like` this where the union declares it.
fn not_a_case(input: &str, name: &str, nth: usize, like: &str) -> Diag {
    diag(
        S106::Uppercase {
            kind: NoteId::ACase,
            right: like,
        },
        at(input, name, nth),
        name,
    )
}

/// A bare lowercase name binds the value, so only one with a union before it, or with fields
/// after it, is meant as a case.
#[test]
fn a_cases_name_in_lowercase_is_one_error_at_the_name() {
    let input = concat!(
        "number n = match (s) {\n",
        "  Shape.circle(r) => r\n",
        "  Shape.dot => 1\n",
        "  square(r) => 2\n",
        "  a.Shape.rect => 3\n",
        "  Shape._line => 4\n",
        "  Circle(inner(x)) => 5\n",
        "  other => 6\n",
        "}\n",
    );
    assert_parse(
        "cases_in_lowercase",
        Entry::Body,
        input,
        &[
            not_a_case(input, "circle", 0, "Circle"),
            not_a_case(input, "dot", 0, "Dot"),
            not_a_case(input, "square", 0, "Square"),
            not_a_case(input, "rect", 0, "Rect"),
            not_a_case(input, "_line", 0, "Line"),
            not_a_case(input, "inner", 0, "Inner"),
        ],
    );
}

#[test]
fn a_cases_name_in_uppercase_and_a_binding_are_patterns() {
    assert_parse(
        "case_patterns",
        Entry::Body,
        concat!(
            "number n = match (s) {\n",
            "  Circle(r) => r\n",
            "  Shape.Dot => 1\n",
            "  a.Shape.Rect(w, _) | a.Shape.Square(w) => 2\n",
            "  Failed(App(NotFound)) => 3\n",
            "  Shape s => 4\n",
            "  other => 5\n",
            "}\n",
        ),
        &[],
    );
}

/// "`string`, `number` and `boolean` don't [bind]: they're types, and no variable can have such a name" (Patterns → Pattern
/// forms, rule 1). With a name behind it, each is a type as before.
#[test]
fn a_built_in_type_alone_or_with_parentheses_is_a_case() {
    assert_parse(
        "built_in_types_as_cases",
        Entry::Body,
        concat!(
            "x = match (a) {\n",
            "  number => 1\n",
            "  string | boolean => 2\n",
            "  Pair(number, string) => 3\n",
            "  number(_) => 4\n",
            "  number n => n\n",
            "}\n",
        ),
        &[],
    );
}

/// "Inside `( )` … a line break never ends a statement" (Lexical structure → Statements and line breaks,
/// rule 3), so a `|` between two cases there may end its line.
#[test]
fn cases_in_a_cases_parentheses_stand_on_one_line_or_below_each_other() {
    let below = concat!(
        "number n = match (s) {\n",
        "  C(A |\n    B) => 1\n",
        "  C(1 | A |\n    B, _) => 2\n",
        "  C(A |\n    b) => 3\n",
        "  C(D(A |\n    B)) => 4\n",
        "}\n",
    );
    let on_one_line = check(Entry::Body, &below.replace("|\n    ", "| "));
    assert_eq!(on_one_line.diags, []);
    let below = assert_parse("cases_below_each_other", Entry::Body, below, &[]);
    assert_eq!(
        without_trivia(&below.root()),
        without_trivia(&on_one_line.root())
    );
}

/// A name behind the second one makes the two a type, which no `|` joins.
#[test]
fn two_types_joined_before_a_name_are_one_error_on_one_line_and_on_two() {
    for between in [" ", "\n    "] {
        let input = format!("match (s) {{\n  C(User |{between}Admin u) => 1\n}}\n");
        let joined = joined_types(at(&input, "User", 0).start, "User «|» Admin");
        assert_errors(Entry::Body, &input, &[joined]);
    }
}

#[test]
fn a_union_with_a_keyword_or_nothing_after_its_dot_is_one_error_and_the_arm_stays() {
    let input = concat!(
        "number n = match (s) {\n",
        "  Shape.if => 1\n",
        "  Shape. => 2\n",
        "  Shape.(r) => r\n",
        "  _ => 3\n",
        "}\n",
    );
    assert_parse(
        "cases_without_a_name",
        Entry::Body,
        input,
        &[
            diag(S095 { name: "if" }, at(input, "if", 0), "if"),
            diag(
                S065::Value {
                    sign: ".",
                    what: NoteId::MissingName,
                },
                behind(input, ".", 1),
                "",
            ),
            diag(
                S065::Value {
                    sign: ".",
                    what: NoteId::MissingName,
                },
                behind(input, ".", 2),
                "",
            ),
        ],
    );
}

/// The error at a `hole` of a pattern's string, which stands `at` this place, from its `@{` to its `}` if
/// it has one. The quick fix writes the braces as text. A hole that's never closed has none, nor has one
/// with a `"` or another brace in it.
pub(super) fn takes_no_value(at: Range<usize>, hole: &str) -> Diag {
    let error = diag(S143 {}, at.clone(), hole);
    let (sign, code) = hole.split_once('{').expect("the hole's brace");
    match code.strip_suffix('}') {
        Some(code) if !code.contains(['{', '}', '"']) => {
            let from_brace_to_brace = at.start + sign.len()..at.end - 1;
            error.not_safe_over(from_brace_to_brace, &format!("\\{{{code}\\"))
        }
        _ => error,
    }
}

/// The same for the `nth` `hole` of `input`.
fn works_out(input: &str, hole: &str, nth: usize) -> Diag {
    takes_no_value(at(input, hole, nth), hole)
}

/// "A string here holds no `@{}`: it's a value to compare with, not one to work out" (Pattern
/// forms), wherever in the pattern it stands.
#[test]
fn a_hole_in_a_patterns_string_is_one_error_at_the_first() {
    let input = concat!(
        "number n = match (s) {\n",
        "  \"a@{b}c@{d}\" => 1\n",
        "  \"\"\"\n",
        "  a @{e}\n",
        "  \"\"\" => 2\n",
        "  \"x\" | \"a@{f}\" => 3\n",
        "  Circle(\"a@{g}\") => 4\n",
        "  \"x\" => 5\n",
        "  \"\"\"\n",
        "  a\n",
        "  \"\"\" => 6\n",
        "  \"$\\{b\\}\" => 7\n",
        "}\n",
    );
    assert_errors(
        Entry::Body,
        input,
        &[
            works_out(input, "@{b}", 0),
            works_out(input, "@{e}", 0),
            works_out(input, "@{f}", 0),
            works_out(input, "@{g}", 0),
        ],
    );
}

/// "A hole left open ends before the quote of the text around it", and "the one error is at the `@{`"
/// (Language specification → Lexical structure → Literals → Strings, rule 5). It says that a pattern's
/// string holds none, as of a closed one: with a `}` the hole would still be an error. In single quotes a
/// `${` can be a value or text, so the fix changes only the quotes.
#[test]
fn a_hole_left_open_in_a_patterns_string_is_its_one_error() {
    let input = concat!(
        "number n = match (s) {\n",
        "  \"a@{b\" => 1\n",
        "  'a${b}' => 2\n",
        "  _ => 3\n",
        "}\n",
    );
    assert_parse(
        "broken_strings_in_patterns",
        Entry::Body,
        input,
        &[
            works_out(input, "@{b", 0),
            diag(
                S006::Quotes {
                    words: NoteId::SingleQuotes,
                },
                at(input, "'a${b}'", 0),
                "'a${b}'",
            )
            .safe("\"a${b}\""),
        ],
    );
}
