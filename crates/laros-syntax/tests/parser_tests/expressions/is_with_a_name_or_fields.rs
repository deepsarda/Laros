//! `s is Circle c`, as C# and Java name the tested value, and `s is Circle(r)`, with a case's fields:
//! "a pattern can't follow `is`" (Language specification → Expressions → is, rule 1). Each is one error
//! over what only a pattern has, and the rest reads as it does without that.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::missing;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over `pattern`, which starts at byte `start`.
fn no_pattern(start: usize, pattern: &str) -> Diag {
    diag(
        Code::S170,
        start..start + pattern.len(),
        pattern,
        "a pattern can't follow `is`",
        "To look inside a case, use `match`. To compare with a whole value, use `==`.",
    )
}

/// Tests in parentheses, with `§` behind the type.
const IN_PARENTHESES: [(Entry, &str); 10] = [
    (Entry::Body, "if (s is Circle§) { g() }\nz = 1\n"),
    (
        Entry::Body,
        "if (s is Circle§) {\n  g()\n} else { h() }\nz = 1\n",
    ),
    (Entry::Body, "if (s is Circle§ && b) { g() }\nz = 1\n"),
    (Entry::Body, "if (b || s is Circle§) { g() }\nz = 1\n"),
    (Entry::Body, "while (s is Circle§) { g() }\nz = 1\n"),
    (Entry::Body, "x = !(s is Circle§)\nz = 1\n"),
    (Entry::Body, "x = if (s is Circle§) 1 else 2\nz = 1\n"),
    (Entry::Body, "g(s is Circle§, 1)\nz = 1\n"),
    (
        Entry::File,
        "component C(Shape s) {\n  if (s is Circle§) { <p>a</p> }\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::Content,
        "<p>@if (s is Circle§) { <b>x</b> }</p>\n<i>z</i>\n",
    ),
];

/// Tests that stand in none.
const ALONE: [(Entry, &str); 12] = [
    (Entry::Body, "x = s is Circle§\nz = 1\n"),
    (Entry::Body, "boolean x = s is Circle§; z = 1\n"),
    (Entry::Body, "x = s is Circle§ && b\nz = 1\n"),
    (Entry::Body, "x = s is Circle§ == b\nz = 1\n"),
    (Entry::Body, "return s is Circle§\n"),
    (Entry::Body, "x = [s is Circle§, b]\nz = 1\n"),
    (Entry::Body, "x = () => s is Circle§\nz = 1\n"),
    (Entry::Body, "x = \"a ${s is Circle§}\"\nz = 1\n"),
    (
        Entry::Body,
        "match (a) {\n  A => s is Circle§\n  B => c\n}\nz = 1\n",
    ),
    (Entry::Content, "<p>@{s is Circle§}</p>\n<i>z</i>\n"),
    (
        Entry::Content,
        "<p class:a=@{s is Circle§}>x</p>\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "test \"a\" {\n  assert s is Circle§\n  g()\n}\nrecord Below { string s }\n",
    ),
];

/// Each type that may stand there, or a union's case.
const TYPES: [&str; 6] = [
    "Circle",
    "ui.Circle",
    "string",
    "number",
    "List<string>",
    "Map<string, List<Todo>>",
];

/// Asserts that each of `patterns`, with the blank before it, is the one error behind each type in each
/// of `places`.
#[track_caller]
fn assert_one_error(places: &[(Entry, &str)], patterns: &[&str]) {
    let mut wrong = Vec::new();
    for &(entry, text) in places {
        for ty in TYPES {
            let text = text.replace("Circle", ty);
            for written in patterns {
                let pattern = written.trim_start();
                let blank = written.len() - pattern.len();
                wrong.extend(differs((entry, &text), written, "", |start| {
                    no_pattern(start + blank, pattern)
                }));
            }
        }
    }
    assert_none(&wrong, places.len() * TYPES.len() * patterns.len());
}

#[test]
fn a_name_after_the_type_is_one_error_in_every_place_of_a_test() {
    let names = [" c", " circle", " _c", " new"];
    assert_one_error(&IN_PARENTHESES, &names);
    assert_one_error(&ALONE, &names);
}

#[test]
fn the_fields_of_a_case_with_a_name_or_without_are_one_error() {
    let fields = [
        "(r)",
        "(r, s)",
        "(_)",
        "(r) c",
        "(1)",
        "(number r)",
        "(Red())",
    ];
    assert_one_error(&IN_PARENTHESES, &fields);
    assert_one_error(&ALONE, &fields);
}

/// C#'s property pattern. Outside parentheses a `{` there starts a body or a value of its own.
#[test]
fn fields_in_braces_are_one_error_in_parentheses() {
    let fields = [
        " { r: 1 }",
        " { r: 1 } c",
        " { r }",
        " { r: 1, s: \"a\" }",
        " { r: > 0 }",
        " {}",
    ];
    assert_one_error(&IN_PARENTHESES, &fields);
}

/// "A line break ends a statement" after a type (Lexical structure → Statements and line breaks).
#[test]
fn a_name_on_the_line_below_a_type_starts_a_statement() {
    let checked = assert_parse(
        "is_above_a_line_that_starts_with_a_name",
        Entry::Body,
        concat!(
            "x = s is Circle\n",
            "c = 1\n",
            "x = s is Circle\n",
            "c.f()\n",
            "x = s is Circle\n",
            "c()\n",
            "x = s is Circle; c()\n",
        ),
        &[],
    );
    assert_eq!(checked.root().children().count(), 8);
}

/// A name alone on its line is what the block gives, and parentheses there start a value too.
#[test]
fn a_name_alone_or_parentheses_on_the_line_below_a_type_are_a_statement_of_their_own() {
    for input in [
        "x = s is Circle\nc\n",
        "x = s is List<string>\nc\n",
        "x = f(() => {\n  x = s is Circle\n  c\n})\n",
        "if (b) {\n  x = s is Circle\n  c\n}\n",
        "x = s is Circle\n(r)\n",
        "x = s is Circle\n(r).f()\n",
    ] {
        let checked = check(Entry::Body, input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), 0, "{input:?}");
    }
}

/// The name stands before a mistake of its own, and each is told, on a line of its own.
#[test]
fn a_name_before_an_operator_of_another_language_is_an_error_beside_the_operators() {
    // On one line, only the name's error shows.
    let assert_both = |text: &str, other: &dyn Fn(&str) -> Diag| {
        for line_break in [false, true] {
            let input = text.replace('§', if line_break { "\n  " } else { " " });
            let name = at(&input, "Circle c", 0).end - 1;
            let mut expected = vec![no_pattern(name, "c")];
            if line_break {
                expected.push(other(&input));
            }
            assert_eq!(check(Entry::Body, &input).diags, expected, "{input:?}");
        }
    };
    let word = |input: &str, word: &str, laros: &str| {
        diag(
            Code::S149,
            at(input, &format!(" {word} "), 0).start + 1
                ..at(input, &format!(" {word} "), 0).end - 1,
            word,
            &format!("Laros has no `{word}`"),
            &format!("Write `{laros}` instead."),
        )
        .safe(laros)
    };
    for (text, word_there, laros) in [
        ("x = s is Circle c§and d\ny = 1\n", "and", "&&"),
        ("if (s is Circle c§and d) { g() }\n", "and", "&&"),
        ("if (s is Circle c§or d) { g() }\n", "or", "||"),
    ] {
        assert_both(text, &|input| word(input, word_there, laros));
    }
    // The test has a mistake of its own that no form of Laros stands for.
    for (text, right) in [
        ("x = s is Circle c§? 1 : 2\ny = 1\n", "if (…) 1 else 2"),
        ("if (s is Circle c§? a : b) { g() }\n", "if (…) a else b"),
    ] {
        assert_both(text, &|input| {
            diag(
                Code::S059,
                at(input, "?", 0),
                "?",
                "`? :` is JavaScript's, and Laros has no such operator",
                &format!("Write {right}."),
            )
        });
    }
}

/// `and` and `then` go on with the test in Python and in Lua, and name nothing there.
#[test]
fn a_word_of_another_language_after_the_type_is_no_name() {
    let and = |input: &str| {
        diag(
            Code::S149,
            at(input, "and", 0),
            "and",
            "Laros has no `and`",
            "Write `&&` instead.",
        )
        .safe("&&")
    };
    for input in [
        "x = s is Circle and\n  c\ny = 1\n",
        "if (s is Circle and\n  c) { g() }\n",
        "x = s is Circle and c\n",
        "x = s is Circle\n  and c\n",
    ] {
        assert_eq!(check(Entry::Body, input).diags, [and(input)], "{input:?}");
    }
    let input = "if s is Circle then\n  g()\nend\n";
    let then = diag(
        Code::S020,
        3..14,
        "s is Circle",
        "expected `(`, found `s`",
        "Write `if (s is Circle) { … }` instead.",
    );
    assert_eq!(check(Entry::Body, input).diags, [then]);
}

/// The parentheses that lack are the one error, over the condition, whose advice leaves out what's no
/// condition of Laros's.
#[test]
fn a_header_without_parentheses_that_names_the_tested_value_is_one_error() {
    let mut wrong = Vec::new();
    let texts = [
        ("if", "if § { g() }\nz = 1\n"),
        ("while", "while § {\n  g()\n}\nz = 1\n"),
    ];
    let conditions = [
        "s is Circle c",
        "s is Circle(r)",
        "s is Circle c && c.r > 1",
    ];
    for (word, text) in texts {
        for condition in conditions {
            wrong.extend(differs((Entry::Body, text), condition, "(b)", |start| {
                diag(
                    Code::S020,
                    start..start + condition.len(),
                    condition,
                    "expected `(`, found `s`",
                    &format!("Write `{word} (…) {{ … }}` instead."),
                )
            }));
        }
    }
    assert_none(&wrong, texts.len() * conditions.len());
}

/// `{ g() }` holds no fields, so it's the block of a header that lacks its `)`.
#[test]
fn a_block_behind_a_type_in_a_header_left_open_is_no_pattern() {
    for (header, block) in [
        ("if (s is Circle", "{ g() }"),
        ("while (s is Circle", "{ g() }"),
        ("if (s is Circle", "{\n  g()\n}"),
        ("if (b && s is List<string>", "{ g() }"),
    ] {
        let input = format!("{header} {block}\nh()\n");
        let checked = check(Entry::Body, &input);
        let expected = missing(header.len(), "`)`", "`{`");
        assert_eq!(checked.diags, [expected], "{input:?}");
        assert_eq!(checked.root().children().count(), 2, "{input:?}");
    }
}

#[test]
fn a_name_after_an_instanceof_is_an_error_beside_the_words() {
    let input = concat!(
        "if (s instanceof Circle c) { g(c) }\n",
        "if (s instanceof\n",
        "  Circle c) { g(c) }\n",
        "z = 1\n",
    );
    let word = |nth| {
        diag(
            Code::S149,
            at(input, "instanceof", nth),
            "instanceof",
            "Laros has no `instanceof`",
            "Write `is` instead.",
        )
        .safe("is")
    };
    assert_parse(
        "instanceof_with_a_name",
        Entry::Body,
        input,
        &[
            word(0),
            word(1),
            no_pattern(at(input, " c)", 1).start + 1, "c"),
        ],
    );
}

/// "`x is not Admin` is `!(x is Admin)`" (Expressions → is, rule 1). The name is part of the mistake.
#[test]
fn a_name_after_an_is_not_is_part_of_its_one_error() {
    let mut wrong = Vec::new();
    let texts = [
        "if (§) { g() }\nz = 1\n",
        "x = §\nz = 1\n",
        "x = § && b\nz = 1\n",
        "return §\n",
    ];
    let patterns = [" c", "(r)", "(r) c"];
    for text in texts {
        for pattern in patterns {
            let written = format!("s is not Circle{pattern}");
            let test = &written["s ".len()..];
            wrong.extend(differs(
                (Entry::Body, text),
                &written,
                "!(s is Circle)",
                |start| {
                    let start = start + "s ".len();
                    diag(
                        Code::S149,
                        start..start + test.len(),
                        test,
                        &format!("Laros has no `{test}`"),
                        "Write `!(s is Circle)`.",
                    )
                },
            ));
        }
    }
    assert_none(&wrong, texts.len() * patterns.len());
}

#[test]
fn the_trees_of_tests_with_a_name_or_fields() {
    let input = concat!(
        "if (s is Circle c && c.r > 1) { g(c) }\n",
        "if (s is Circle(r) c) { g(r) }\n",
        "if (s is ui.Circle { r: 1 }) { g() }\n",
        "x = s is List<string> l\n",
        "z = 1\n",
    );
    let at_first = |text: &str| no_pattern(at(input, text, 0).start, text);
    assert_parse(
        "tests_with_a_name_or_fields",
        Entry::Body,
        input,
        &[
            no_pattern(at(input, "c &&", 0).start, "c"),
            at_first("(r) c"),
            at_first("{ r: 1 }"),
            no_pattern(at(input, "l\n", 0).start, "l"),
        ],
    );
}
