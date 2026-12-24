//! A `match` whose `{` is left out, with its arms and its `}` in place. The `{` is the one thing
//! missing, so it's one error where it goes, and "everything around it" is intact (Compiler → 10.
//! The front end → The parser → Recovery): each arm is in the tree, however many there are, and
//! what stands below the `}` is no part of the `match`.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::advice::code_in;
use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Arms of code, each with its first token.
const CODE: [(&str, &str); 11] = [
    ("Pending => \"a\"", "Pending"),
    ("Paid(string by) => by", "Paid"),
    ("\"b\" => f(id: 1)", "\""),
    ("3 => { \"k\": 1 }", "3"),
    ("Failed(App(e)) => e.name", "Failed"),
    ("_ => \"c\"", "_"),
    ("-1 => { save() }", "-"),
    ("null => n", "null"),
    ("User u => u.name", "User"),
    ("A | B => 2", "A"),
    ("other => other", "other"),
];

/// Arms of markup, each with its first token.
const MARKUP: [(&str, &str); 6] = [
    ("Pending => <p>a</p>", "Pending"),
    ("Paid(string by) => <b>@{by}: c</b>", "Paid"),
    ("\"b\" => { <i>b</i> }", "\""),
    ("3 => <Card id=\"d\" />", "3"),
    ("User u => u.name", "User"),
    ("_ => <p>c</p>", "_"),
];

/// Texts with `¤` for the `{` with its blank, and `§` for the arms, on lines or on one.
const IN_CODE: [&str; 10] = [
    "x = match (s)¤\n  §\n}\ny = 2\n",
    "string x = match (s)¤\n  §\n}\ny = 2\n",
    "return match (s)¤\n  §\n}\n",
    "x = match (a.b(c: 1))¤\n  §\n}\ny = 2\n",
    "g(1, match (s)¤\n  §\n})\ny = 2\n",
    "x = match (s)¤ § }\ny = 2\n",
    "match (s)¤\n  §\n}\ny = 2\n",
    "g()\nmatch (s)¤\n  §\n}\ng()\n",
    "if (a) {\n  match (s)¤\n    §\n  }\n}\ny = 2\n",
    "match (s)¤ § }\ny = 2\n",
];

const IN_MARKUP: [&str; 4] = [
    "@match (s)¤\n  §\n}\n<i>z</i>\n",
    "<div>\n  @match (s)¤\n    §\n  }\n</div>\n<i>z</i>\n",
    "<p>a @match (s)¤ § } b</p>\n<i>z</i>\n",
    "@if (a) {\n  <p>@match (s)¤\n    §\n  }</p>\n}\n<i>z</i>\n",
];

/// The error at `found`, which starts at `start`, the first token where the `{` goes.
fn no_brace(start: usize, found: &str) -> Diag {
    diag(
        Code::S020,
        start..start + found.len(),
        found,
        &format!("expected `{{`, found `{found}`"),
        "Add `{` here.",
    )
}

/// Asserts that `text` with `arms` and no `{` has one error, at the first arm, and has the tree it
/// has with the `{`, with all of the arms in it. The error's advice, followed, is that text.
#[track_caller]
fn assert_only_the_brace_is_missing(entry: Entry, text: &str, arms: &[(&str, &str)]) {
    let on_one_line = text.contains("§ }");
    let between = if on_one_line { "; " } else { "\n  " };
    let written = arms.iter().map(|(arm, _)| *arm).collect::<Vec<_>>();
    let [without, with] = ["", " {"].map(|brace| {
        text.replace('¤', brace)
            .replace('§', &written.join(between))
    });
    let start = text.replace('¤', "").find('§').expect("a place for arms");
    let expected = no_brace(start, arms[0].1);
    assert_eq!(code_in(&expected.fix), Some("{"));
    assert_reads_as(entry, &without, &with, &[], &[expected]);
    let checked = check(entry, &without);
    assert_eq!(
        checked.count(SyntaxKind::MATCH_ARM),
        arms.len(),
        "{without:?}"
    );
}

#[test]
fn a_match_without_its_brace_is_one_error_and_keeps_one_to_six_arms() {
    for (entry, texts, arms) in [
        (Entry::Body, &IN_CODE[..], &CODE[..6]),
        (Entry::Content, &IN_MARKUP[..], &MARKUP[..]),
    ] {
        for text in texts {
            for count in 1..=arms.len() {
                assert_only_the_brace_is_missing(entry, text, &arms[..count]);
            }
        }
    }
}

/// The first arm is what tells that the `{` is missing, so each kind of pattern stands first once,
/// alone and with the others below it.
#[test]
fn a_match_without_its_brace_is_one_error_whatever_pattern_comes_first() {
    for (entry, texts, arms) in [
        (Entry::Body, &IN_CODE[..], &CODE[..]),
        (Entry::Content, &IN_MARKUP[..], &MARKUP[..]),
    ] {
        for text in texts {
            for first in 0..arms.len() {
                assert_only_the_brace_is_missing(entry, text, &arms[first..=first]);
                let mut turned = arms.to_vec();
                turned.rotate_left(first);
                assert_only_the_brace_is_missing(entry, text, &turned);
            }
        }
    }
}

/// The function's own `}` is still its own, and so is the component's.
#[test]
fn the_tree_of_matches_without_their_brace_keeps_every_arm_and_the_declarations() {
    let input = concat!(
        "function string f(Status s) {\n",
        "  match (s)\n",
        "    Pending => save(id: 1)\n",
        "    _ => { stop() }\n",
        "  }\n",
        "  return match (s)\n",
        "    Pending => \"a\"\n",
        "    Paid(string by) => by\n",
        "    _ => \"c\"\n",
        "  }\n",
        "}\n",
        "component C(Status s) {\n",
        "  <p>@match (s)\n",
        "    Pending => <b>a</b>\n",
        "    _ => <i>c</i>\n",
        "  }</p>\n",
        "}\n",
        "record R { string s }\n",
    );
    let expected = [0, 1, 2].map(|nth| no_brace(at(input, "Pending", nth).start, "Pending"));
    let checked = assert_parse(
        "matches_without_their_opening_brace",
        Entry::File,
        input,
        &expected,
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::MARKUP_MATCH), 1);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 7);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}
