//! `@if` with a header as another language writes it, over a value with a string or an element in it. As
//! in code (`statements/headers_that_hold_strings.rs`), a `;`, a `)`, a `{` or an `@` that's text there is
//! no part of the header: each is one error, and its block stays (Language specification → Statements →
//! Statements of other languages, and Markup → Modes → Back to code with @, rule 3).

use laros_diagnostics::{Code, words::Place};

use super::not_complete;
use crate::around::{assert_none, differs};
use crate::statements::headers_that_hold_strings::{
    CONDITIONS, ELEMENTS, PARTS, STRINGS, strings_and_elements,
};
use crate::statements::partly_in_parentheses;
use crate::{Diag, Entry, assert_errors, at, check, diag, of_word};

/// Texts with `§` for a loop up to its block.
const LOOPS: [(Entry, &str); 3] = [
    (Entry::Content, "<ul>§ { <li>a</li> }</ul>\n<b>c</b>\n"),
    (
        Entry::Content,
        "<ul>\n  § {\n    <li>a</li>\n  }\n</ul>\n<b>c</b>\n",
    ),
    (
        Entry::File,
        "component A() {\n  <ul>§ { <li>a</li> }</ul>\n}\nnumber n = 1\n",
    ),
];

/// The error of the `keyword` that starts at `start`, and isn't complete.
fn incomplete_at(start: usize, keyword: &str) -> Diag {
    diag(not_complete(keyword), start..start + keyword.len(), keyword)
}

/// Texts with `§` for an `@if` or an `else if` up to its block.
const CONDITIONALS: [(&str, &str); 3] = [
    ("@if", "<p>§ { <b>x</b> }</p>\n<i>z</i>\n"),
    (
        "@if",
        "<div>\n  § {\n    <b>x</b>\n  } else {\n    <b>y</b>\n  }\n</div>\n<i>z</i>\n",
    ),
    (
        "else if",
        "<p>@if (c) { <b>x</b> } § { <b>y</b> }</p>\n<i>z</i>\n",
    ),
];

/// "`@if x {`: that's a typo, not text, and the error says what was meant." The quick fix writes the
/// parentheses around a condition that Laros has as it's written. An `@` may be another keyword's, so the
/// strings that hold one are tested below.
#[test]
fn an_if_in_markup_with_a_string_and_no_parentheses_keeps_the_string() {
    let mut wrong = Vec::new();
    let strings: Vec<&str> = STRINGS.into_iter().filter(|s| !s.contains('@')).collect();
    let texts = CONDITIONALS.map(|(word, text)| (word == "@if").then_some(text));
    let texts: Vec<&str> = texts.into_iter().flatten().collect();
    for text in &texts {
        for (written, condition) in CONDITIONS {
            for held in &strings {
                let [written, condition] = [written, condition].map(|code| code.replace('X', held));
                let input = format!("@if {written}");
                let right = format!("@if ({condition})");
                wrong.extend(differs((Entry::Content, text), &input, &right, |start| {
                    let error = incomplete_at(start, "@if");
                    if written == condition {
                        let header = start + "@if ".len()..start + input.len();
                        error.not_safe_over(header, &format!("({condition})"))
                    } else {
                        error
                    }
                }));
            }
        }
    }
    assert_eq!(strings.len(), 14);
    assert_none(&wrong, texts.len() * CONDITIONS.len() * strings.len());
}

/// It's the same error with an `@` in the string, without a quick fix, and none more on the lines below.
#[test]
fn an_if_in_markup_with_an_at_sign_in_its_string_is_one_error_at_its_word() {
    let input = concat!(
        "<div>\n  @if email.includes(\"@\") {\n    <b>x</b>\n  } else {\n    <b>y</b>\n  }\n</div>\n",
        "<i>z</i>\n",
    );
    assert_errors(
        Entry::Content,
        input,
        &[incomplete_at(at(input, "@if", 0).start, "@if")],
    );
}

#[test]
fn an_if_in_markup_with_a_string_and_only_a_part_in_parentheses_is_one_error_over_it() {
    let mut wrong = Vec::new();
    for (word, text) in CONDITIONALS {
        // The error for the `if` of an `else` names that `if`.
        let named = word.strip_prefix("else ").unwrap_or(word);
        for condition in PARTS {
            for held in strings_and_elements() {
                let condition = condition.replace('X', held);
                let written = format!("{word} {condition}");
                let right = format!("{word} (c)");
                wrong.extend(differs((Entry::Content, text), &written, &right, |start| {
                    partly_in_parentheses(start + word.len() + 1, named, &condition)
                }));
            }
        }
    }
    assert_none(
        &wrong,
        CONDITIONALS.len() * PARTS.len() * strings_and_elements().count(),
    );
}

/// "`@elseif (…) {`, `@elsif (…) {` and `@elif (…) {` say what Laros has instead." The parentheses are
/// counted byte by byte, so one in a string or an element counts too, and those aren't here.
#[test]
fn an_elif_in_markup_with_a_string_keeps_the_string() {
    let mut wrong = Vec::new();
    let mut all = 0;
    let text = "<p>@if (c) { <b>x</b> } § { <b>y</b> } else { z }</p>\n<i>z</i>\n";
    let words = ["elif", "@elif", "@elseif"];
    let conditions = ["text.includes(X)", "!text.includes(X)", "a && text == X"];
    for word in words {
        let has_no_parenthesis = |held: &&str| !word.starts_with('@') || !held.contains(['(', ')']);
        for condition in conditions {
            for held in strings_and_elements().filter(has_no_parenthesis) {
                all += 1;
                let condition = condition.replace('X', held);
                let written = format!("{word} ({condition})");
                let right = format!("else if ({condition})");
                wrong.extend(differs((Entry::Content, text), &written, &right, |start| {
                    let place = if word.starts_with('@') {
                        Place::MarkupWord
                    } else {
                        Place::Statement
                    };
                    of_word(word, place, start..start + word.len())
                }));
            }
        }
    }
    // 24 strings and elements behind `elif`, and the 16 with no parenthesis behind the other two.
    assert_eq!(all, 3 * (24 + 2 * 16));
    assert_none(&wrong, all);
}

/// With no parentheses, the text up to an element's tag tells that it's no text: "that's a typo, not text, and
/// the error says what was meant". So the error is at the word, whatever the element holds.
#[test]
fn a_header_in_markup_with_an_element_and_no_parentheses_is_one_error_at_its_word() {
    let headers = [
        ("@for", "@for todo in text.split(X)"),
        ("@for", "@for let i = 0; i < text.split(X).length; i++"),
        ("@if", "@if text.includes(X)"),
        ("@if", "@if not text.includes(X)"),
    ];
    let mut wrong = Vec::new();
    for (entry, text) in LOOPS {
        for (word, header) in headers {
            for element in ELEMENTS {
                let input = text.replace('§', &header.replace('X', element));
                let start = text.find('§').expect("a place for the header");
                let found = check(entry, &input).diags;
                let is_right = matches!(
                    &found[..],
                    [error] if error.code == Code::S025 && error.at == (start..start + word.len())
                );
                if !is_right {
                    wrong.push(format!("{input:?}\n  {found:?}"));
                }
            }
        }
    }
    assert_none(&wrong, LOOPS.len() * headers.len() * ELEMENTS.len());
}
