//! Each place a declaration can stand in: a file's top level, after an attribute, an `export` or an
//! `expose`, a body, a store, an `impl` and an `interface`.

use super::{WORDS, no_words};
use crate::around::{assert_none, differs};
use crate::{EXPORTS, Entry};

/// Texts with `§` for the words before the function `g`.
const FUNCTIONS: [(Entry, &str); 19] = [
    (Entry::File, "§ function void g() { a() }\nnumber n = 1\n"),
    (Entry::File, "@public\n§ function void g() { a() }\n"),
    (Entry::File, "@public § function void g() { a() }\n"),
    (
        Entry::File,
        "export § function void g() { a() }\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "@public @fresh(10m)\nexpose § function void g() { a() }\nnumber n = 1\n",
    ),
    (Entry::Body, "a()\n§ function void g() { a() }\nb()\n"),
    (Entry::Body, "§ function void g() { a() }"),
    (
        Entry::Body,
        "a()\n@allow(\"x\") § function void g() { a() }\nb()\n",
    ),
    (
        Entry::Body,
        "if (a) {\n  § function void g() { a() }\n  g()\n}\nb()\n",
    ),
    (
        Entry::Body,
        "l.forEach((number n) => {\n  § function void g() { a() }\n  g()\n})\nb()\n",
    ),
    (
        Entry::File,
        "function void f() {\n  § function void g() { a() }\n  g()\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "component C() {\n  § function void g() { a() }\n  <p on:click=@{g}>x</p>\n}\n",
    ),
    (
        Entry::File,
        "page P() {\n  <p>x</p>\n  § function void g() { a() }\n}\n",
    ),
    (
        Entry::File,
        "impl R {\n  § function void g() { a() }\n  function void h() { a() }\n}\n",
    ),
    (
        Entry::File,
        "impl N for R {\n  function void h() { a() }\n  § function void g() { a() }\n}\n",
    ),
    (
        Entry::File,
        "impl R {\n  @allow(\"x\") § function void g() { a() }\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "interface N {\n  § function void g()\n  function void h()\n}\n",
    ),
    (
        Entry::File,
        "interface N { function void h(); § function void g() }\nnumber n = 1\n",
    ),
    (Entry::Body, "test()\n§ function void g() { a() }; b()\n"),
];

#[test]
fn words_before_a_function_are_one_error_wherever_a_function_stands() {
    let mut wrong = Vec::new();
    for text in FUNCTIONS {
        for words in WORDS {
            wrong.extend(differs(text, words, "", |start| {
                no_words(start, words, "function void g()")
            }));
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * WORDS.len());
}

#[test]
fn words_before_a_function_of_a_store_are_one_error() {
    let mut wrong = Vec::new();
    let stores = [
        "store S {\n  § function void g() { a() }\n  mut number n = 1\n}\n",
        "store S {\n  mut number n = 1\n  § function void g() { n = 2 }\n}\nnumber m = 1\n",
        "store S { mut number n = 1; § function void g() { n = 2 } }\n",
        "store S {\n  @allow(\"x\")\n  § function void g() { a() }\n}\n",
    ];
    for text in stores {
        for words in WORDS {
            wrong.extend(differs((Entry::File, text), words, "", |start| {
                no_words(start, words, "function void g()")
            }));
        }
    }
    assert_none(&wrong, stores.len() * WORDS.len());
}

/// Texts with `§` for the words before a declaration that only a file's top level holds.
const OTHERS: [(&str, &str); 6] = [
    ("@allow(\"x\")\n§ store S { mut number n = 1 }\n", "store S"),
    (
        "@maxAge(30d) § session Data\nnumber n = 1\n",
        "session Data",
    ),
    (
        "@public\n@fresh(10m)\n§ cookie string theme\nnumber n = 1\n",
        "cookie string theme",
    ),
    (
        "export § union Shape = Circle | Square\nnumber n = 1\n",
        "union Shape",
    ),
    ("export § component C() { <p>a</p> }\n", "component C"),
    (
        "@allow(\"x\")\nexport § component C() { <p>a</p> }\nnumber n = 1\n",
        "component C",
    ),
];

#[test]
fn words_after_an_attribute_or_an_export_are_one_error_and_both_stay_the_declarations() {
    let mut wrong = Vec::new();
    for (text, like) in OTHERS {
        for words in WORDS {
            wrong.extend(differs((Entry::File, text), words, "", |start| {
                no_words(start, words, like)
            }));
        }
    }
    assert_none(&wrong, OTHERS.len() * WORDS.len());
}

/// The words stand before the `export` too, which the advice keeps where the file takes one.
#[test]
fn words_before_an_export_are_one_error_whose_advice_has_the_export_that_the_file_takes() {
    let mut wrong = Vec::new();
    let exported = [
        (
            "§ export function void g() { a() }\nnumber n = 1\n",
            "export function void g()",
        ),
        (
            "§ expose function void g() { a() }\nnumber n = 1\n",
            "expose function void g()",
        ),
        (
            "@public\n§ expose function string g() { return \"a\" }\n",
            "expose function string g()",
        ),
        (
            "number n = 1\n§ export record R { string s }\n",
            "export record R",
        ),
    ];
    for (text, like) in exported {
        for words in WORDS {
            for (entry, export) in EXPORTS {
                let like = like.replace("export ", export);
                wrong.extend(differs((entry, text), words, "", |start| {
                    no_words(start, words, &like)
                }));
            }
        }
    }
    assert_none(&wrong, exported.len() * WORDS.len() * EXPORTS.len());
}
