//! A statement as another language writes it, over a value with an element in it: `switch (a(<p>") \{</p>)) {
//! … }`. It's the one error that it is over any other value (Language specification → Statements → Statements
//! of other languages). A `)`, a `{` or a quote in the element's text is no part of the header.
//!
//! The same words in a call, with no block behind it, are in `calls_that_hold_text.rs`, and strings in the
//! headers of conditions in `headers_that_hold_strings.rs`.

use laros_diagnostics::{
    messages::{S067, S189},
    words::Place,
};

use super::calls_that_hold_text::{TEXTS, places, tree_of, wrong_in};
use super::{partly_in_parentheses, without_parentheses};
use crate::around::{assert_none, differs};
use crate::reads_as::shape;
use crate::{Diag, Entry, assert_parse, at, check, diag, of_misspelled_word, of_word};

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

/// A statement up to its block, with `§` for the value in it.
struct Header {
    /// The word that's wrong.
    word: &'static str,
    /// What stands behind it, up to the block.
    rest: &'static str,
    block: &'static str,
    /// The statement in Laros, up to its block.
    right: &'static str,
    /// The word that it misspells or is, and whether that's Laros's own.
    near: (&'static str, bool),
}

impl Header {
    /// The error at its word, which starts at `start`.
    fn error(&self, start: usize) -> Diag {
        let found = self.word;
        let (near, is_laros) = self.near;
        if is_laros {
            let at = start..start + found.len();
            return diag(S189 { found, near }, at, found).not_safe(near);
        }
        of_misspelled_word(found, near, Place::Statement, start)
    }
}

const fn header(
    word: &'static str,
    near: (&'static str, bool),
    [rest, block, right]: [&'static str; 3],
) -> Header {
    Header {
        word,
        rest,
        block,
        right,
        near,
    }
}

#[rustfmt::skip]
const HEADERS: [Header; 9] = [
    header("switch", ("switch", false), ["(f(§))", "{ 1 => g() }", "match (f(§))"]),
    header("swich", ("switch", false), ["(f(§))", "{ 1 => g() }", "match (f(§))"]),
    header("unless", ("unless", false), ["(f(§))", "{ g() }", "if (!f(§))"]),
    header("unles", ("unless", false), ["(f(§))", "{ g() }", "if (!f(§))"]),
    header("until", ("until", false), ["(f(§))", "{ g() }", "while (!f(§))"]),
    header("whlie", ("while", true), ["(f(§))", "{ g() }", "while (f(§))"]),
    header("iff", ("if", true), ["(f(§))", "{ g() }", "if (f(§))"]),
    header("evry", ("every", true), ["(f(§))", "{ g() }", "every (f(§))"]),
    header("aftr", ("after", true), ["(f(§))", "{ g() }", "after (f(§))"]),
];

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
                        header.error(start)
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
    ];
    let (mut wrong, mut all) = (Vec::new(), 0);
    for word in ["elif", "elsif", "elseif"] {
        for value in VALUES {
            let written = format!("{word} (f({value}))");
            let right = format!("else if (f({value}))");
            for place in chains {
                all += 1;
                wrong.extend(differs(place, &written, &right, |start| {
                    of_word(word, Place::Statement, start..start + word.len())
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// The statement below it is intact.
#[test]
fn a_catch_is_one_error_whatever_text_its_header_holds() {
    for text in TEXTS {
        for line in [" ", "\n"] {
            let input = format!("catch (f({text})){line}{{ g() }}\ny = 2\n");
            let checked = check(Entry::Body, &input);
            assert_eq!(
                checked.found,
                [of_word("catch", Place::Statement, 0..5)],
                "{input:?}"
            );
            let read = shape(&checked.root());
            let below = " ASSIGN_STMT[PATH_EXPR[y] = LITERAL_EXPR[2]]]";
            assert!(read.ends_with(below), "{input:?}\n{read}");
        }
    }
}

/// "A name that's near none of them is a call with a block": also a word whose own statement has no header.
/// Java's `try (…) { … }` has one.
#[test]
fn a_call_with_a_block_behind_it_is_one_error_that_passes_the_block_along() {
    let words = ["retry", "batch", "zz", "loop", "do", "throw"];
    let mut wrong = Vec::new();
    for word in words {
        for value in VALUES {
            let header = format!("{word}({value}) {{");
            let written = format!("{header} g() }}");
            let right = format!("{word}({value}, () => {{ g() }})");
            for (entry, text) in STATEMENTS {
                let start = text.find('§').expect("a place for the statement");
                let found = check(entry, &text.replace('§', &written)).found;
                let brace = start + header.len() - 1;
                let expected = diag(S067::BlockBehindACall {}, brace..brace + 1, "{");
                if found != [expected] {
                    wrong.push(format!("{written:?} in {text:?}\n  {found:?}"));
                }
                assert_eq!(check(entry, &text.replace('§', &right)).found, []);
            }
        }
    }
    assert_none(&wrong, words.len() * VALUES.len() * STATEMENTS.len());
}

/// "The whole header is marked", and its text holds no block.
#[test]
fn a_header_without_its_parentheses_is_one_error_whatever_text_it_holds() {
    let place = (Entry::Body, "§ { g() }\ny = 2\n");
    let mut wrong = Vec::new();
    for word in ["if", "while"] {
        for value in VALUES {
            let right = format!("{word} (c)");
            let condition = format!("f({value})");
            let written = format!("{word} {condition}");
            wrong.extend(differs(place, &written, &right, |start| {
                without_parentheses(start + word.len() + 1, word, &condition)
            }));
            let condition = format!("(a) && {condition}");
            let written = format!("{word} {condition}");
            wrong.extend(differs(place, &written, &right, |start| {
                partly_in_parentheses(start + word.len() + 1, word, &condition)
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
    let word = |word: &str| of_word(word, Place::Statement, at(input, word, 0));
    let brace = at(input, "{</p>) {", 1).end - 1;
    assert_parse(
        "statements_of_other_languages_over_elements",
        Entry::Body,
        input,
        &[
            word("switch"),
            word("unless"),
            word("catch"),
            diag(S067::BlockBehindACall {}, brace..brace + 1, "{"),
        ],
    );
}
