//! Text after the block of an `@if` that looks like an `else` and is right: a misspelling of `else` with
//! no block after it, and every other word with one. "With anything else after it, it's text", and
//! "Anywhere else in markup, `else` is text" (Language specification → Markup → Modes → Back to code with
//! @, rule 2). So the braces behind such a word are the page's: real ones, or bare ones, which are a
//! mistake of their own (Markup → Text, rule 1).

use laros_syntax::SyntaxKind;

use super::not_text;
use crate::around::assert_none;
use crate::{Entry, assert_parse};

const MISSPELLED: [&str; 8] = [
    "esle", "Else", "ELSE", "elze", "els", "elseif", "elsif", "elif",
];

/// Asserts that each of `words` is text in the `§` of each of `texts`, with the error of the bare braces
/// behind it at the marks, as [`not_text`] says.
#[track_caller]
fn assert_text(texts: &[&str], words: &[&str]) {
    let mut wrong = Vec::new();
    for text in texts {
        for word in words {
            wrong.extend(not_text(text, word));
        }
    }
    assert_none(&wrong, texts.len() * words.len());
}

#[test]
fn a_misspelled_else_with_no_block_after_it_is_text() {
    assert_text(
        &[
            "@if (a) { b } §",
            "@if (a) { b } §\n",
            "<p>@if (a) { b } §</p>\n",
            "@if (a) { b }\n§\n<p>c</p>\n",
            "@if (a) { b } § is a word\n",
            "@if (a) { b } § said «{ this }»\n",
            "@if (a) { b } §, «{ this }»\n",
            "@if (a) { b } § (c)\n",
            "@if (a) { b } § (c) more\n",
            "@if (a) { b } § (c) more «{ this }»\n",
            "@if (a) { b } § if\n",
            "@if (a) { b } § if so «{ this }»\n",
            "@if (a) { b } § if (c)\n",
            "@if (a) { b } § if (c) more\n",
            "@if (a) { b } § <b>c</b> «{ d }»\n",
            "@if (a) { b } § @{c} «{ d }»\n",
            "@if (a) { b } § @if (c) { d }\n",
        ],
        &MISSPELLED,
    );
}

#[test]
fn a_misspelled_else_with_braces_is_text_anywhere_but_straight_after_an_ifs_block() {
    for rest in ["«{ d }»", "«if» (c) { d }", "(c) «{ d }»"] {
        let texts = [
            format!("§ {rest}\n"),
            format!("<p>§ {rest}</p>\n"),
            format!("<p>a</p> § {rest}\n"),
            format!("@if (a) {{ b }} x § {rest}\n"),
            format!("@if (a) {{ b }} <b>x</b> § {rest}\n"),
            format!("@if (a) {{ b }} @{{x}} § {rest}\n"),
            format!("<p>@if (a) {{ b }}</p> § {rest}\n"),
            format!("@if (a) {{ <p>§ {rest}</p> }}\n"),
            format!("@for (Row r of rows; key r.id) {{ b }} § {rest}\n"),
            format!("@match (a) {{ One => {{ b }} }} § {rest}\n"),
        ];
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        assert_text(&texts, &MISSPELLED);
    }
}

/// "Anywhere else in markup, `else` is text", with a condition and a block behind it too.
#[test]
fn an_else_with_a_condition_is_text_anywhere_but_straight_after_an_ifs_block() {
    assert_text(
        &[
            "§ (c) «{ d }»\n",
            "<p>something § (c) «{ d }»</p>\n",
            "@if (a) { b } or § (c) «{ d }»\n",
            "@if (a) { b }, § (c) «{ d }»\n",
            "@if (a) { b } <b>§</b> (c) «{ d }»\n",
            "@if (a) { b } @{\"§\"} (c) «{ d }»\n",
            "<p>@if (a) { b }</p> § (c) «{ d }»\n",
            "@for (Row r of rows; key r.id) { b } § (c) «{ d }»\n",
            "@match (a) { One => { b } } § (c) «{ d }»\n",
            "<p title=\"@if (a) { b; } § (c) { d; }\">e</p>\n",
        ],
        &["else"],
    );
}

#[test]
fn another_word_with_braces_after_it_is_text() {
    let words = [
        "also",
        "Also",
        "less",
        "or",
        "and",
        "then",
        "unless",
        "otherwise",
        "elsewhere",
        "a",
        "Élise",
    ];
    assert_text(
        &[
            "@if (a) { b } § «{ this }»\n",
            "@if (a) { b }\n§\n«{ this }»\n",
            "<p>@if (a) { b } § «{ this }»</p>\n",
            "@if (a) { b } § (c) «{ this }»\n",
            "@if (a) { b } § «if» (c) { this }\n",
        ],
        &words,
    );
}

/// The way the spec gives to show the word right after a block.
#[test]
fn an_inserted_word_shows_it_and_the_braces_after_it_are_text() {
    let mut wrong = Vec::new();
    for word in MISSPELLED {
        let input = format!("@if (a) {{ b }} @{{\"{word}\"}} \\{{ c \\}}\n");
        let checked = crate::check(Entry::Content, &input);
        if !checked.diags.is_empty() || checked.count(SyntaxKind::ELSE_BRANCH) != 0 {
            wrong.push(format!("{input:?}\n  {:?}", checked.diags));
        }
    }
    assert_none(&wrong, MISSPELLED.len());
}

#[test]
fn the_tree_of_words_that_look_like_an_else_has_them_as_text() {
    let checked = assert_parse(
        "correct_words_after_an_if",
        Entry::Content,
        concat!(
            "<p>@if (a) { b } also \\{ this \\}</p>\n",
            "<p>@if (a) { b } Elsie said \\{</p>\n",
            "<p>@if (a) { b } esle</p>\n",
            "<p>@if (a) { b } esle (b) more</p>\n",
            "<p>esle \\{ c \\}</p>\n",
            "<p>@if (a) { b } else { c }</p>\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 1);
}
