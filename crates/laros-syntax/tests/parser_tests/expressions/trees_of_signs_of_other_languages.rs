//! How the parser goes on behind each sign of another language: as if Laros's own stood there, so that
//! the values beside it, and all that follows, are read as they're meant (`docs/errors.md`, How a message
//! is tested: the complete tree "once for each way the parser recovers"). Each is the one error of its
//! row. Where else the signs stand, and what a quick fix leaves, is tested in `laros-db`.

use laros_diagnostics::words::Place::{self, Before, Behind, Between, Lambda};

use crate::{Diag, Entry, assert_parse, at, of_word};

/// Asserts the complete tree of `lines`, each with one sign in `«…»`, and that each of these has the error
/// of its row.
#[track_caller]
fn assert_tree(name: &str, entry: Entry, lines: &[(Place, &str, &str)]) {
    let mut input = String::new();
    let mut signs = Vec::new();
    for (place, word, line) in lines {
        let (before, rest) = line.split_once('«').expect("a sign");
        let (sign, after) = rest.split_once('»').expect("its end");
        let start = input.len() + before.len();
        signs.push((*place, *word, start..start + sign.len()));
        for part in [before, sign, after, "\n"] {
            input.push_str(part);
        }
    }
    let expected: Vec<Diag> = signs
        .into_iter()
        .map(|(place, word, at)| of_word(word, place, at))
        .collect();
    assert_parse(name, entry, &input, &expected);
}

#[test]
fn the_tree_of_signs_between_two_values() {
    assert_tree(
        "signs_of_other_languages_between_two_values",
        Entry::Body,
        &[
            (Between, "=!", "if (a «=!» b) { f() }"),
            (Between, "=!", "x = a && b «=!» c || d"),
            (Between, "===", "x = a «===» b + 1"),
            (Between, "!==", "x = a «!==» null && b"),
            (Between, "**", "x = a «**» b * 2"),
            (Between, "&", "x = a «&» b == 0"),
            (Between, "|", "x = a «|» b"),
            (Between, "^", "x = a «^» b + 1"),
            (Between, "<<", "x = a «<<» 1"),
            (Between, ">>", "x = a «>>» b + 1"),
            (Between, ">>>", "x = a «>>>» 1"),
        ],
    );
}

#[test]
fn the_tree_of_signs_before_a_value() {
    assert_tree(
        "signs_of_other_languages_before_a_value",
        Entry::Body,
        &[
            (Before, "~", "x = «~»a + 1"),
            (Before, "&", "f(«&»a.b, c)"),
            (Before, "&mut", "f(«&mut» a, c)"),
        ],
    );
}

#[test]
fn the_tree_of_signs_behind_a_value() {
    assert_tree(
        "signs_of_other_languages_behind_a_value",
        Entry::Body,
        &[
            (Behind, "!", "x = a«!».b + 1"),
            (Behind, "!", "f(a.b«!», c)"),
            (Behind, "!(", "f«!»(a, b: 1).c"),
            (Behind, "![", "x = a«!»[0].b"),
            (Behind, "?.(", "f«?.»(a, b: 1)"),
            (Behind, "?.[", "x = a«?.»[0].b"),
            (Behind, "vec!", "x = «vec!»[1, 2]"),
            (Between, "->", "x = a«->»b.c + 1"),
            (Between, "->", "a«->»f(1)"),
            (Between, "?->", "x = a«?->»b"),
            (Behind, "++", "x = a«++» + 1"),
            (Behind, "--", "x = «--»a * 2"),
        ],
    );
}

#[test]
fn the_tree_of_signs_that_give_a_variable_a_value() {
    assert_tree(
        "signs_of_other_languages_that_give_a_value",
        Entry::Body,
        &[
            (Between, ":=", "a «:=» 1 + b"),
            (Between, "??=", "a «??=» b.c"),
            (Between, "&&=", "a.b «&&=» c || d"),
            (Between, "**=", "a[0] «**=» 2"),
            (Between, ">>=", "a «>>=» 1"),
            (Between, "??=", "return a «??=» f()"),
        ],
    );
}

/// `laros fix` writes the whole statement.
#[test]
fn the_tree_of_counts_on_lines_of_their_own() {
    let input = "a++\n--b.c\nf(() => a++)\n";
    let count = |word: &str, nth: usize| of_word(word, Behind, at(input, word, nth));
    let checked = crate::check(Entry::Body, input);
    let expected = [count("++", 0), count("--", 0), count("++", 1)];
    let without_fix: Vec<Diag> = checked
        .diags
        .iter()
        .map(|error| Diag {
            safe: None,
            over: None,
            ..error.clone()
        })
        .collect();
    assert_eq!(without_fix, expected, "{input:?}");
    crate::assert_snapshot("counts_on_lines_of_their_own", input, &checked);
}

#[test]
fn the_tree_of_lambdas_with_the_arrow_of_java() {
    assert_tree(
        "lambdas_with_the_arrow_of_java",
        Entry::Body,
        &[
            (Lambda, "->", "l.map((number a) «->» a + 1).f()"),
            (Lambda, "->", "f(() «->» { g() }, 1)"),
            (Lambda, "->", "x = (number a, string b) «->» a - 1 > 0"),
        ],
    );
}

/// In a page's code each is the same error, and the text behind it goes on as text.
#[test]
fn the_tree_of_signs_in_the_code_of_a_page() {
    assert_tree(
        "signs_of_other_languages_in_the_code_of_a_page",
        Entry::Content,
        &[
            (Behind, "!", "<p>@{a«!».b}! c++</p>"),
            (Between, "->", "<p>@{a«->»b}->c</p>"),
            (Between, "===", "<p class=\"d @{a «===» b} e\">f =! g</p>"),
            (Lambda, "->", "<b on:click=@{() «->» f(1)}>a := 1</b>"),
            (
                Between,
                "=!",
                "@if (a «=!» b) { <p>c</p> } else { <p>d</p> }",
            ),
            (Behind, "?.[", "<p>@{a«?.»[0]}?.[0]</p>"),
        ],
    );
}
