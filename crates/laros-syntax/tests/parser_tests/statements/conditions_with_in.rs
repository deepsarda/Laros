//! `if a in xs { … }` and `if a not in xs { … }`, as Python writes them: the parentheses that lack are the
//! one error, as for any condition (Language specification → Statements → Statements of other languages),
//! and the operator's own shows once they're there. An `in` whose condition has its parentheses, or that
//! stands in a value, is the one error itself: "in a text it's `includes`", unless `xs` is written out, a
//! list's literal with `has` alone, and a text's with `includes` alone (Lexical structure → Operators and
//! punctuation).

use laros_diagnostics::{Arg, NoteId, messages::S149, words::Place};

use super::{partly_in_parentheses, without_parentheses};
use crate::around::{assert_none, differs};
use crate::markup::not_complete;
use crate::{Entry, assert_parse, at, diag, of_word};

/// Conditions with Python's `in`.
const CONDITIONS: [&str; 17] = [
    "a in xs",
    "a not in xs",
    "not a in xs",
    "not (a in xs)",
    "t.id in s.ids",
    "f(a) in g(b, c)",
    "a in xs + ys",
    "a in xs and b",
    "n > 3 or a in xs",
    "a in xs && b not in ys",
    "a in [1, 2]",
    "a not in [\"x\"]",
    "c in \"aeiou\"",
    "c not in \"aeiou\"",
    "a in [1] or c in \"yz\"",
    "a in [1] or b not in \"yz\" and c in xs",
    "a in [\"x\", y][0]",
];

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

#[test]
fn a_condition_with_in_and_no_parentheses_is_one_error_whose_quick_fix_writes_them() {
    // The last ones are values called `in`: "None of the words is a keyword, so a value or a function of
    // yours may have the name."
    let conditions = CONDITIONS.iter().chain(&["in", "a.in", "in(a)"]);
    let mut wrong = Vec::new();
    for (word, entry, text) in IN_CODE {
        for condition in conditions.clone() {
            let slip = format!("{word} {condition}");
            let right = format!("{word} (c)");
            wrong.extend(differs((entry, text), &slip, &right, |start| {
                without_parentheses(start + word.len() + 1, word, condition)
            }));
        }
    }
    assert_none(&wrong, IN_CODE.len() * (CONDITIONS.len() + 3));
}

/// The parentheses lack here too, and the word comes first.
#[test]
fn an_elif_with_in_and_no_parentheses_is_one_error_at_its_word() {
    let texts = [
        "if (b) { g() } § { h() }\ny = 2\n",
        "if (b) {\n  g()\n} § {\n  h()\n} else {\n  k()\n}\ny = 2\n",
    ];
    let mut wrong = Vec::new();
    for text in texts {
        for written in CONDITIONS {
            let slip = format!("elif {written}");
            let place = (Entry::Body, text);
            wrong.extend(differs(place, &slip, "else if (c)", |start| {
                of_word("elif", Place::Statement, start..start + "elif".len())
            }));
        }
    }
    assert_none(&wrong, texts.len() * CONDITIONS.len());
}

/// "A keyword followed by whitespace and then something that isn't its construct, like `@if x {`:
/// that's a typo, not text, and the error says what was meant" (Markup → Modes → Back to code with
/// @, rule 3). The `in` is a mistake of its own, so parentheses alone wouldn't mend it.
#[test]
fn a_condition_with_in_and_no_parentheses_in_markup_is_the_one_error_of_its_if() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (word, text) in IN_MARKUP.into_iter().filter(|(word, _)| *word == "@if") {
        for written in CONDITIONS {
            all += 1;
            let slip = format!("{word} {written}");
            wrong.extend(differs((Entry::Content, text), &slip, "@if (c)", |start| {
                diag(not_complete(word), start..start + word.len(), word)
            }));
        }
    }
    assert_none(&wrong, all);
}

/// "A second pair goes around the whole test."
#[test]
fn parentheses_around_a_part_of_a_condition_with_in_are_one_error() {
    let conditions = [
        "(a in xs or b) and c",
        "(a) and b in xs",
        "(a or b) and c in \"yz\"",
        "(a) in xs",
        "(a) not in xs",
        "(a) in [1, 2]",
        "(a) not in \"yz\"",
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
        for condition in conditions {
            let slip = format!("{word} {condition}");
            let right = format!("{word} (c)");
            wrong.extend(differs((entry, &text), &slip, &right, |start| {
                partly_in_parentheses(start + word.len() + 1, word, condition)
            }));
        }
    }
    assert_none(&wrong, (IN_CODE.len() + IN_MARKUP.len()) * conditions.len());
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
        (
            "a in [1, 2]",
            "in",
            NoteId::TestTheLiteral.with(["[1, 2]", "has", "a"]),
        ),
        (
            "a not in [1, 2]",
            "not in",
            NoteId::TestTheLiteralForNone.with(["[1, 2]", "has", "a"]),
        ),
        (
            "a in []",
            "in",
            NoteId::TestTheLiteral.with(["[]", "has", "a"]),
        ),
        (
            "c in \"aeiou\"",
            "in",
            NoteId::TestTheLiteral.with(["\"aeiou\"", "includes", "c"]),
        ),
        (
            "c not in \"aeiou\"",
            "not in",
            NoteId::TestTheLiteralForNone.with(["\"aeiou\"", "includes", "c"]),
        ),
        (
            "c in \"x@{b}\"",
            "in",
            NoteId::TestTheLiteral.with(["\"x@{b}\"", "includes", "c"]),
        ),
        // What a literal is only a part of may be either.
        (
            "a in [\"x\", y][0]",
            "in",
            NoteId::TestWhatHasIt.with(["[\"x\", y][0]", "a"]),
        ),
        (
            "a in [1] + xs",
            "in",
            NoteId::TestWhatHasIt.with([NoteId::InParentheses.with(["[1] + xs"]), Arg::from("a")]),
        ),
        (
            "a not in h([1])",
            "not in",
            NoteId::TestThatNoneHas.with(["h([1])", "a"]),
        ),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (written, op, fix) in rows.clone() {
            wrong.extend(differs(place, written, "a == b", |start| {
                let start = start + 2;
                diag(
                    S149 {
                        word: op,
                        fix: fix.clone(),
                    },
                    start..start + op.len(),
                    op,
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
    let no_paren = |word: &str, condition: &str| {
        without_parentheses(at(input, condition, 0).start, word, condition)
    };
    let checked = assert_parse(
        "conditions_with_in_above_an_indented_block",
        Entry::Body,
        input,
        &[
            no_paren("if", "a in xs"),
            of_word("elif", Place::Statement, at(input, "elif", 0)),
            no_paren("while", "a in [1, 2]"),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}
