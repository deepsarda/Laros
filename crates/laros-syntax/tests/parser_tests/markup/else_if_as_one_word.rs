//! "`elseif`, `elsif` and `elif` there", straight after the block of an `@if`, "with parentheses and
//! a `{` after them, are an error as well: "Write `else if (…) { … }` instead."" (Language
//! specification → Markup → Back to code with @, rule 2). The chain goes on after one, and anywhere else
//! the word is text.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

const WORDS: [&str; 3] = ["elseif", "elsif", "elif"];

/// The error at `word`, which starts at `start`, before a condition of `c`.
fn no_word(start: usize, word: &str, condition: &str) -> Diag {
    diag(
        Code::S159,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write `else if ({condition}) {{ … }}` instead."),
    )
}

/// An `@if` with `§` for `else if`, whose condition is `c`.
const CHAINS: [&str; 15] = [
    "@if (a) { <p>b</p> } § (c) { <p>d</p> }",
    "@if (a) { <p>b</p> }§ (c) { <p>d</p> }",
    "@if (a) { <p>b</p> } §(c){ <p>d</p> }",
    "@if (a) { <p>b</p> }\n§ (c) { <p>d</p> }",
    "@if (a) { <p>b</p> }\n\n  § (c)\n  {\n    <p>d</p>\n  }",
    "@if (a) { <p>b</p> } <!-- x --> § (c) { <p>d</p> }",
    "@if (a) { <p>b</p> } §\n(c) { <p>d</p> }",
    "@if (a) { <p>b</p> } § (\n  c\n) { <p>d</p> }",
    "@if (a) { <p>b</p> } § (c) { }",
    "@if (a) { <p>b</p> } § (c) { <p>d</p> } else { <p>e</p> }",
    "@if (a) { <p>b</p> } § (c) { <p>d</p> } else if (e) { <p>f</p> } else { <p>g</p> }",
    "@if (a) { <p>b</p> } else if (e) { <p>f</p> } § (c) { <p>d</p> } else { <p>g</p> }",
    "@if (a) { <p>b</p> } § (c) { <p>d</p> } and text, else too",
    // Inside a block the word is a name or a call, and no part of the chain.
    "@if (a) { elseif } § (c) { elif (x) }",
    "@if (a) { if (b) { <p>x</p> } } § (c) { <p>d</p> }",
];

/// Where an `@if` stands.
const PLACES: [&str; 5] = [
    "¤\n<p>y</p>\n",
    "<div>x ¤</div>\n<p>y</p>\n",
    "<ul>\n  ¤\n</ul>\n<p>y</p>\n",
    "<ul>@for (Row r of rows; key r.id) { <li>¤</li> }</ul>\n<p>y</p>\n",
    "@if (z) { <p>¤</p> } else { <p>x</p> }\n<p>y</p>\n",
];

#[test]
fn else_if_as_one_word_is_one_error_at_the_word_and_the_chain_goes_on() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for chain in CHAINS {
            let text = place.replace('¤', chain);
            for word in WORDS {
                wrong.extend(differs((Entry::Content, &text), word, "else if", |start| {
                    no_word(start, word, "c")
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * CHAINS.len() * WORDS.len());
}

/// Each is a mistake of its own, with its own condition in its advice.
#[test]
fn each_of_several_in_a_chain_is_an_error() {
    let input = concat!(
        "@if (a) {\n",
        "  <p>a</p>\n",
        "} elseif (n > 1 && !b) {\n",
        "  <p>b</p>\n",
        "} elif (t.done) {\n",
        "  <p>c</p>\n",
        "} else {\n",
        "  <p>d</p>\n",
        "}\n",
        "<p>y</p>\n",
    );
    assert_parse(
        "else_if_as_one_word",
        Entry::Content,
        input,
        &[
            no_word(at(input, "elseif", 0).start, "elseif", "n > 1 && !b"),
            no_word(at(input, "elif", 0).start, "elif", "t.done"),
        ],
    );
}

/// The words are ones that a page may show, so it's the parentheses, the `{` and the place that make
/// one a mistake.
#[test]
fn the_word_is_text_with_no_block_after_it_and_anywhere_else() {
    let texts = [
        "@if (a) { b } §\n",
        "@if (a) { b } § is a word\n",
        "@if (a) { b } § (c)\n",
        "@if (a) { b } § (c) d\n",
        "@if (a) { b } § { c }\n",
        "@if (a) { b } §s (c) { d }\n",
        "@if (a) { b } an§ (c) { d }\n",
        "@if (a) { b } x § (c) { d }\n",
        "@if (a) { b } <b>x</b> § (c) { d }\n",
        "@if (a) { b } @{\"§\"} (c) { d }\n",
        "§ (c) { d }\n",
        "<p>§ (c) { d }</p>\n",
        "<p>a</p> § (c) { d }\n",
        "@for (Row r of rows; key r.id) { b } § (c) { d }\n",
        "@match (a) { One => { b } } § (c) { d }\n",
    ];
    let mut wrong = Vec::new();
    for text in texts {
        for word in WORDS {
            let any_word = "x".repeat(word.len());
            let written = check(Entry::Content, &text.replace('§', word));
            let meant = check(Entry::Content, &text.replace('§', &any_word));
            assert_eq!(meant.diags, [], "{text:?}");
            let same = without_trivia(&written.root())
                == without_trivia(&meant.root())
                    .iter()
                    .map(|line| line.replace(&any_word, word))
                    .collect::<Vec<_>>();
            if !written.diags.is_empty() || !same {
                wrong.push(format!("{word} in {text:?}\n  {:?}", written.diags));
            }
        }
    }
    assert_none(&wrong, texts.len() * WORDS.len());
}

/// "The same goes for an `else` straight after the block of the chain's last `else`: it has nothing
/// to continue, and is an error too."
#[test]
fn one_after_the_last_else_has_nothing_to_continue() {
    for word in WORDS {
        let input = format!("@if (a) {{ b }} else {{ c }} {word} (d) {{ e }}\n<p>y</p>\n");
        assert_eq!(
            check(Entry::Content, &input).diags,
            [diag(
                Code::S130,
                at(&input, word, 0),
                word,
                "this else follows the last else of its @if, so there's nothing for it to continue",
                "Put its block before the last `else { … }`, or remove it. To show the text \
                 \"else\", write `@{\"else\"}`.",
            )]
        );
    }
}
