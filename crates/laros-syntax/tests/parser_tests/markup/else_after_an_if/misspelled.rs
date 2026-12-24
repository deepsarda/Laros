//! "A misspelling of `else` there, or another language's word for it, like `esle`, `Else` or `elif`, is
//! an error as well, and is read as the `else`, if a `{` follows it, or an `if (…)` or a `(…)` and then
//! a `{`: "Did you mean `else`?", or with a condition "Write `else if (…) { … }` instead."" (Language
//! specification → Markup → Modes → Back to code with @, rule 2). `elseif`, `elsif` and `elif` with their
//! conditions have a [file of their own](crate::markup::else_if_as_one_word).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Where an `@if` with such a word after it stands.
const PLACES: [&str; 4] = [
    "¤\n<p>y</p>\n",
    "<div>x ¤</div>\n<p>y</p>\n",
    "<ul>\n  ¤\n</ul>\n<p>y</p>\n",
    "@if (z) { <p>¤</p> } else { <p>x</p> }\n<p>y</p>\n",
];

const MISSPELLED: [&str; 14] = [
    "esle", "eles", "els", "elsee", "elze", "Else", "ELSE", "@esle", "@eles", "@els", "@elsee",
    "@elze", "@Else", "@ELSE",
];

const ELSE_IFS: [&str; 6] = ["elseif", "elsif", "elif", "@elseif", "@elsif", "@elif"];

/// The error at `word`, which starts at `start`.
fn no_word(start: usize, word: &str, fix: &str) -> Diag {
    let message = format!("Laros has no `{word}`");
    diag(Code::S159, start..start + word.len(), word, &message, fix)
}

/// Asserts that each of `words` is the one error in the `§` of each of `chains`, wherever the chain
/// stands, that its advice is `fix`, and that everything else reads as it does around `right`.
#[track_caller]
fn assert_read_as(chains: &[&str], words: &[&str], right: &str, fix: &str) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for chain in chains {
            let text = place.replace('¤', chain);
            for word in words {
                wrong.extend(differs((Entry::Content, &text), word, right, |start| {
                    no_word(start, word, fix)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * chains.len() * words.len());
}

/// An `@if` with `§` for an `else` before a block, which is code: a declaration and an `if` in it are
/// no text.
const BEFORE_A_BLOCK: [&str; 8] = [
    "@if (a) { <p>b</p> } § { <p>c</p> }",
    "@if (a) { <p>b</p> }§{ <p>c</p> }",
    "@if (a) { <p>b</p> } §\n{ <p>c</p> }",
    "@if (a) { <p>b</p> }\n§\n\n  {\n  <p>c</p>\n}",
    "@if (a) { <p>b</p> } <!-- x --> § { }",
    "@if (a) { <p>b</p> } § { string s = \"c\"; <p>@{s}</p> }",
    "@if (a) { <p>b</p> } § {\n  if (c) { <p>c</p> } else { <p>d</p> }\n}",
    "@if (a) { <p>b</p> } else if (c) { <p>c</p> } § { <p>d</p> } and text, else too",
];

#[test]
fn a_misspelled_else_before_a_block_is_one_error_and_its_block_is_code() {
    assert_read_as(&BEFORE_A_BLOCK, &MISSPELLED, "else", "Did you mean `else`?");
}

/// It has no condition, so what it's read as is an `else`, and the advice shows where one goes.
#[test]
fn an_else_if_in_one_word_with_no_condition_is_one_error_and_its_block_is_code() {
    assert_read_as(
        &BEFORE_A_BLOCK,
        &ELSE_IFS,
        "else",
        "Write `else if (…) { … }` instead.",
    );
}

#[test]
fn a_misspelled_else_before_an_if_is_one_error_and_the_chain_goes_on() {
    let chains = [
        "@if (a) { <p>b</p> } § if (c) { <p>c</p> }",
        "@if (a) { <p>b</p> }\n§ if (c)\n{\n  <p>c</p>\n}",
        "@if (a) { <p>b</p> } §\nif (c) { <p>c</p> } else { <p>d</p> }",
        "@if (a) { <p>b</p> } § if (c) { <p>c</p> } else if (d) { <p>d</p> } else { <p>e</p> }",
        "@if (a) { <p>b</p> } else if (c) { <p>c</p> } § if (f(d)[0] > 1) { <p>d</p> }",
    ];
    assert_read_as(&chains, &MISSPELLED, "else", "Did you mean `else`?");
}

/// The condition says that an `else if` is meant.
#[test]
fn a_misspelled_else_with_a_condition_is_one_error_that_writes_else_if() {
    let chains = [
        "@if (a) { <p>b</p> } § (c) { <p>c</p> }",
        "@if (a) { <p>b</p> }§(c){ <p>c</p> }",
        "@if (a) { <p>b</p> } § (c)\n{\n  <p>c</p>\n}",
        "@if (a) { <p>b</p> }\n§\n(c) { string s = \"c\"; <p>@{s}</p> }",
        "@if (a) { <p>b</p> } § (c) { <p>c</p> } else if (d) { <p>d</p> } else { <p>e</p> }",
        "@if (a) { <p>b</p> } else if (d) { <p>d</p> } § (c) { <p>c</p> } else { <p>e</p> }",
    ];
    let fix = "Write `else if (c) { … }` instead.";
    assert_read_as(&chains, &MISSPELLED, "else if", fix);
}

/// A misspelling of another language's word is one of `else if` just the same.
#[test]
fn a_misspelled_elseif_with_a_condition_is_one_error_that_writes_else_if() {
    let chains = [
        "@if (a) { <p>b</p> } § (c) { <p>c</p> }",
        "@if (a) { <p>b</p> }\n§ (c)\n{\n  <p>c</p>\n} else { <p>e</p> }",
    ];
    let words = [
        "elseIf", "ElseIf", "ELSEIF", "Elif", "elseifs", "esleif", "elsfi", "@elseIf",
    ];
    let fix = "Write `else if (c) { … }` instead.";
    assert_read_as(&chains, &words, "else if", fix);
}

/// It's "read as the `else`", and "an `else` straight after the block of the chain's last `else` is an
/// error too: it has nothing to continue".
#[test]
fn a_misspelled_else_after_the_last_else_has_nothing_to_continue() {
    for word in ["esle", "els", "elze", "Else"] {
        let input = format!("@if (a) {{ b }} else {{ c }} {word} {{ d }}\n<p>y</p>\n");
        let start = at(&input, &format!("{word} {{ d"), 0).start;
        assert_eq!(
            check(Entry::Content, &input).diags,
            [diag(
                Code::S130,
                start..start + word.len(),
                word,
                "this else follows the last else of its @if, so there's nothing for it to continue",
                "Put its block before the last `else { … }`, or remove it. To show the text \
                 \"else\", write `@{\"else\"}`.",
            )]
        );
    }
}

#[test]
fn each_word_of_a_chain_is_an_error_of_its_own_and_every_branch_stays() {
    let input = concat!(
        "@if (a) {\n",
        "  <p>a</p>\n",
        "} esle if (b) {\n",
        "  <p>b</p>\n",
        "} Else (c) {\n",
        "  <p>c</p>\n",
        "}\n",
        "@elze\n",
        "{\n",
        "  string s = \"d\"\n",
        "  <p>@{s}</p>\n",
        "}\n",
        "<p>@if (e) { f } elif { g }</p>\n",
    );
    let error = |word: &str, fix: &str| no_word(at(input, word, 0).start, word, fix);
    let checked = assert_parse(
        "misspelled_elses_after_an_if",
        Entry::Content,
        input,
        &[
            error("esle", "Did you mean `else`?"),
            error("Else", "Write `else if (c) { … }` instead."),
            error("@elze", "Did you mean `else`?"),
            error("elif", "Write `else if (…) { … }` instead."),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), 4);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 4);
}
