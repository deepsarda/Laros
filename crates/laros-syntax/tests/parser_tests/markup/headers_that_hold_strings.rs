//! `@if` with a header as another language writes it, over a value with a string or an element in it. As
//! in code (`statements/headers_that_hold_strings.rs`), a `;`, a `)`, a `{` or an `@` that's text there is
//! no part of the header: each is one error, and its advice, put in place of what was written, has no
//! error and holds the string or the element byte for byte (Language specification → Statements →
//! Statements of other languages, and Markup → Modes → Back to code with @, rule 3).

use laros_diagnostics::{
    Code, NoteId,
    messages::{S025, S159},
};

use crate::around::{assert_none, differs};
use crate::statements::headers_that_hold_strings::{
    CONDITIONS, ELEMENTS, PARTS, STRINGS, only_a_part, put_together, strings_and_elements,
};
use crate::{Entry, check, diag};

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

/// "`@if x {`: that's a typo, not text, and the error says what was meant."
#[test]
fn an_if_in_markup_with_a_string_and_no_parentheses_keeps_the_string() {
    let mut wrong = Vec::new();
    for (word, text) in CONDITIONALS {
        let (anchor, called, shown) = match word {
            "@if" => ("@if", "an @if", "\\@if"),
            _ => ("else", "an else if", "@{\"else\"}"),
        };
        for (written, condition, _) in CONDITIONS {
            for held in STRINGS {
                let written = format!("{word} {}", written.replace('X', held));
                let right = format!("{word} ({})", condition.replace('X', held));
                wrong.extend(differs((Entry::Content, text), &written, &right, |start| {
                    diag(
                        S025 {
                            found: format!("{written} {{"),
                            word: called,
                            missing: NoteId::ParensAroundCondition,
                            fix: NoteId::WriteIt.with([format!("{right} {{")]),
                            text: anchor,
                            escaped: shown,
                        },
                        start..start + anchor.len(),
                        anchor,
                    )
                }));
            }
        }
    }
    assert_none(
        &wrong,
        CONDITIONALS.len() * CONDITIONS.len() * STRINGS.len(),
    );
}

#[test]
fn an_if_in_markup_with_a_string_and_only_a_part_in_parentheses_keeps_the_string() {
    let mut wrong = Vec::new();
    for (word, text) in CONDITIONALS {
        // The advice for the `if` of an `else` starts at that `if`.
        let named = word.strip_prefix("else ").unwrap_or(word);
        for (part, next, rest, condition) in PARTS {
            for held in strings_and_elements() {
                let [part, rest, condition] =
                    [part, rest, condition].map(|text| text.replace('X', held));
                let (written, at) = put_together(&part, next, &rest);
                let written = format!("{word} {written}");
                let right = format!("{word} ({condition})");
                wrong.extend(differs((Entry::Content, text), &written, &right, |start| {
                    only_a_part(start + word.len() + 1 + at, next, named, &condition)
                }));
            }
        }
    }
    assert_none(
        &wrong,
        CONDITIONALS.len() * PARTS.len() * strings_and_elements().count(),
    );
}

/// "`@elseif (…) {` and `@elif (…) {` get what Laros has instead."
#[test]
fn an_elif_in_markup_with_a_string_keeps_the_string() {
    let mut wrong = Vec::new();
    let text = "<p>@if (c) { <b>x</b> } § { <b>y</b> } else { z }</p>\n<i>z</i>\n";
    let words = ["elif", "@elif", "@elseif"];
    let conditions = ["text.includes(X)", "!text.includes(X)", "a && text == X"];
    for word in words {
        for condition in conditions {
            for held in strings_and_elements() {
                let condition = condition.replace('X', held);
                let written = format!("{word} ({condition})");
                let right = format!("else if ({condition})");
                wrong.extend(differs((Entry::Content, text), &written, &right, |start| {
                    diag(
                        S159 {
                            word,
                            fix: NoteId::WriteInstead.with([format!("{right} {{ … }}")]),
                        },
                        start..start + word.len(),
                        word,
                    )
                }));
            }
        }
    }
    assert_none(
        &wrong,
        words.len() * conditions.len() * strings_and_elements().count(),
    );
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
