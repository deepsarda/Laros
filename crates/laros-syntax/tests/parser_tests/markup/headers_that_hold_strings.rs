//! `@for`, `@foreach` and `@if` with a header as another language writes it, over a value with a
//! string or an element in it. As in code (`statements/headers_that_hold_strings.rs`), a `;`, a `)`, a
//! `{` or an `@` that's text there is no part of the header: each is one error, and its advice, put in
//! place of what was written, has no error and holds the string or the element byte for byte (Language
//! specification → Statements → Statements of other languages, and Markup → Modes → Back to code with
//! @, rule 3).

use laros_diagnostics::{
    Code, NoteId,
    messages::{S025, S159},
};

use crate::around::{assert_none, differs};
use crate::statements::headers_that_hold_strings::{
    CONDITIONS, ELEMENTS, PARTS, STRINGS, advises_another_header, header_in, only_a_part,
    put_together, strings_and_elements,
};
use crate::statements::loops_of_other_languages::no_loop;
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

/// Headers with `X` for a string, and what Laros has in its parentheses. What a loop shows needs a
/// key, which is the item itself where that's a string.
const OVER_A_LIST: [(&str, &str); 7] = [
    (
        "todo in text.split(X)",
        "string todo of text.split(X); key todo",
    ),
    (
        "_, todo := range text.split(X)",
        "string todo of text.split(X); key todo",
    ),
    (
        "todo in text.split(X)[1..3]",
        "string todo of text.split(X).skip(1).take(2); key todo",
    ),
    (
        "todo in todos.filter((Todo t) => t.has(X))",
        "Todo todo of todos.filter((Todo t) => t.has(X)); key todo.id",
    ),
    // A key that's written stays too.
    (
        "todo in text.split(X); key todo.name",
        "Todo todo of text.split(X); key todo.name",
    ),
    (
        "todo in todos; key todo.id + X",
        "Todo todo of todos; key todo.id + X",
    ),
    (
        "i in range(len(text.split(X)))",
        "number i of List.range(0, text.split(X).length); key i",
    ),
];

#[test]
fn a_loop_in_markup_over_a_value_with_a_string_is_one_error_that_keeps_the_string() {
    let mut wrong = Vec::new();
    for place in LOOPS {
        for (header, right) in OVER_A_LIST {
            for held in strings_and_elements() {
                let header = header.replace('X', held);
                let right = format!("@for ({})", right.replace('X', held));
                let written = format!("@for ({header})");
                wrong.extend(differs(place, &written, &right, |start| {
                    no_loop(start, &written, &written, &right)
                }));
            }
        }
    }
    assert_none(
        &wrong,
        LOOPS.len() * OVER_A_LIST.len() * strings_and_elements().count(),
    );
}

/// With no parentheses it's the same loop, and the same advice.
#[test]
fn a_loop_in_markup_with_no_parentheses_keeps_the_string() {
    let mut wrong = Vec::new();
    let counts = (
        "let i = 0; i < text.split(X).length; i++",
        "number i of List.range(0, text.split(X).length); key i",
    );
    let in_parentheses = (
        "(todo) in text.split(X)",
        "string todo of text.split(X); key todo",
    );
    let rows: Vec<_> = OVER_A_LIST
        .into_iter()
        .chain([counts, in_parentheses])
        .collect();
    for (entry, text) in LOOPS {
        for (header, right) in &rows {
            for held in STRINGS {
                let right = format!("@for ({})", right.replace('X', held));
                let written = format!("@for {}", header.replace('X', held));
                let [input, put] = [&written, &right].map(|header| text.replace('§', header));
                wrong.extend(advises_another_header(entry, &input, &right, &put));
            }
        }
    }
    assert_none(&wrong, LOOPS.len() * rows.len() * STRINGS.len());
}

#[test]
fn the_two_forms_of_a_loop_with_and_without_parentheses_have_the_same_advice() {
    let headers = [
        ("todo in todos", "@for (Todo todo of todos; key todo.id)"),
        ("(todo) in todos", "@for (Todo todo of todos; key todo.id)"),
        (
            "_, todo := range todos",
            "@for (Todo todo of todos; key todo.id)",
        ),
        (
            "name in user.names",
            "@for (string name of user.names; key name)",
        ),
        ("i in 0..3", "@for (number i of List.range(0, 3); key i)"),
        (
            "let i = 0; i < 3; i++",
            "@for (number i of List.range(0, 3); key i)",
        ),
        (
            "let i = 3; i > 0; i--",
            "@for (number i of List.range(1, 4).reversed(); key i)",
        ),
    ];
    for (entry, text) in LOOPS {
        for (header, right) in headers {
            let mut forms = vec![format!("@for {header}")];
            // An item alone in parentheses has no others around the header.
            if !header.starts_with('(') {
                forms.push(format!("@for ({header})"));
            }
            for written in forms {
                let input = text.replace('§', &written);
                let found = check(entry, &input).diags;
                let advice: Vec<_> = found.iter().map(|error| header_in(&error.fix)).collect();
                assert_eq!(advice, [Some(right)], "{input:?}\n  {found:?}");
            }
        }
    }
}

/// "`@foreach (…) {`" gets what Laros has instead, at its word. PHP writes a `$` before each name,
/// and one in a string is text.
#[test]
fn a_foreach_in_markup_over_a_value_with_a_string_is_one_error_that_keeps_the_string() {
    let mut wrong = Vec::new();
    let rows = [
        (
            "(todo in text.split(X))",
            "string todo of text.split(X); key todo",
        ),
        (
            "(text.split(X) as todo)",
            "string todo of text.split(X); key todo",
        ),
        (
            "($text.split(X) as $todo)",
            "string todo of text.split(X); key todo",
        ),
        (
            "(split(X, $text) as $todo)",
            "Todo todo of split(X, text); key todo.id",
        ),
    ];
    for place in LOOPS {
        for (header, right) in rows {
            for held in strings_and_elements() {
                let written = format!("@foreach {}", header.replace('X', held));
                let right = format!("@for ({})", right.replace('X', held));
                wrong.extend(differs(place, &written, &right, |start| {
                    diag(
                        S159 {
                            word: "@foreach",
                            fix: NoteId::WriteInstead.with([format!("{right} {{ … }}")]),
                        },
                        start..start + "@foreach".len(),
                        "@foreach",
                    )
                }));
            }
        }
    }
    assert_none(
        &wrong,
        LOOPS.len() * rows.len() * strings_and_elements().count(),
    );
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
