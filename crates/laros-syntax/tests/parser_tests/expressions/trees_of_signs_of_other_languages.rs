//! How the parser goes on behind each word and each sign of another language: as if Laros's own stood there, so that
//! the values beside it, and all that follows, are read as they're meant (`docs/errors.md`, How a message
//! is tested: the complete tree "once for each way the parser recovers"). Each is the one error of its
//! row. Where else they stand is tested in
//! [`operators_of_other_languages_in_every_place`](super::operators_of_other_languages_in_every_place) for the
//! words, and in `laros-db` for the signs.

use laros_diagnostics::words::Place::{
    self, Before, Behind, BehindIs, Between, Call, Lambda, List, Record,
};

use super::operators_of_other_languages_in_every_place::row;
use crate::{Diag, Entry, assert_parse, at, of_word};

/// Asserts the complete tree of `lines`, each with one sign in `«…»`, and that each of these has the error
/// of its row.
#[track_caller]
fn assert_tree(name: &str, entry: Entry, lines: &[(Place, &str, &str)]) {
    let mut input = String::new();
    let mut expected = Vec::new();
    for (place, word, line) in lines {
        let (before, rest) = line.split_once('«').expect("a sign");
        let (sign, after) = rest.split_once('»').expect("its end");
        let start = input.len() + before.len();
        expected.push(row(*place, word, start, sign));
        for part in [before, sign, after, "\n"] {
            input.push_str(part);
        }
    }
    assert_parse(name, entry, &input, &expected);
}

#[test]
fn the_tree_of_signs_between_two_values() {
    assert_tree(
        "signs_of_other_languages_between_two_values",
        Entry::Body,
        &[
            (Between, "=!", "if (a «=!» b) { f() }"),
            (Between, "=!", "if (a && b «=!» c || d) { f() }"),
            (Between, "===", "x = a «===» b + 1"),
            (Between, "!==", "x = a «!==» null && b"),
            (Between, "**", "x = a «**» b * 2"),
            (Between, "&", "x = a «&» b == 0"),
            (Between, "|", "x = a «|» b"),
            (Between, "|", "x = a is Circle «|» Square"),
            (Between, "^", "x = a «^» b + 1"),
            (Between, "<<", "x = a «<<» 1"),
            (Between, ">>", "x = a «>>» b + 1"),
            (Between, ">>>", "x = a «>>>» 1"),
            (Between, "..", "x = [n«..»m]"),
            (Between, "..", "x = n + 1 «..» m - 1"),
            (Between, "..=", "x = n«..=»m"),
            (Between, "..", "x = names[n«..»m]"),
            (Between, "..", "n«..»m"),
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
fn the_tree_of_words_between_two_values() {
    assert_tree(
        "words_of_other_languages_between_two_values",
        Entry::Body,
        &[
            (Between, "and", "if (a == 1 «and» b) { f() }"),
            (Between, "or", "x = a «or» b && c"),
            (Between, "instanceof", "x = a.b «instanceof» C && d"),
            (Between, "<>", "x = a «<>» b + 1"),
            (Between, "?:", "x = a «?:» b"),
            (Between, "in", "x = a «in» b.c || d"),
            (Between, "not in", "x = a «not in» [1, 2]"),
            (Between, "in", "x = a «is in» b"),
            (Between, "as", "x = (a «as» List<B>).c"),
            (Between, "satisfies", "x = a «satisfies» B"),
            (Between, "is not", "x = a «is not» B && c"),
            (Between, "is not", "x = a «is not» null"),
            (Between, "if", "x = a + 1 «if» b else c"),
        ],
    );
}

#[test]
fn the_tree_of_words_before_a_value() {
    assert_tree(
        "words_of_other_languages_before_a_value",
        Entry::Body,
        &[
            (Before, "not", "x = «not» a.b == c"),
            (Before, "typeof", "if («typeof» a.b == \"string\") { f() }"),
            (Before, "new", "x = «new» A(1).b()"),
            (Before, "new Map", "x = «new Map»<string, A>()"),
            (Before, "new Set", "f(«new Set»(a), b)"),
            (Before, "new", "x = «new» List<A> { a, b }"),
            (Before, "async", "f(«async» (A a) => { g(a) })"),
            (Before, "function", "f(«function» (A a) { g(a) }, b)"),
        ],
    );
}

#[test]
fn the_tree_of_values_behind_is() {
    assert_tree(
        "values_behind_is",
        Entry::Body,
        &[
            (BehindIs, "null", "x = a is «null» && b"),
            (BehindIs, "\"…\"", "if (a is «\"b\"») { f() }"),
        ],
    );
}

#[test]
fn the_tree_of_three_dots_before_a_value() {
    assert_tree(
        "three_dots_before_a_value",
        Entry::Body,
        &[
            (List, "...", "x = [«...»a.b, 1]"),
            (Record, "...", "x = A { «...»b, c: 1 }"),
            (Record, "...", "x = { «...»a, \"b\": 1 }"),
            (Call, "...", "f(1, «...»a)"),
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
