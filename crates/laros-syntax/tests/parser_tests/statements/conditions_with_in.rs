//! `if a in xs { … }` and `if a not in xs { … }`, as Python writes them, get `if (xs.has(a)) { … }`
//! and `if (!xs.has(a)) { … }`: "in a text it's `includes`, and the advice names both, unless `xs`
//! is written out: a list's literal gets `has` alone, and a text's gets `includes` alone" (Language
//! specification → Statements → Statements of other languages). The parentheses that lack are the
//! one error, as for any condition, and "what the advice already writes is no error of its own". An
//! `in` whose condition has its parentheses, or that stands in a value, is the one error itself
//! (Lexical structure → Operators and punctuation).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at, diag};

/// A condition as it's written, what it is in Laros, its first word, and the same test in a text,
/// where the advice names that too.
type Condition = (&'static str, &'static str, &'static str, &'static str);

const CONDITIONS: [Condition; 17] = [
    ("a in xs", "xs.has(a)", "a", "xs.includes(a)"),
    ("a not in xs", "!xs.has(a)", "a", "!xs.includes(a)"),
    // Python's `not` takes the whole test after it.
    ("not a in xs", "!xs.has(a)", "not", "!xs.includes(a)"),
    ("not (a in xs)", "!xs.has(a)", "not", "!xs.includes(a)"),
    (
        "t.id in s.ids",
        "s.ids.has(t.id)",
        "t",
        "s.ids.includes(t.id)",
    ),
    (
        "f(a) in g(b, c)",
        "g(b, c).has(f(a))",
        "f",
        "g(b, c).includes(f(a))",
    ),
    (
        "a in xs + ys",
        "(xs + ys).has(a)",
        "a",
        "(xs + ys).includes(a)",
    ),
    ("a in xs and b", "xs.has(a) && b", "a", "xs.includes(a)"),
    (
        "n > 3 or a in xs",
        "n > 3 || xs.has(a)",
        "n",
        "xs.includes(a)",
    ),
    (
        "a in xs && b not in ys",
        "xs.has(a) && !ys.has(b)",
        "a",
        "xs.includes(a) and !ys.includes(b)",
    ),
    // A list or a text that is written out.
    ("a in [1, 2]", "[1, 2].has(a)", "a", ""),
    ("a not in [\"x\"]", "![\"x\"].has(a)", "a", ""),
    ("c in \"aeiou\"", "\"aeiou\".includes(c)", "c", ""),
    ("c not in \"aeiou\"", "!\"aeiou\".includes(c)", "c", ""),
    (
        "a in [1] or c in \"yz\"",
        "[1].has(a) || \"yz\".includes(c)",
        "a",
        "",
    ),
    // Only the third test has a list or a text that isn't.
    (
        "a in [1] or b not in \"yz\" and c in xs",
        "[1].has(a) || !\"yz\".includes(b) && xs.has(c)",
        "a",
        "xs.includes(c)",
    ),
    // An item of a list that is written out may be either.
    (
        "a in [\"x\", y][0]",
        "[\"x\", y][0].has(a)",
        "a",
        "[\"x\", y][0].includes(a)",
    ),
];

/// The second sentence of the advice, where it names the test in a text too.
fn or_in_a_text(test: &str) -> String {
    if test.is_empty() {
        String::new()
    } else {
        format!(" In a text, write {test}.")
    }
}

/// Texts with `§` for `if a in xs`, or for the same with another word.
const IN_CODE: [(&str, Entry, &str); 6] = [
    ("if", Entry::Body, "§ { g() }\ny = 2\n"),
    (
        "if",
        Entry::Body,
        "§ {\n  g()\n  h()\n} else {\n  k()\n}\ny = 2\n",
    ),
    (
        "if",
        Entry::Body,
        "if (b) { g() } else § { h() } else { k() }\ny = 2\n",
    ),
    ("if", Entry::Body, "x = § { 1 } else { 2 }\ny = 2\n"),
    (
        "if",
        Entry::File,
        "component A() {\n  § { <p>a</p> }\n  <p>b</p>\n}\nnumber n = 1\n",
    ),
    ("while", Entry::Body, "§ {\n  g()\n}\ny = 2\n"),
];

/// The same in markup, after the `@` of an `@if` or without one.
const IN_MARKUP: [(&str, &str); 4] = [
    ("@if", "<p>§ { <b>x</b> }</p>\n<i>z</i>\n"),
    (
        "@if",
        "<div>\n  § {\n    <b>x</b>\n  } else {\n    <b>y</b>\n  }\n</div>\n<i>z</i>\n",
    ),
    (
        "else if",
        "<p>@if (b) { <b>x</b> } § { <b>y</b> }</p>\n<i>z</i>\n",
    ),
    (
        "else if",
        "<div>\n  @if (b) {\n    <b>x</b>\n  } § {\n    <b>y</b>\n  } else {\n    <b>w</b>\n  }\n</div>\n<i>z</i>\n",
    ),
];

/// Asserts that each of `conditions` is one error at its first word after an `if` or a `while`.
#[track_caller]
fn assert_written_in_parentheses(conditions: &[Condition]) {
    let mut wrong = Vec::new();
    for (word, entry, text) in IN_CODE {
        for (written, laros, first, in_a_text) in conditions {
            let slip = format!("{word} {written}");
            let right = format!("{word} (c)");
            wrong.extend(differs((entry, text), &slip, &right, |start| {
                let start = start + word.len() + 1;
                diag(
                    Code::S020,
                    start..start + first.len(),
                    first,
                    &format!("expected `(`, found `{first}`"),
                    &format!(
                        "Write `{word} ({laros}) {{ … }}` instead.{}",
                        or_in_a_text(in_a_text)
                    ),
                )
            }));
        }
    }
    assert_none(&wrong, IN_CODE.len() * conditions.len());
}

#[test]
fn a_condition_with_in_and_no_parentheses_is_one_error_that_writes_the_test() {
    assert_written_in_parentheses(&CONDITIONS);
}

/// "None of the words is a keyword, so a value or a function of yours may have the name."
#[test]
fn a_condition_that_is_a_value_called_in_is_written_as_it_is() {
    assert_written_in_parentheses(&[
        ("in", "in", "in", ""),
        ("a.in", "a.in", "a", ""),
        ("in(a)", "in(a)", "in", ""),
    ]);
}

/// "`elif (a)`" gets "`else if (a)`", and here with the parentheses that lack too.
#[test]
fn an_elif_with_in_and_no_parentheses_is_one_error_that_writes_the_else_if() {
    let texts = [
        "if (b) { g() } § { h() }\ny = 2\n",
        "if (b) {\n  g()\n} § {\n  h()\n} else {\n  k()\n}\ny = 2\n",
    ];
    let mut wrong = Vec::new();
    for text in texts {
        for (written, laros, _, in_a_text) in CONDITIONS {
            let slip = format!("elif {written}");
            wrong.extend(differs(
                (Entry::Body, text),
                &slip,
                "else if (c)",
                |start| {
                    diag(
                        Code::S159,
                        start..start + "elif".len(),
                        "elif",
                        "Laros has no `elif`",
                        &format!(
                            "Write `else if ({laros}) {{ … }}` instead.{}",
                            or_in_a_text(in_a_text)
                        ),
                    )
                },
            ));
        }
    }
    assert_none(&wrong, texts.len() * CONDITIONS.len());
}

/// "A keyword followed by whitespace and then something that isn't its construct, like `@if x {`:
/// that's a typo, not text, and the error says what was meant" (Markup → Modes → Back to code with
/// @, rule 3), and the same for the `if` of an `else` (rule 2).
#[test]
fn a_condition_with_in_and_no_parentheses_in_markup_is_one_error_that_writes_the_test() {
    let mut wrong = Vec::new();
    for (word, text) in IN_MARKUP {
        let (anchor, called, shown) = match word {
            "@if" => ("@if", "an @if", "\\@if"),
            _ => ("else", "an else if", "@{\"else\"}"),
        };
        for (written, laros, _, in_a_text) in CONDITIONS {
            let slip = format!("{word} {written}");
            let right = format!("{word} (c)");
            wrong.extend(differs((Entry::Content, text), &slip, &right, |start| {
                diag(
                    Code::S025,
                    start..start + anchor.len(),
                    anchor,
                    &format!(
                        "`{slip} {{` looks like {called} without the parentheses around its \
                         condition"
                    ),
                    &format!(
                        "Write `{word} ({laros}) {{`.{} To show the text \"{anchor}\", write \
                         `{shown}`.",
                        or_in_a_text(in_a_text)
                    ),
                )
            }));
        }
    }
    assert_none(&wrong, IN_MARKUP.len() * CONDITIONS.len());
}

/// "The parentheses go around the whole condition", so a part of it that has them is told where they
/// go, at what follows the part.
#[test]
fn parentheses_around_a_part_of_a_condition_with_in_are_one_error_that_writes_the_test() {
    let conditions: [Condition; 7] = [
        (
            "(a in xs or b) and c",
            "(xs.has(a) || b) && c",
            "and",
            "xs.includes(a)",
        ),
        (
            "(a) and b in xs",
            "(a) && xs.has(b)",
            "and",
            "xs.includes(b)",
        ),
        (
            "(a or b) and c in \"yz\"",
            "(a || b) && \"yz\".includes(c)",
            "and",
            "",
        ),
        ("(a) in xs", "xs.has(a)", "in", "xs.includes(a)"),
        ("(a) not in xs", "!xs.has(a)", "not in", "!xs.includes(a)"),
        ("(a) in [1, 2]", "[1, 2].has(a)", "in", ""),
        ("(a) not in \"yz\"", "!\"yz\".includes(a)", "not in", ""),
    ];
    let in_markup = IN_MARKUP.map(|(word, text)| {
        let word = word.strip_prefix("else ").unwrap_or(word);
        (word, Entry::Content, text)
    });
    let mut wrong = Vec::new();
    for (word, entry, text) in IN_CODE.into_iter().chain(in_markup) {
        // In markup `§` has the `else` too.
        let text = match word {
            "if" if entry == Entry::Content => text.replace('§', "else §"),
            _ => text.to_owned(),
        };
        for (written, laros, next, in_a_text) in conditions {
            let slip = format!("{word} {written}");
            let right = format!("{word} (c)");
            wrong.extend(differs((entry, &text), &slip, &right, |start| {
                let part = written.find(')').expect("the part's `)`") + ") ".len();
                let start = start + word.len() + 1 + part;
                diag(
                    Code::S020,
                    start..start + next.len(),
                    next,
                    &format!("expected `{{`, found `{next}`"),
                    &format!(
                        "Write `{word} ({laros}) {{ … }}` instead.{}",
                        or_in_a_text(in_a_text)
                    ),
                )
            }));
        }
    }
    assert_none(&wrong, (IN_CODE.len() + IN_MARKUP.len()) * conditions.len());
}

/// `@unless (…) {` and `@elseif (…) {` "get what Laros has instead" (Markup → Modes → Back to code
/// with @, rule 3), and that has the condition in Laros.
#[test]
fn a_word_of_another_template_language_with_in_is_one_error_that_writes_the_test() {
    let alone = "<p>§ { <b>x</b> }</p>\n<i>z</i>\n";
    let after_an_if = "<p>@if (b) { <b>x</b> } § { <b>y</b> } else { c }</p>\n<i>z</i>\n";
    let rows = [
        (
            alone,
            "@unless",
            "a in xs",
            "@if",
            "!xs.has(a)",
            "!xs.includes(a)",
        ),
        (
            alone,
            "@unless",
            "a not in xs",
            "@if",
            "xs.has(a)",
            "xs.includes(a)",
        ),
        (alone, "@unless", "a in [1, 2]", "@if", "![1, 2].has(a)", ""),
        (
            alone,
            "@unless",
            "c not in \"yz\"",
            "@if",
            "\"yz\".includes(c)",
            "",
        ),
        (
            alone,
            "@unless",
            "a in xs and b",
            "@if",
            "!(xs.has(a) && b)",
            "xs.includes(a)",
        ),
        (
            after_an_if,
            "elseif",
            "a in xs",
            "else if",
            "xs.has(a)",
            "xs.includes(a)",
        ),
        (
            after_an_if,
            "@elseif",
            "a not in xs",
            "else if",
            "!xs.has(a)",
            "!xs.includes(a)",
        ),
        (
            after_an_if,
            "elif",
            "a in [1, 2]",
            "else if",
            "[1, 2].has(a)",
            "",
        ),
        (
            after_an_if,
            "@elif",
            "c in \"yz\"",
            "else if",
            "\"yz\".includes(c)",
            "",
        ),
    ];
    let mut wrong = Vec::new();
    for (text, word, written, instead, laros, in_a_text) in rows {
        let slip = format!("{word} ({written})");
        let right = format!("{instead} (c)");
        wrong.extend(differs((Entry::Content, text), &slip, &right, |start| {
            diag(
                Code::S159,
                start..start + word.len(),
                word,
                &format!("Laros has no `{word}`"),
                &format!(
                    "Write `{instead} ({laros}) {{ … }}` instead.{}",
                    or_in_a_text(in_a_text)
                ),
            )
        }));
    }
    assert_none(&wrong, rows.len());
}

/// The operator is the mistake where the parentheses stand, and in any other value.
#[test]
fn an_in_before_a_list_or_a_text_written_out_names_the_one_test_it_has() {
    let places = [
        (Entry::Body, "if (§) { g() }\ny = 2\n"),
        (Entry::Body, "while (§) { g() }\ny = 2\n"),
        (Entry::Body, "x = if (§) 1 else 2\ny = 2\n"),
        (Entry::Body, "boolean x = §\ny = 2\n"),
        (Entry::Body, "f(§, 1)\ny = 2\n"),
        (Entry::Body, "x = l.filter((number n) => §)\ny = 2\n"),
        (Entry::Content, "<p>@if (§) { <b>x</b> }</p>\n<i>z</i>\n"),
        (Entry::Content, "<p>@{f(§)}</p>\n<i>z</i>\n"),
        (Entry::Content, "<p class:done=@{§}>x</p>\n<i>z</i>\n"),
    ];
    let rows = [
        ("a in [1, 2]", "in", "Write [1, 2].has(a)."),
        ("a not in [1, 2]", "not in", "Write ![1, 2].has(a)."),
        ("a in []", "in", "Write [].has(a)."),
        ("c in \"aeiou\"", "in", "Write \"aeiou\".includes(c)."),
        (
            "c not in \"aeiou\"",
            "not in",
            "Write !\"aeiou\".includes(c).",
        ),
        ("c in \"x${b}\"", "in", "Write \"x${b}\".includes(c)."),
        // What a literal is only a part of may be either.
        (
            "a in [\"x\", y][0]",
            "in",
            "Write [\"x\", y][0].has(a). In a text, write [\"x\", y][0].includes(a).",
        ),
        (
            "a in [1] + xs",
            "in",
            "Write ([1] + xs).has(a). In a text, write ([1] + xs).includes(a).",
        ),
        (
            "a not in h([1])",
            "not in",
            "Write !h([1]).has(a). In a text, write !h([1]).includes(a).",
        ),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (written, op, fix) in rows {
            wrong.extend(differs(place, written, "a == b", |start| {
                let start = start + 2;
                diag(
                    Code::S149,
                    start..start + op.len(),
                    op,
                    &format!("Laros has no `{op}`"),
                    fix,
                )
            }));
        }
    }
    assert_none(&wrong, places.len() * rows.len());
}

/// The lines indented further are the block, as in Python, and the chain goes on.
#[test]
fn conditions_with_in_whose_block_is_indented_below_a_colon_are_one_error_each() {
    let input = concat!(
        "if a in xs:\n",
        "  g()\n",
        "elif b not in \"yz\" and c:\n",
        "  h()\n",
        "else:\n",
        "  k()\n",
        "while a in [1, 2]:\n",
        "  g()\n",
        "k()\n",
    );
    let no_paren = |line: &str, word: &str, fix: &str| {
        let start = at(input, line, 0).start + word.len() + 1;
        let message = "expected `(`, found `a`";
        diag(Code::S020, start..start + 1, "a", message, fix)
    };
    let checked = assert_parse(
        "conditions_with_in_above_an_indented_block",
        Entry::Body,
        input,
        &[
            no_paren(
                "if a in",
                "if",
                "Write `if (xs.has(a)) { … }` instead. In a text, write xs.includes(a).",
            ),
            diag(
                Code::S159,
                at(input, "elif", 0),
                "elif",
                "Laros has no `elif`",
                "Write `else if (!\"yz\".includes(b) && c) { … }` instead.",
            ),
            no_paren(
                "while a in",
                "while",
                "Write `while ([1, 2].has(a)) { … }` instead.",
            ),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}
