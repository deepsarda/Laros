//! `x = iff (a) { 1 } else { 2 }`, `x = mtach (a) { … }`, `x = evry(5s) { … }` and `x = swich (a) {
//! … }`: "a name with parentheses and a block after it is checked the same way, against the words that
//! take both": the misspelled word is the one error, which names the keyword, or is the error of the
//! other language's word (Language specification → Statements → Statements of other languages).
//!
//! The last tests are the other way round: a name of yours that's near a keyword has no error where
//! Laros can read its line.

use laros_diagnostics::words::Place;

use super::misspelled_keywords::{Misspelled, assert_one_error_each, misspelled};
use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_errors, assert_parse, at, check, of_misspelled_word};

/// Texts with `¶` for a value.
const VALUES: [(Entry, &str); 12] = [
    (Entry::Body, "x = ¶\ny = 2\n"),
    (Entry::Body, "number x = ¶\ny = 2\n"),
    (Entry::Body, "x = ¶"),
    (Entry::Body, "f(¶, 1)\ny = 2\n"),
    (Entry::Body, "f(z, a: ¶)\ny = 2\n"),
    (Entry::Body, "x = [1, ¶]\ny = 2\n"),
    (Entry::Body, "x = { \"k\": ¶, \"l\": 1 }\ny = 2\n"),
    (Entry::Body, "x = z ?? ¶\ny = 2\n"),
    (Entry::Body, "l.map((number n) => ¶)\ny = 2\n"),
    (
        Entry::File,
        "function number f() {\n  return ¶\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "component C() {\n  number n = ¶\n  <p>x</p>\n}\nrecord Below { string s }\n",
    ),
    IN_AN_ARM,
];

/// The value of an arm, which may be a statement too.
const IN_AN_ARM: (Entry, &str) = (Entry::Body, "match (z) {\n  1 => ¶\n  _ => 2\n}\ny = 2\n");

/// The error at `word`, which starts at `start`: another language's `switch`, misspelled or not.
fn no_switch(start: usize, word: &str) -> Diag {
    of_misspelled_word(word, "switch", Place::Statement, start)
}

#[test]
fn a_misspelled_if_or_match_in_a_value_is_one_error_that_names_the_keyword() {
    let an_if: Misspelled = (
        "if",
        &["iff", "fi"],
        &[
            "§ (a) { 1 } else { 2 }",
            "§(a) { 1 } else { 2 }",
            "§ (a && b(1)) {\n    1\n  } else {\n    2\n  }",
            "§ (a) { 1 } else if (b) { 2 } else { 3 }",
        ],
    );
    let a_match: Misspelled = (
        "match",
        &["mtach", "macth", "mathc"],
        &[
            "§ (a) { 1 => 2; _ => 3 }",
            "§(a) { 1 => 2; _ => 3 }",
            "§ (a) {\n    B(c) => c\n    _ => 1\n  }",
        ],
    );
    // An `if` in an arm's place is read as a statement.
    let (_, values) = VALUES.split_last().expect("the values");
    assert_one_error_each(&[an_if], values);
    assert_one_error_each(&[a_match], &VALUES);
}

/// A timer gives no value, so there's no right text in its place: what's around it reads as it does
/// around a name.
#[test]
fn a_misspelled_timer_in_a_value_is_one_error_that_names_the_keyword() {
    let words = [
        ("evry", "every"),
        ("evrey", "every"),
        ("aftr", "after"),
        ("atfer", "after"),
    ];
    let blocks = [
        "(5s) { g() }",
        " (5s) { g() }",
        "(5s) {\n    g()\n    h()\n  }",
    ];
    let mut wrong = Vec::new();
    for (entry, text) in VALUES {
        let text = text.replace('¶', "§");
        for (word, keyword) in words {
            for block in blocks {
                let written = format!("{word}{block}");
                wrong.extend(differs((entry, &text), &written, "b", |start| {
                    misspelled(start, word, keyword)
                }));
            }
        }
    }
    assert_none(&wrong, VALUES.len() * words.len() * blocks.len());
}

/// "One mistake is one error, and what the statement holds adds none": so the `case` arms of a
/// `switch` add none, and neither do a `return` or a `break` in them.
#[test]
fn a_switch_in_a_value_is_one_error_at_its_word_whatever_its_block_holds() {
    let words = ["switch", "swich", "swtich", "swithc"];
    let blocks = [
        " (a) { 1 => 2; _ => 3 }",
        "(a) { 1 => 2; _ => 3 }",
        " (a) { case 1: 2; default: 3 }",
        " (a) { case 1: return 2; default: return 3 }",
        " (a) {\n    case 1:\n      g()\n      break\n    case \"b\": { h() }\n    default: i()\n  }",
        " (a) {\n    case 1 -> 2;\n    default -> 3;\n  }",
        " (a) { }",
    ];
    let mut wrong = Vec::new();
    for (entry, text) in VALUES {
        let text = text.replace('¶', "§");
        for word in words {
            for block in blocks {
                let written = format!("{word}{block}");
                wrong.extend(differs((entry, &text), &written, "b", |start| {
                    no_switch(start, word)
                }));
            }
        }
    }
    assert_none(&wrong, VALUES.len() * words.len() * blocks.len());
}

/// The chain goes on after the word, as it does after the `if`.
#[test]
fn a_misspelled_if_after_an_else_is_one_error_that_names_it() {
    let word: Misspelled = (
        "if",
        &["iff", "fi"],
        &["§ (c) { d() }", "§ (c) {\n  d()\n}"],
    );
    assert_one_error_each(
        &[word],
        &[
            (Entry::Body, "if (a) { b() } else ¶\nz = 1\n"),
            (Entry::Body, "if (a) {\n  b()\n}\nelse ¶\nz = 1\n"),
            (Entry::Body, "if (a) { b() } else ¶ else { e() }\nz = 1\n"),
            (
                Entry::Body,
                "if (a) { b() } else ¶ else if (e) { f() } else { g() }\nz = 1\n",
            ),
            (
                Entry::Body,
                "if (a) { b() } else if (e) { f() } else ¶\nz = 1\n",
            ),
            (
                Entry::File,
                "function void f() {\n  if (a) { b() } else ¶\n  g()\n}\nrecord Below { string s }\n",
            ),
        ],
    );
    let value: Misspelled = ("if", &["iff", "fi"], &["§ (c) { 2 }"]);
    assert_one_error_each(
        &[value],
        &[(Entry::Body, "x = if (a) 1 else ¶ else 3\ny = 2\n")],
    );
}

#[test]
fn the_errors_of_misspelled_keywords_in_a_value() {
    let input = concat!(
        "x = iff (a) { 1 } else { 2 }\n",
        "f(mtach (a) { 1 => 2; _ => 3 })\n",
        "y = evry(5s) { g() }\n",
        "z = switch (a) { case 1: 2; default: 3 }\n",
        "if (a) { b() } else iff (c) { d() } else { e() }\n",
        "h()\n",
    );
    let start = |word: &str, nth: usize| at(input, word, nth).start;
    assert_errors(
        Entry::Body,
        input,
        &[
            misspelled(start("iff", 0), "iff", "if"),
            misspelled(start("mtach", 0), "mtach", "match"),
            misspelled(start("evry", 0), "evry", "every"),
            no_switch(start("switch", 0), "switch"),
            misspelled(start("iff", 1), "iff", "if"),
        ],
    );
}

/// Names near to a keyword: misspellings of one that takes parentheses and a block, and words that a
/// program may well call something.
const NAMES: [&str; 16] = [
    "iff", "fi", "evry", "aftr", "swich", "mtach", "whlie", "fro", "untl", "matches", "form",
    "imports", "recorded", "pages", "returned", "effects",
];

/// A word is looked up only where Laros can't read its line with a name there. "A name with parentheses
/// **and a block** after it" is such a place: with no block it's a call, also where the statement around it
/// has a block of its own, or the next one starts below it.
#[test]
fn a_name_like_a_keyword_has_no_error_where_laros_can_read_its_line() {
    let mut wrong = Vec::new();
    let texts = [
        "§(a)\ny = 2\n",
        "§ (a)\ny = 2\n",
        "§(a)\nif (a) { g() }\n",
        "§(a)\n\nevery(5s) { g() }\n",
        "§(a); if (a) { g() }\n",
        "§(a)\nf(() => { g() })\n",
        "x = §(a)\nmatch (x) { 1 => 2; _ => 3 }\n",
        "x = §(a)\nwhile (x) { g() }\n",
        "f(§(a), 1)\ny = 2\n",
        "f(§(a))\nif (a) { g() }\n",
        "if (§(a)) { g() }\n",
        "if (§(a)) { g() } else if (!§(a)) { h() } else { i() }\n",
        "while (§(a) && b) { g() }\n",
        "match (§(a)) { 1 => §(a); _ => 3 }\n",
        "for (string s of §(a)) { g(s) }\n",
        "every(§(a)) { g() }\n",
        "x = if (§(a)) 1 else 2\ny = 2\n",
        "x = if (b) §(a) else 2\ny = 2\n",
        "x = [§(a), §(b)]\ny = 2\n",
        "return §(a)\n",
        "f(() => { §(a) })\ny = 2\n",
        "§(a, () => { g() })\ny = 2\n",
        "mount Post b = §(a) cleanup { g() }\ny = 2\n",
        "§ = b\n",
        "§ += 1\ny = 2\n",
        "§.length\ny = 2\n",
        "§[0] = b\n",
        "§\n{ \"b\": 1 }\n",
        "if (§) { g() }\n",
        "for (Todo t of §) { g(t) }\n",
        "match (a) { § => §; }\n",
    ];
    for text in texts {
        let plain = check(Entry::Body, &text.replace('§', "name"));
        assert_eq!(plain.diags, [], "{text:?}");
        for name in NAMES {
            let read = check(Entry::Body, &text.replace('§', name));
            let tree = without_trivia(&read.root())
                .join("\n")
                .replace(name, "name");
            if !read.diags.is_empty() || tree != without_trivia(&plain.root()).join("\n") {
                wrong.push(format!("{name}: {text:?}\n  {:?}", read.diags));
            }
        }
    }
    assert_none(&wrong, texts.len() * NAMES.len());
}

#[test]
fn a_parameter_and_a_variable_with_a_name_like_a_keyword_have_no_error() {
    assert_parse(
        "parameters_and_variables_named_like_keywords",
        Entry::File,
        concat!(
            "function boolean iff(boolean a) { return a }\n",
            "function number f(boolean iff, number evry, (string) => number swich) {\n",
            "  if (iff) { g(evry) }\n",
            "  boolean fi = iff(evry > 1)\n",
            "  return if (fi) swich(\"a\") else evry\n",
            "}\n",
        ),
        &[],
    );
}
