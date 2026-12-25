//! A condition with a part in parentheses, or with none, is one error that writes it whole: "the
//! parentheses go around the whole condition" (Language specification → Statements → Statements of other
//! languages). A comment behind it, on one line or several, and a string with a brace in it aren't where
//! its block starts.
//!
//! The last two tests are the other way round: a header with its parentheses has no error, whatever its
//! strings and comments hold, and neither has a call of your own function with another language's word for
//! its name.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S025},
};

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, check, diag};

/// A word whose header has a block after it, and texts with `§` for that header.
const HEADERS: [(&str, Entry, &str); 7] = [
    ("if", Entry::Body, "if §{ g() }\ny = 2\n"),
    (
        "if",
        Entry::Body,
        "if (z) { g() } else if §{ h() } else { k() }\ny = 2\n",
    ),
    ("if", Entry::Body, "x = if §{ 1 } else { 2 }\ny = 2\n"),
    (
        "if",
        Entry::File,
        "component A() {\n  if §{ <p>a</p> }\n  <p>b</p>\n}\nnumber n = 1\n",
    ),
    ("while", Entry::Body, "while §{ g() }\ny = 2\n"),
    (
        "@if",
        Entry::Content,
        "<p>@if §{ <b>x</b> }</p>\n<i>z</i>\n",
    ),
    (
        "@if",
        Entry::Content,
        "<p>@if §{ <b>x</b> } else { <b>y</b> }</p>\n<i>z</i>\n",
    ),
];

/// What stands between the condition and its `{`.
const BEHIND: [&str; 4] = [
    " ",
    " <!-- why --> ",
    " <!-- { --> ",
    " <!-- a\n  b { c } --> ",
];

/// A condition with what follows its first part, whose place is counted from the condition's start.
const CONDITIONS: [(&str, usize, &str); 10] = [
    ("(a) - 1 > b", 4, "-"),
    ("(a) - 1 != \"{b}\"", 4, "-"),
    ("(a || b) && c", 9, "&&"),
    ("(a) == \"@{b}\"", 4, "=="),
    ("(a) - f({ \"a\": 1 }) > b", 4, "-"),
    ("(a) == f(() => { g(b) })", 4, "=="),
    ("(a) == \";\"", 4, "=="),
    ("(a) == \"\"\"\n{b}\n\"\"\"", 4, "=="),
    ("(a) == css\"b { c: d }\"", 4, "=="),
    ("(a || b) && c == \") {\"", 9, "&&"),
];

/// Conditions that start with `a` and have no parentheses.
const PLAIN: [&str; 11] = [
    "a",
    "a > 1",
    "a == \"@{b}\" || c",
    "a != \"{b}\"",
    "a == \"{b}\" || c",
    "a == \";\"",
    "a == \") {\"",
    "a == \"\"\"\n{b}\n\"\"\"",
    "a == css\"b { c: d }\"",
    "a - f({ \"a\": 1 }) > b",
    "a.b(() => { g(b) })",
];

/// The error over `marked`, which starts at `at`: a `wanted` is missing before `found`. Its advice writes
/// the whole condition, with `…` for the lines of a string: the lines of the help are its own.
fn error(at: usize, marked: &str, [wanted, found]: [&str; 2], word: &str, condition: &str) -> Diag {
    let condition = condition.replace("\n{b}\n", "…");
    diag(
        S020 {
            expected: NoteId::Quoted.with([wanted]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::WriteInstead.with([format!("{word} ({condition}) {{ … }}")]),
        },
        at..at + marked.len(),
        marked,
    )
}

#[test]
fn a_condition_partly_in_parentheses_is_one_error_whatever_stands_before_its_block() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for behind in BEHIND {
            for (condition, next, sign) in CONDITIONS {
                let written = format!("{condition}{behind}");
                let right = format!("({condition}){behind}");
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    error(start + next, sign, ["{", sign], word, condition)
                }));
            }
        }
    }
    assert_none(&wrong, HEADERS.len() * BEHIND.len() * CONDITIONS.len());
}

#[test]
fn a_condition_without_parentheses_is_one_error_whatever_stands_before_its_block() {
    let in_code = HEADERS.iter().filter(|(word, ..)| !word.starts_with('@'));
    let mut wrong = Vec::new();
    let mut all = 0;
    for &(word, entry, text) in in_code {
        for behind in BEHIND {
            for condition in PLAIN {
                let written = format!("{condition}{behind}");
                let right = format!("({condition}){behind}");
                all += 1;
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    error(start, condition, ["(", "a"], word, condition)
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// In markup it may be meant as text, so the error quotes it and says how to show it: "`@if x {`: that's
/// a typo, not text, and the error says what was meant" (Markup → Modes → Back to code with @, rule 3).
#[test]
fn an_if_of_markup_without_parentheses_is_one_error_that_quotes_the_whole_condition() {
    let on_its_line = |condition: &&str| !condition.contains(['\n', '(']);
    let conditions: Vec<&str> = PLAIN.into_iter().filter(on_its_line).collect();
    let in_markup = HEADERS.iter().filter(|(word, ..)| word.starts_with('@'));
    let mut wrong = Vec::new();
    let mut all = 0;
    for &(word, entry, text) in in_markup {
        for behind in [" ", " <!-- why --> "] {
            for condition in &conditions {
                all += 1;
                let written = format!("{condition}{behind}");
                let right = format!("({condition}){behind}");
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    let word_at = start - word.len() - 1;
                    diag(
                        S025 {
                            found: format!("@if {condition} {{"),
                            word: "an @if",
                            missing: NoteId::ParensAroundCondition,
                            fix: NoteId::WriteIt.with([format!("@if ({condition}) {{")]),
                            text: "@if",
                            escaped: "\\@if",
                        },
                        word_at..word_at + word.len(),
                        word,
                    )
                }));
            }
        }
    }
    assert_eq!(conditions.len(), 8);
    assert_none(&wrong, all);
}

/// Values with a brace in them, as a header or a call may hold.
const WITH_A_BRACE: [&str; 8] = [
    "\"{b}\"",
    "\"@{b} {\"",
    "\"\"\"\n{b}\n\"\"\"",
    "\"\"\"\n@{b}\n  }\n\"\"\"",
    "f({ \"a\": 1 })",
    "f(() => { g(b) })",
    "Todo { a: 1 }",
    "1 <!-- { a\n{ b -->",
];

#[test]
fn a_header_in_its_parentheses_has_no_error_whatever_it_holds() {
    let headers = [
        (Entry::Body, "if (a != ¤)§{ g() }"),
        (Entry::Body, "if (a - 1 != ¤)§{ g() } else { h() }"),
        (Entry::Body, "if (z) { g() } else if (a != ¤)§{ h() }"),
        (Entry::Body, "x = if (a != ¤)§{ 1 } else { 2 }"),
        (Entry::Body, "x = if (a != ¤)§- 1 else 2"),
        (Entry::Body, "return if (a != ¤)§- 1 else 2"),
        (Entry::Body, "while (a != ¤)§{ g() }"),
        (Entry::Body, "for (T t of f(¤))§{ g(t) }"),
        (Entry::Body, "match (f(¤))§{ 1 => 2; _ => 3 }"),
        (Entry::Body, "after(f(¤))§{ g() }"),
        (Entry::Content, "<p>@if (a != ¤)§{ <b>x</b> }</p>"),
        (
            Entry::Content,
            "<p>@if (z) { <b>x</b> } else if (a != ¤)§{ <b>y</b> }</p>",
        ),
        (
            Entry::Content,
            "<p>@for (T t of f(¤); key t.id)§{ <b>x</b> }</p>",
        ),
        (Entry::Content, "<p>@match (f(¤))§{ _ => <b>x</b> }</p>"),
    ];
    let mut wrong = Vec::new();
    for (entry, header) in headers {
        for behind in BEHIND {
            for value in WITH_A_BRACE {
                let input = header.replace('¤', value).replace('§', behind) + "\n";
                let plain = header.replace('¤', value).replace('§', " ") + "\n";
                let checked = check(entry, &input);
                let same =
                    without_trivia(&checked.root()) == without_trivia(&check(entry, &plain).root());
                if !checked.diags.is_empty() || !same {
                    wrong.push(format!(
                        "{input:?}, same tree: {same}\n  {:?}",
                        checked.diags
                    ));
                }
            }
        }
    }
    assert_none(&wrong, headers.len() * BEHIND.len() * WITH_A_BRACE.len());
}

/// "These words aren't keywords, so a function of yours may have one as its name" (Statements of other
/// languages). What follows the call on its line is no block, though it has a brace.
#[test]
fn a_call_of_your_own_function_with_a_brace_behind_it_has_no_error() {
    let words = [
        "elif", "elsif", "elseif", "switch", "unless", "until", "foreach",
    ];
    let calls = [
        "¤(a) - f(§)",
        "¤(a) == §",
        "¤(a) != § && b",
        "¤(a).b(§)",
        "x = ¤(a) - f(§)",
        "x = ¤(a) == §",
        "return ¤(a) != §",
        "x = if (¤(a)) - 1 != § else 2",
    ];
    let mut wrong = Vec::new();
    for call in calls {
        for value in WITH_A_BRACE {
            let named =
                |name: &str| format!("{}\ny = 2\n", call.replace('¤', name).replace('§', value));
            let meant = check(Entry::Body, &named("other"));
            assert_eq!(meant.diags, [], "{:?}", named("other"));
            for word in words {
                let input = named(word);
                let checked = check(Entry::Body, &input);
                let tree: Vec<String> = without_trivia(&checked.root())
                    .into_iter()
                    .map(|line| line.replace(&format!("\"{word}\""), "\"other\""))
                    .collect();
                let same = tree == without_trivia(&meant.root());
                if !checked.diags.is_empty() || !same {
                    wrong.push(format!(
                        "{input:?}, same tree: {same}\n  {:?}",
                        checked.diags
                    ));
                }
            }
        }
    }
    assert_none(&wrong, calls.len() * WITH_A_BRACE.len() * words.len());
}
