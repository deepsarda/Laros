//! A statement as another language writes it, over a value with an element in it: `switch (a(<p>") \{</p>)) {
//! … }`. It's the one error that it is over any other value, and "the advice has the statement's own
//! condition" (Language specification → Statements → Statements of other languages): put in place of what was
//! written, it has no error. A `)`, a `{` or a quote in the element's text is no part of the header.
//!
//! The same words in a call, with no block behind it, are in `calls_that_hold_text.rs`, and strings in the
//! headers of loops in `headers_that_hold_strings.rs`.

use std::ops::Range;

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S156, S159},
};

use super::calls_that_hold_text::{TEXTS, places, tree_of, wrong_in};
use super::loops_of_other_languages::no_loop_at_word;
use crate::around::{assert_none, differs};
use crate::reads_as::shape;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What the header holds. Where the text of an element looks like code of another language, it's still what the
/// page says, so the advice repeats it as it's written.
const VALUES: [&str; 13] = [
    r#""a) { \"b\" {""#,
    r#"<p title="a) {">b</p>"#,
    r#"<p>") \{ "</p>"#,
    r#"<p title="@{if ("x) {") 1 else 2}">b</p>"#,
    r#"<p>@{"a) {"} b) \{</p>"#,
    r#"[<p>it's) \{</p>]"#,
    r#"{ "a) {": <p>") \{</p> }"#,
    r#"a, "b) {", <i>") \{</i>"#,
    "<p>say 'x' or 'y'</p>",
    "<p>it isn't 'x', and a === b</p>",
    "<p>a and b, not $c; d->e // f</p>",
    r#"<p title="a and 'b' === c">d</p>"#,
    r#"<p title="@{g("a or 'b'")}">@{"c === d"}</p>"#,
];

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
        for value in VALUES {
            let of = |text: &str| text.replace('§', value);
            for (line, places) in [(" ", &STATEMENTS[..]), ("\n", &STATEMENTS[..3])] {
                let written = format!("{} {}{line}{}", header.word, of(header.rest), header.block);
                let right = format!("{}{line}{}", of(header.right), header.block);
                all += places.len();
                for &place in places {
                    wrong.extend(differs(place, &written, &right, |start| {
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
        for value in VALUES {
            let written = format!("{word} (f({value}))");
            let right = format!("else if (f({value}))");
            for place in chains {
                all += 1;
                wrong.extend(differs(place, &written, &right, |start| {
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
        for value in VALUES {
            let header = format!("{word}({value}) {{");
            let written = format!("{header} g() }}");
            let right = format!("{word}({value}, () => {{ g() }})");
            for (entry, text) in STATEMENTS {
                let start = text.find('§').expect("a place for the statement");
                let found = check(entry, &text.replace('§', &written)).found;
                let expected = diag(
                    S159 {
                        word: format!("{word}(…) {{ … }}"),
                        fix: NoteId::PassTheBlockAsALambda.with([&right]),
                    },
                    start..start + header.len(),
                    &header,
                );
                if found != [expected] {
                    wrong.push(format!("{written:?} in {text:?}\n  {found:?}"));
                }
                assert_eq!(check(entry, &text.replace('§', &right)).found, []);
            }
        }
    }
    assert_none(&wrong, words.len() * VALUES.len() * STATEMENTS.len());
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
        for value in VALUES {
            let condition = format!("f({value})");
            let written = format!("{word} {condition}");
            let right = format!("{word} ({condition})");
            wrong.extend(differs(place, &written, &right, |start| {
                let start = start + word.len() + 1;
                let marked = start..start + condition.len();
                expected(marked, &condition, "(", "f", &right)
            }));
            let written = format!("{word} (a) && {condition}");
            let right = format!("{word} ((a) && {condition})");
            wrong.extend(differs(place, &written, &right, |start| {
                let start = start + word.len() + " (a) ".len();
                expected(start..start + "&&".len(), "&&", "{", "&&", &right)
            }));
        }
    }
    assert_none(&wrong, 2 * VALUES.len() * 2);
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

/// Beside it, the code of the header is written as Laros has it.
#[test]
fn the_advice_writes_the_code_beside_an_element_in_laros_and_the_element_as_it_is() {
    let element = "<p title=\"a and 'b'\">it isn't 'x' or a === b</p>";
    for (written, right) in [
        ("a and §", "a && §"),
        ("§ or b", "§ || b"),
        ("f('x', §)", "f(\"x\", §)"),
        ("a === § && f(§, 'x')", "a == § && f(§, \"x\")"),
    ] {
        let [written, right] = [written, right].map(|text| text.replace('§', element));
        let input = format!("switch ({written}) {{ 1 => g() }}\ny = 2\n");
        let fix = format!("Write `match ({right}) {{ … }}` instead.");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [has_no(0, "switch", &fix)], "{input:?}");
        let input = format!("match ({right}) {{ 1 => g() }}\ny = 2\n");
        assert_eq!(check(Entry::Body, &input).found, [], "{input:?}");
    }
}

/// "What's looped over stays as it's written", and a list of elements tells what its items are. In a header that
/// lacks nothing but the type, the error is at the word in the type's place.
#[test]
fn a_loop_over_a_list_of_elements_has_items_of_markup() {
    let place = (Entry::Body, "for § { g(x) }\ny = 2\n");
    let mut wrong = Vec::new();
    let mut all = 0;
    for value in VALUES.into_iter().filter(|value| value.starts_with("<p")) {
        for list in [format!("[{value}]"), format!("[{value}, <b>c</b>]")] {
            all += 2;
            let right = format!("(Markup x of {list})");
            let header = format!("x in {list}");
            wrong.extend(differs(place, &header, &right, |start| {
                let written = format!("for {header}");
                no_loop_at_word(start, "for", &written, &format!("for {right}"))
            }));
            let header = format!("(const x of {list})");
            wrong.extend(differs(place, &header, &right, |start| {
                let word = start + "(".len();
                diag(
                    S156 {
                        word: "const",
                        fix: NoteId::WriteOneLike
                            .with([Arg::from(NoteId::AType), Arg::from("Markup x")]),
                    },
                    word..word + "const".len(),
                    "const",
                )
            }));
        }
    }
    assert_none(&wrong, all);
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
