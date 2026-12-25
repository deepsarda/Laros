//! A statement as another language writes it, over a value with an element in it: `switch (a(<p>") \{</p>)) {
//! … }`. It's the one error that it is over any other value, and "the advice has the statement's own
//! condition" (Language specification → Statements → Statements of other languages): put in place of what was
//! written, it has no error. A `)`, a `{` or a quote in the element's text is no part of the header.
//!
//! The same words in a call, with no block behind it, are in `calls_that_hold_text.rs`, and strings in the
//! headers of loops in `headers_that_hold_strings.rs`.

use std::ops::Range;

use laros_diagnostics::{
    NoteId,
    messages::{S020, S159},
};

use super::calls_that_hold_text::{TEXTS, places, tree_of, wrong_in};
use crate::around::{assert_none, differs};
use crate::reads_as::shape;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Values that the advice repeats as they're written.
const REPEATED: [&str; 3] = [
    r#""a) { \"b\" {""#,
    r#"<p title="a) {">b</p>"#,
    r#"<p>") \{ "</p>"#,
];

/// Values that the advice doesn't repeat yet: it shows `…` for them, so only the rest of the error counts.
const LEFT_OUT: [&str; 5] = [
    r#"<p title="a @{if ("x) {") { 1 } else { 2 }}">b</p>"#,
    r#"<p>@{"a) {"} b) \{</p>"#,
    r#"[<p>it's) \{</p>]"#,
    r#"{ "a) {": <p>") \{</p> }"#,
    r#"a, "b) {", <i>") \{</i>"#,
];

/// Both, each with whether its advice repeats it.
fn values() -> impl Iterator<Item = (&'static str, bool)> {
    let left_out = LEFT_OUT.map(|value| (value, false));
    REPEATED
        .map(|value| (value, true))
        .into_iter()
        .chain(left_out)
}

/// What Laros has in place of a `catch`.
const RESULT: &str = "match (…) { Ok(value) => …; Err(error) => … }";

/// A statement up to its block, with `§` for the value in it.
struct Header {
    /// The word that's wrong.
    word: &'static str,
    /// What stands behind it, up to the block.
    rest: &'static str,
    block: &'static str,
    /// The statement in Laros, up to its block.
    right: &'static str,
    /// The advice.
    fix: &'static str,
}

const fn header(word: &'static str, [rest, block, right, fix]: [&'static str; 4]) -> Header {
    Header {
        word,
        rest,
        block,
        right,
        fix,
    }
}

#[rustfmt::skip]
const HEADERS: [Header; 10] = [
    header("switch", ["(f(§))", "{ 1 => g() }", "match (f(§))", "Write `match (f(§)) { … }` instead."]),
    header("swich", ["(f(§))", "{ 1 => g() }", "match (f(§))", "Write `match (f(§)) { … }` instead."]),
    header("unless", ["(f(§))", "{ g() }", "if (!f(§))", "Write `if (!f(§)) { … }` instead."]),
    header("unles", ["(f(§))", "{ g() }", "if (!f(§))", "Write `if (!f(§)) { … }` instead."]),
    header("until", ["(f(§))", "{ g() }", "while (!f(§))", "Write `while (!f(§)) { … }` instead."]),
    header("foreach", ["(T t of f(§))", "{ g() }", "for (T t of f(§))", "Write `for (T t of f(§)) { … }` instead."]),
    header("whlie", ["(f(§))", "{ g() }", "while (f(§))", "Did you mean `while`?"]),
    header("iff", ["(f(§))", "{ g() }", "if (f(§))", "Did you mean `if`?"]),
    header("evry", ["(f(§))", "{ g() }", "every (f(§))", "Did you mean `every`?"]),
    header("aftr", ["(f(§))", "{ g() }", "after (f(§))", "Did you mean `after`?"]),
];

/// The error at `word`, which starts at `start`.
fn has_no(start: usize, word: &str, fix: &str) -> Diag {
    diag(S159 { word, fix }, start..start + word.len(), word)
}

/// What's wrong with `written` in the `§` of `place`, if anything, as [`differs`] says it. The advice counts
/// only where it `is_repeated`.
fn wrong_at(
    place: (Entry, &str),
    [written, right]: [&str; 2],
    is_repeated: bool,
    expected: impl Fn(usize) -> Diag,
) -> Option<String> {
    let found = check(place.0, &place.1.replace('§', written)).found;
    differs(place, written, right, |start| {
        let expected = expected(start);
        match &found[..] {
            [found] if !is_repeated => Diag {
                fix: found.fix.clone(),
                ..expected
            },
            _ => expected,
        }
    })
}

/// Texts with `§` for a statement. In the last one, it doesn't start its line, so only a `{` that's on the
/// line of its `)` opens a block.
const STATEMENTS: [(Entry, &str); 4] = [
    (Entry::Body, "§"),
    (Entry::Body, "a = 1\n§\ny = 2\n"),
    (
        Entry::File,
        "function void f() {\n  §\n  g(\"b\")\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
];

#[test]
fn a_statement_of_another_language_is_one_error_whatever_text_its_header_holds() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for header in &HEADERS {
        for (value, is_repeated) in values() {
            let of = |text: &str| text.replace('§', value);
            for (line, places) in [(" ", &STATEMENTS[..]), ("\n", &STATEMENTS[..3])] {
                let written = format!("{} {}{line}{}", header.word, of(header.rest), header.block);
                let right = format!("{}{line}{}", of(header.right), header.block);
                all += places.len();
                for &place in places {
                    wrong.extend(wrong_at(place, [&written, &right], is_repeated, |start| {
                        has_no(start, header.word, &of(header.fix))
                    }));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// It goes on with the `if` above it.
#[test]
fn an_else_if_of_another_language_is_one_error_whatever_text_its_header_holds() {
    let chains = [
        (Entry::Body, "if (z) { g() } § { h() }\ny = 2\n"),
        (
            Entry::Body,
            "if (z) { g() }\n§ { h() } else { k() }\ny = 2\n",
        ),
        (Entry::Body, "x = if (z) { 1 } § { 2 } else { 3 }\ny = 2\n"),
        (
            Entry::Content,
            "@if (z) { <b>g</b> } § { <b>h</b> }<i>c</i>",
        ),
    ];
    let (mut wrong, mut all) = (Vec::new(), 0);
    for word in ["elif", "elsif", "elseif"] {
        for (value, is_repeated) in values() {
            let written = format!("{word} (f({value}))");
            let right = format!("else if (f({value}))");
            for place in chains {
                // In markup, the end of a header isn't found yet behind an element in other brackets.
                if place.0 == Entry::Content && !is_repeated {
                    continue;
                }
                all += 1;
                wrong.extend(wrong_at(place, [&written, &right], is_repeated, |start| {
                    has_no(start, word, &format!("Write `{right} {{ … }}` instead."))
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// A `catch` has no form in Laros, so its advice repeats nothing of it. The statement below it is intact.
#[test]
fn a_catch_is_one_error_whatever_text_its_header_holds() {
    let fix = format!("Write `{RESULT}` instead.");
    for text in TEXTS {
        for line in [" ", "\n"] {
            let input = format!("catch (f({text})){line}{{ g() }}\ny = 2\n");
            let checked = check(Entry::Body, &input);
            assert_eq!(checked.found, [has_no(0, "catch", &fix)], "{input:?}");
            let read = shape(&checked.root());
            let below = " ASSIGN_STMT[PATH_EXPR[y] = LITERAL_EXPR[2]]]";
            assert!(read.ends_with(below), "{input:?}\n{read}");
        }
    }
}

/// "A name that's near none of them is a call with a block": also a word whose own statement has no header.
#[test]
fn a_call_with_a_block_behind_it_is_one_error_that_passes_the_block_along() {
    let words = ["retry", "batch", "zz", "try", "loop", "do", "throw"];
    let mut wrong = Vec::new();
    for word in words {
        for (value, is_repeated) in values() {
            let header = format!("{word}({value}) {{");
            let written = format!("{header} g() }}");
            let right = format!("{word}({value}, () => {{ g() }})");
            for (entry, text) in STATEMENTS {
                let start = text.find('§').expect("a place for the statement");
                let found = check(entry, &text.replace('§', &written)).found;
                let mut expected = diag(
                    S159 {
                        word: format!("{word}(…) {{ … }}"),
                        fix: NoteId::PassTheBlockAsALambda.with([&right]),
                    },
                    start..start + header.len(),
                    &header,
                );
                if let ([found], false) = (&found[..], is_repeated) {
                    expected.fix.clone_from(&found.fix);
                }
                if found != [expected] {
                    wrong.push(format!("{written:?} in {text:?}\n  {found:?}"));
                }
                assert_eq!(check(entry, &text.replace('§', &right)).found, []);
            }
        }
    }
    assert_none(&wrong, words.len() * values().count() * STATEMENTS.len());
}

/// "The parentheses go around the whole condition", and its text holds no block.
#[test]
fn a_header_without_its_parentheses_is_one_error_whatever_text_it_holds() {
    let place = (Entry::Body, "§ { g() }\ny = 2\n");
    let expected = |marked: Range<usize>, text: &str, wanted: &str, found: &str, right: &str| {
        diag(
            S020 {
                expected: NoteId::Quoted.with([wanted]),
                found: NoteId::Quoted.with([found]),
                fix: NoteId::WriteInstead.with([format!("{right} {{ … }}")]),
            },
            marked,
            text,
        )
    };
    let mut wrong = Vec::new();
    for word in ["if", "while"] {
        for (value, is_repeated) in values() {
            let condition = format!("f({value})");
            let written = format!("{word} {condition}");
            let right = format!("{word} ({condition})");
            wrong.extend(wrong_at(place, [&written, &right], is_repeated, |start| {
                let start = start + word.len() + 1;
                let marked = start..start + condition.len();
                expected(marked, &condition, "(", "f", &right)
            }));
            let written = format!("{word} (a) && {condition}");
            let right = format!("{word} ((a) && {condition})");
            wrong.extend(wrong_at(place, [&written, &right], is_repeated, |start| {
                let start = start + word.len() + " (a) ".len();
                expected(start..start + "&&".len(), "&&", "{", "&&", &right)
            }));
        }
    }
    assert_none(&wrong, 2 * values().count() * 2);
}

/// The headers of Laros's own statements, and what's written for a call with a block.
#[test]
fn a_header_of_laros_has_no_error_whatever_text_it_holds() {
    let headers = places(&[
        (Entry::Body, "if (§) { g() }\ny = 2\n"),
        (
            Entry::Body,
            "if (z) { g() } else if (§) { h() } else { k() }\ny = 2\n",
        ),
        (
            Entry::Body,
            "x = if (§) { 1 } else if (§) 2 else 3\ny = 2\n",
        ),
        (Entry::Body, "while (§) { g() }\ny = 2\n"),
        (Entry::Body, "match (§) { 1 => g() }\ny = 2\n"),
        (Entry::Body, "x = match (§) { 1 => 2 }\ny = 2\n"),
        (Entry::Body, "for (T t of §) { g() }\ny = 2\n"),
        (Entry::Body, "every (§) { g() }\ny = 2\n"),
        (Entry::Body, "after (§) { g() }\ny = 2\n"),
        (Entry::Body, "retry(§, () => { g() })\ny = 2\n"),
        (
            Entry::Content,
            "@if (§) { <b>g</b> } else if (§) { <b>h</b> }<i>c</i>",
        ),
        (
            Entry::Content,
            "@for (T t of §; key t.id) { <b>g</b> }<i>c</i>",
        ),
        (Entry::Content, "@match (§) { 1 => <b>g</b> }<i>c</i>"),
    ]);
    let mut wrong = Vec::new();
    for text in TEXTS {
        let value = format!("f({text})");
        wrong.extend(wrong_in(&headers, &value, &tree_of(&value)));
    }
    assert_none(&wrong, TEXTS.len() * headers.len());
}

/// One tree for each way that such a statement is read.
#[test]
fn the_trees_of_statements_of_other_languages_over_elements() {
    let input = concat!(
        "switch (f(<p title=\"a) {\">b</p>)) { 1 => g() }\n",
        "unless (<p>\") \\{ \"</p>) { g() }\n",
        "catch (<p title=\"a @{b(\") {\")}\n@{l}\">\n\") \\{</p>) { g() }\n",
        "retry(<p>\") \\{</p>) { g() }\n",
        "y = 2\n",
    );
    let retry = "retry(<p>\") \\{</p>) {";
    assert_parse(
        "statements_of_other_languages_over_elements",
        Entry::Body,
        input,
        &[
            has_no(
                0,
                "switch",
                "Write `match (f(<p title=\"a) {\">b</p>)) { … }` instead.",
            ),
            has_no(
                at(input, "unless", 0).start,
                "unless",
                "Write `if (!<p>\") \\{ \"</p>) { … }` instead.",
            ),
            has_no(
                at(input, "catch", 0).start,
                "catch",
                &format!("Write `{RESULT}` instead."),
            ),
            diag(
                S159 {
                    word: "retry(…) { … }",
                    fix: NoteId::PassTheBlockAsALambda
                        .with(["retry(<p>\") \\{</p>, () => { g() })"]),
                },
                at(input, retry, 0),
                retry,
            ),
        ],
    );
}
