//! The header of a condition as another language writes it, over a value with a string or an element in
//! it: `if text.split(";").has(a) { … }`. The advice is the header in Laros (Language specification →
//! Statements → Statements of other languages). So a `;`, a `)`, a `{` or an ` in ` that's text there is
//! no part of the header: each is one error, and its advice, put in place of what was written, has no
//! error and holds the string or the element byte for byte. The same headers in markup are in
//! `markup/headers_that_hold_strings.rs`.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S159},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, check, diag};

/// Strings that hold what a header is told by: its brackets, its separators, its words, a hole.
#[rustfmt::skip]
pub(crate) const STRINGS: [&str; 17] = [
    "\";\"", "\")\"", "\"(\"", "\"{\"", "\"}\"", "\"$\"", "\"->\"", "\" of \"", "\" in \"", "\"@\"",
    "\"a @{b} c\"", "\"@{f(\")\")}\"", "\":\"", "\" as \"", "\" and \"", "\"..\"", "\") {\"",
];

/// Elements that hold it in their text, their attributes or their holes.
#[rustfmt::skip]
pub(crate) const ELEMENTS: [&str; 7] = [
    "<p>;</p>", "<p>it isn't ) \\{</p>", "<p>a of b in c as d</p>", "<p>'x' or 'y' === 0..3</p>",
    "<p title=\"; ) {\">$a -> b: c</p>", "<A b=@{f(\") {;\")}/>", "<p>@{\" of ) {\"}</p>",
];

pub(crate) fn strings_and_elements() -> impl Iterator<Item = &'static str> {
    STRINGS.into_iter().chain(ELEMENTS)
}

/// The code that the advice `fix` writes, up to its block: `for (T x of l)` of "Write `for (T x of
/// l) { … }` instead."
fn header_in(fix: &str) -> Option<&str> {
    let (_, code) = fix.split_once("rite `")?;
    let ends = [" { … }`", " {`"];
    let end = ends.iter().filter_map(|end| code.find(end)).min()?;
    Some(&code[..end])
}

/// What's wrong with the advice for `input`, if anything: it has another error than one whose advice
/// writes the header `right`. `put` is the text with that in place, which is valid.
#[track_caller]
fn advises_another_header(entry: Entry, input: &str, right: &str, put: &str) -> Option<String> {
    assert_eq!(check(entry, put).diags, [], "{put:?}");
    let found = check(entry, input).diags;
    match &found[..] {
        [error] if header_in(&error.fix) == Some(right) => None,
        _ => Some(format!("{input:?}\n  meant {right}\n  {found:?}")),
    }
}

/// A condition with `X` for a string, what it is in Laros, and its first word.
pub(crate) const CONDITIONS: [(&str, &str, &str); 6] = [
    ("text.includes(X)", "text.includes(X)", "text"),
    ("!text.includes(X)", "!text.includes(X)", "!"),
    ("text == X", "text == X", "text"),
    ("not text.includes(X)", "!text.includes(X)", "not"),
    ("a and text.includes(X)", "a && text.includes(X)", "a"),
    (
        "text.split(X).length > 1 or text == X",
        "text.split(X).length > 1 || text == X",
        "text",
    ),
];

/// A condition with parentheses around its first part alone: that part, the word or sign behind it,
/// the rest, and the whole of it in Laros.
pub(crate) const PARTS: [(&str, &str, &str, &str); 4] = [
    (
        "(a or b)",
        "and",
        "text.includes(X)",
        "(a || b) && text.includes(X)",
    ),
    ("(text.includes(X))", "&&", "b", "(text.includes(X)) && b"),
    (
        "(text == X)",
        "or",
        "text.includes(X)",
        "(text == X) || text.includes(X)",
    ),
    (
        "(text.split(X))",
        ".",
        "length > 1",
        "(text.split(X)).length > 1",
    ),
];

/// A part, what follows it and the rest as they're written, and where what follows starts.
pub(crate) fn put_together(part: &str, next: &str, rest: &str) -> (String, usize) {
    if next == "." {
        (format!("{part}.{rest}"), part.len())
    } else {
        (format!("{part} {next} {rest}"), part.len() + 1)
    }
}

/// The error at `next`, which stands at `start`, behind a part in parentheses.
pub(crate) fn only_a_part(start: usize, next: &str, word: &str, condition: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["{"]),
            found: NoteId::Quoted.with([next]),
            fix: NoteId::WriteInstead.with([format!("{word} ({condition}) {{ … }}")]),
        },
        start..start + next.len(),
        next,
    )
}

/// The words of a condition, and texts with `§` for what stands between one and its block.
const HEADERS: [(&str, Entry, &str); 5] = [
    ("if", Entry::Body, "if § { g() }\ny = 2\n"),
    (
        "if",
        Entry::Body,
        "if (c) { g() } else if § { h() } else { k() }\ny = 2\n",
    ),
    ("if", Entry::Body, "x = if § { 1 } else { 2 }\ny = 2\n"),
    ("while", Entry::Body, "while § { g() }\ny = 2\n"),
    (
        "while",
        Entry::File,
        "function void f() {\n  while § {\n    g()\n  }\n  h()\n}\nnumber n = 1\n",
    ),
];

#[test]
fn a_condition_with_a_string_and_no_parentheses_is_one_error_that_keeps_the_string() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for (written, condition, first) in CONDITIONS {
            for held in strings_and_elements() {
                let condition = condition.replace('X', held);
                let written = written.replace('X', held);
                let right = format!("({condition})");
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    diag(
                        S020 {
                            expected: NoteId::Quoted.with(["("]),
                            found: NoteId::Quoted.with([first]),
                            fix: NoteId::WriteInstead.with([format!("{word} {right} {{ … }}")]),
                        },
                        start..start + written.len(),
                        &written,
                    )
                }));
            }
        }
    }
    assert_none(
        &wrong,
        HEADERS.len() * CONDITIONS.len() * strings_and_elements().count(),
    );
}

#[test]
fn a_condition_with_a_string_and_only_a_part_in_parentheses_keeps_the_string() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for (part, next, rest, condition) in PARTS {
            for held in strings_and_elements() {
                let [part, rest, condition] =
                    [part, rest, condition].map(|text| text.replace('X', held));
                let (written, at) = put_together(&part, next, &rest);
                let right = format!("({condition})");
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    only_a_part(start + at, next, word, &condition)
                }));
            }
        }
    }
    assert_none(
        &wrong,
        HEADERS.len() * PARTS.len() * strings_and_elements().count(),
    );
}

/// "`elif (a)`" gets "`else if (a)`", with the whole condition where a part or none of it has
/// parentheses.
#[test]
fn an_elif_with_a_string_is_one_error_that_keeps_the_string() {
    let chains = [
        "if (c) { g() } § { h() }\ny = 2\n",
        "if (c) {\n  g()\n} § {\n  h()\n} else {\n  k()\n}\ny = 2\n",
    ];
    let whole = CONDITIONS.map(|(written, condition, _)| (written.to_owned(), condition));
    let parts = PARTS.map(|(part, next, rest, condition)| {
        let (written, _) = put_together(part, next, rest);
        (written, condition)
    });
    let rows: Vec<_> = whole.into_iter().chain(parts).collect();
    let mut wrong = Vec::new();
    for text in chains {
        for (written, condition) in &rows {
            for held in strings_and_elements() {
                let written = format!("elif {}", written.replace('X', held));
                let right = format!("else if ({})", condition.replace('X', held));
                wrong.extend(differs((Entry::Body, text), &written, &right, |start| {
                    diag(
                        S159 {
                            word: "elif",
                            fix: NoteId::WriteInstead.with([format!("{right} {{ … }}")]),
                        },
                        start..start + "elif".len(),
                        "elif",
                    )
                }));
            }
        }
    }
    assert_none(
        &wrong,
        chains.len() * rows.len() * strings_and_elements().count(),
    );
}

/// Python's `in` is the test of a list or a text, and the advice has the list's first.
#[test]
fn a_test_with_in_and_a_string_is_one_error_that_keeps_the_string() {
    let mut wrong = Vec::new();
    let rows = [
        ("name in text.split(X)", "text.split(X).has(name)"),
        ("name not in text.split(X)", "!text.split(X).has(name)"),
        (
            "a and name in text.split(X)",
            "a && text.split(X).has(name)",
        ),
        ("name in [X, \"c\"]", "[X, \"c\"].has(name)"),
    ];
    let words = [
        ("if", "", "if"),
        ("while", "", "while"),
        ("elif", "if (c) { g() } ", "else if"),
    ];
    for (word, before, instead) in words {
        for (written, condition) in rows {
            for held in strings_and_elements() {
                let written = written.replace('X', held);
                let right = format!("{instead} ({})", condition.replace('X', held));
                let put = format!("{before}{right} {{ h() }}\ny = 2\n");
                let input = format!("{before}{word} {written} {{ h() }}\ny = 2\n");
                wrong.extend(advises_another_header(Entry::Body, &input, &right, &put));
            }
        }
    }
    assert_none(
        &wrong,
        words.len() * rows.len() * strings_and_elements().count(),
    );
}

/// Python's block is indented below a `:`, and the one in a string starts none.
#[test]
fn a_header_with_a_string_above_an_indented_block_is_one_error_that_keeps_the_string() {
    let mut wrong = Vec::new();
    let rows = [
        ("if text.includes(X)", "if (text.includes(X))"),
        (
            "if (a or b) and text.includes(X)",
            "if ((a || b) && text.includes(X))",
        ),
        ("while not text.includes(X)", "while (!text.includes(X))"),
    ];
    for (header, right) in rows {
        for held in strings_and_elements() {
            let (header, right) = (header.replace('X', held), right.replace('X', held));
            let input = format!("{header}:\n  g(1)\n  h()\ny = 2\n");
            let put = format!("{right} {{\n  g(1)\n  h()\n}}\ny = 2\n");
            wrong.extend(advises_another_header(Entry::Body, &input, &right, &put));
        }
    }
    assert_none(&wrong, rows.len() * strings_and_elements().count());
}
