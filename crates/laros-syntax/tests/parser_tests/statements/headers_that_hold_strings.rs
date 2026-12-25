//! The header of a loop or a condition as another language writes it, over a value with a string or an
//! element in it: `for todo in text.split(";") { … }`. The advice is the header in Laros, and "what's looped
//! over stays as it's written" (Language specification → Statements → Statements of other
//! languages). So a `;`, a `)`, a `{` or an ` in ` that's text there is no part of the header: each is
//! one error, and its advice, put in place of what was written, has no error and holds the string or
//! the element byte for byte. The same headers in markup are in `markup/headers_that_hold_strings.rs`.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S159},
};

use super::loops_of_other_languages::{no_loop, no_loop_at_word};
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
pub(crate) fn header_in(fix: &str) -> Option<&str> {
    let (_, code) = fix.split_once("rite `")?;
    let ends = [" { … }`", " {`"];
    let end = ends.iter().filter_map(|end| code.find(end)).min()?;
    Some(&code[..end])
}

/// What's wrong with the advice for `input`, if anything: it has another error than one whose advice
/// writes the header `right`. `put` is the text with that in place, which is valid.
#[track_caller]
pub(crate) fn advises_another_header(
    entry: Entry,
    input: &str,
    right: &str,
    put: &str,
) -> Option<String> {
    assert_eq!(check(entry, put).diags, [], "{put:?}");
    let found = check(entry, input).diags;
    match &found[..] {
        [error] if header_in(&error.fix) == Some(right) => None,
        _ => Some(format!("{input:?}\n  meant {right}\n  {found:?}")),
    }
}

/// Texts with `§` for what stands between a loop's word and its block.
const LOOPS: [(Entry, &str); 3] = [
    (Entry::Body, "for § { g(1) }\ny = 2\n"),
    (
        Entry::Body,
        "if (a) {\n  for § {\n    g(1)\n  }\n}\ny = 2\n",
    ),
    (
        Entry::File,
        "function void f() {\n  for § { g(1) }\n  g(2)\n}\nrecord R { string s }\n",
    ),
];

/// Headers with `X` for a string, and what Laros has in its parentheses. The pieces that a text's
/// `split` gives are strings, whatever the item's name is, and so are those left of them.
const OVER_A_LIST: [(&str, &str); 11] = [
    ("todo in text.split(X)", "string todo of text.split(X)"),
    ("let todo in text.split(X)", "string todo of text.split(X)"),
    (
        "_, todo := range text.split(X)",
        "string todo of text.split(X)",
    ),
    (
        "todo in text.split(X)[1..3]",
        "string todo of text.split(X).skip(1).take(2)",
    ),
    (
        "todo in text.split(X).sorted()",
        "string todo of text.split(X).sorted()",
    ),
    (
        "todo in text.split(X).filter((string t) => f(t))",
        "string todo of text.split(X).filter((string t) => f(t))",
    ),
    (
        "todo in todos.filter((Todo t) => t.has(X))",
        "Todo todo of todos.filter((Todo t) => t.has(X))",
    ),
    (
        "todo in todos[X].split(X)",
        "string todo of todos[X].split(X)",
    ),
    (
        "i in range(len(text.split(X)))",
        "number i of List.range(0, text.split(X).length)",
    ),
    (
        "i in 0..text.split(X).length",
        "number i of List.range(0, text.split(X).length)",
    ),
    (
        "i := range text.split(X)",
        "number i of List.range(0, text.split(X).length)",
    ),
];

#[test]
fn a_loop_over_a_value_with_a_string_is_one_error_that_keeps_the_string() {
    let mut wrong = Vec::new();
    for place in LOOPS {
        for (header, right) in OVER_A_LIST {
            for held in strings_and_elements() {
                let header = header.replace('X', held);
                let right = format!("({})", right.replace('X', held));
                let line = format!("for {right}");
                wrong.extend(differs(place, &header, &right, |start| {
                    no_loop_at_word(start, "for", &format!("for {header}"), &line)
                }));
                let written = format!("for ({header})");
                wrong.extend(differs(place, &format!("({header})"), &right, |start| {
                    no_loop_at_word(start, "for", &written, &line)
                }));
            }
        }
    }
    assert_none(
        &wrong,
        2 * LOOPS.len() * OVER_A_LIST.len() * strings_and_elements().count(),
    );
}

/// The forms that have one of the two: an item alone in parentheses has none around the header, and
/// Java's `:` always has them.
#[test]
fn a_loop_with_its_item_in_parentheses_or_a_colon_keeps_the_string() {
    let mut wrong = Vec::new();
    let rows = [
        ("", "(todo) in text.split(X)", ""),
        ("", "(todo) of text.split(X)", ""),
        ("", "(const todo) of text.split(X)", ""),
        ("", "todo of text.split(X)", ""),
        ("", "const todo of text.split(X)", ""),
        ("(", "String todo : text.split(X)", ")"),
        ("(", "var todo : text.split(X)", ")"),
    ];
    for place in LOOPS {
        for (open, header, close) in rows {
            for held in strings_and_elements() {
                let header = header.replace('X', held);
                let right = format!("(string todo of text.split({held}))");
                let written = format!("{open}{header}{close}");
                wrong.extend(differs(place, &written, &right, |start| {
                    let written = format!("for {written}");
                    no_loop_at_word(start, "for", &written, &format!("for {right}"))
                }));
            }
        }
    }
    assert_none(
        &wrong,
        LOOPS.len() * rows.len() * strings_and_elements().count(),
    );
}

/// Its parts end at a `;`, and the one in a string ends none.
#[test]
fn a_loop_that_counts_up_to_a_value_with_a_string_keeps_the_string() {
    let mut wrong = Vec::new();
    let header = "let i = 0; i < text.split(X).length; i++";
    for (entry, text) in LOOPS {
        for held in strings_and_elements() {
            let header = header.replace('X', held);
            let right = format!("(number i of List.range(0, text.split({held}).length))");
            let line = format!("for {right}");
            wrong.extend(differs(
                (entry, text),
                &format!("({header})"),
                &right,
                |start| {
                    let written = format!("for ({header})");
                    no_loop(start - "for ".len(), &written, "for (…; …; …)", &line)
                },
            ));
            let put = text.replace('§', &right);
            let input = text.replace('§', &header);
            wrong.extend(advises_another_header(entry, &input, &line, &put));
        }
    }
    assert_none(&wrong, 2 * LOOPS.len() * strings_and_elements().count());
}

/// "`foreach (…)`" gets the loop of Laros too, at its word.
#[test]
fn a_foreach_over_a_value_with_a_string_is_one_error_that_keeps_the_string() {
    let mut wrong = Vec::new();
    let headers = [
        "(todo in text.split(X))",
        "(string todo in text.split(X))",
        "(text.split(X) as todo)",
        "(todo) in text.split(X)",
        "todo in text.split(X)",
    ];
    for (entry, text) in LOOPS {
        let text = text.replace("for §", "§");
        for header in headers {
            for held in strings_and_elements() {
                let written = format!("foreach {}", header.replace('X', held));
                let right = format!("for (string todo of text.split({held}))");
                wrong.extend(differs((entry, &text), &written, &right, |start| {
                    diag(
                        S159 {
                            word: "foreach",
                            fix: NoteId::WriteInstead.with([format!("{right} {{ … }}")]),
                        },
                        start..start + "foreach".len(),
                        "foreach",
                    )
                }));
            }
        }
    }
    assert_none(
        &wrong,
        LOOPS.len() * headers.len() * strings_and_elements().count(),
    );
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
        (
            "for todo in text.split(X)",
            "for (string todo of text.split(X))",
        ),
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
