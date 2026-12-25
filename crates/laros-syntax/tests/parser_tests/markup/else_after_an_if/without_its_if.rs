//! An `else if` of markup without its `if`: `@if (a) { … } else (b) { … }`. The word `else` straight after
//! the block of an `@if` is always code, and what goes on from it is a block or an `if` (Language
//! specification → Markup → Modes → Back to code with @, rule 2). Parentheses with a block behind them
//! are a condition, and the block is its own.

use laros_diagnostics::{NoteId, messages::S025};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The one error of `word (written) {`, at the `word` that starts at `start`: `else`, or `@else`.
/// `condition` is what the advice writes between the parentheses, and `more` what it says behind that.
fn no_if(start: usize, word: &str, written: &str, condition: &str, more: &str) -> Diag {
    let shown = if word == "else" {
        "@{\"else\"}"
    } else {
        "\\@else"
    };
    diag(
        S025 {
            found: format!("{word} ({written})"),
            word: format!("an {word} if"),
            missing: NoteId::ItsIf,
            fix: format!("Write `else if ({condition}) {{ … }}`.{more}"),
            text: word,
            escaped: shown,
        },
        start..start + word.len(),
        word,
    )
}

/// Where an `@if` with such an `else` stands.
const PLACES: [&str; 4] = [
    "¤\n<p>y</p>\n",
    "<div>x ¤</div>\n<p>y</p>\n",
    "<ul>\n  ¤\n</ul>\n<p>y</p>\n",
    "@if (z) { <p>¤</p> } else { <p>x</p> }\n<p>y</p>\n",
];

/// An `@if` with `§` for the `else` and its parentheses. A declaration and an `if` in its block are
/// code.
const CHAINS: [&str; 8] = [
    "@if (a) { <p>b</p> } § { <p>c</p> }",
    "@if (a) { <p>b</p> }§{ <p>c</p> }",
    "@if (a) { <p>b</p> }\n§\n{\n  <p>c</p>\n}",
    "@if (a) { <p>b</p> } <!-- x --> § { }",
    "@if (a) { <p>b</p> } § { string s = \"c\"; <p>@{s}</p> }",
    "@if (a) { <p>b</p> } § { if (c) { <p>c</p> } } and text, else too",
    "@if (a) { <p>b</p> } § { <p>c</p> } else if (d) { <p>d</p> } else { <p>e</p> }",
    "@if (a) { <p>b</p> } else if (d) { <p>d</p> } § { <p>c</p> } else { <p>e</p> }",
];

/// Asserts that `word` with each of `conditions` is the one error in each chain, wherever that stands.
#[track_caller]
fn assert_one_error(word: &str, conditions: &[(&str, &str, &str)]) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for chain in CHAINS {
            let text = place.replace('¤', chain);
            for (condition, in_laros, more) in conditions {
                let written = format!("{word} ({condition})");
                let right = format!("else if ({in_laros})");
                wrong.extend(differs(
                    (Entry::Content, &text),
                    &written,
                    &right,
                    |start| no_if(start, word, condition, in_laros, more),
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * CHAINS.len() * conditions.len());
}

const CONDITIONS: [(&str, &str, &str); 6] = [
    ("b", "b", ""),
    ("!b", "!b", ""),
    ("b.c == 1", "b.c == 1", ""),
    ("f(b)[0] > 1 && !c", "f(b)[0] > 1 && !c", ""),
    ("(b || c) && d", "(b || c) && d", ""),
    ("l.has(\"b\")", "l.has(\"b\")", ""),
];

#[test]
fn an_else_with_a_condition_and_a_block_is_one_error_and_the_block_is_an_else_ifs() {
    assert_one_error("else", &CONDITIONS);
}

/// The advice writes no `@` either, so it's one error with the `@` too.
#[test]
fn an_at_else_with_a_condition_and_a_block_is_one_error() {
    assert_one_error("@else", &CONDITIONS);
}

#[test]
fn a_condition_with_another_languages_operator_is_written_in_laros_and_adds_no_error() {
    let conditions = [
        ("b and c", "b && c", ""),
        ("b or c", "b || c", ""),
        ("not b", "!b", ""),
        ("(b or c) and d", "(b || c) && d", ""),
        ("b === 1", "b == 1", ""),
        ("b !== 1 && c", "b != 1 && c", ""),
        ("b instanceof C", "b is C", ""),
        ("b is not null", "b != null", ""),
        ("b is C | D", "b is C || b is D", ""),
        ("b in l", "l.has(b)", " In a text, write l.includes(b)."),
        (
            "b not in l",
            "!l.has(b)",
            " In a text, write !l.includes(b).",
        ),
    ];
    assert_one_error("else", &conditions);
}

#[test]
fn each_else_of_a_chain_without_its_if_is_an_error_of_its_own() {
    let input = concat!(
        "@if (a) {\n",
        "  <p>a</p>\n",
        "} else (b and c) {\n",
        "  <p>b</p>\n",
        "} else (d) {\n",
        "  <p>d</p>\n",
        "} else {\n",
        "  <p>e</p>\n",
        "}\n",
        "<p>f</p>\n",
    );
    let first = at(input, "else", 0).start;
    let second = at(input, "else", 1).start;
    let checked = assert_parse(
        "elses_of_markup_without_their_if",
        Entry::Content,
        input,
        &[
            no_if(first, "else", "b and c", "b && c", ""),
            no_if(second, "else", "d", "d", ""),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), 3);
}
