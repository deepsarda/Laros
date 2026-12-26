//! A `match` whose `{` is left out, with its arms and its `}` in place. The `{` is the one thing
//! missing, so it's one error where it goes, and "everything around it" is intact (Compiler → 10.
//! The front end → The parser → Recovery): each arm is in the tree, however many there are, and
//! what stands below the `}` is no part of the `match`.

use laros_syntax::SyntaxKind;

use crate::reads_as::assert_reads_as;
use crate::{Entry, check, diag};
use laros_diagnostics::{NoteId, messages::S020};

/// Arms of code.
const CODE: [&str; 11] = [
    "Pending => \"a\"",
    "Paid(string by) => by",
    "\"b\" => f(id: 1)",
    "3 => { \"k\": 1 }",
    "Failed(App(e)) => e.name",
    "_ => \"c\"",
    "-1 => { save() }",
    "null => n",
    "User u => u.name",
    "A | B => 2",
    "other => other",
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

/// Asserts that `text` with `arms` and no `{` has one error, where the `{` goes, and has the tree it
/// has with the `{`, with all of the arms in it.
#[track_caller]
fn assert_only_the_brace_is_missing(entry: Entry, text: &str, arms: &[&str]) {
    let on_one_line = text.contains("§ }");
    let between = if on_one_line { "; " } else { "\n  " };
    let [without, with] =
        ["", " {"].map(|brace| text.replace('¤', brace).replace('§', &arms.join(between)));
    let end = text.find('¤').expect("a place for the brace");
    let missing = S020::Bracket {
        missing: "{",
        place: NoteId::Here,
    };
    let expected = diag(missing, end..end, "").with_its_edit(entry, &without);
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
    {
        let (entry, texts, arms) = (Entry::Body, &IN_CODE[..], &CODE[..6]);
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
    {
        let (entry, texts, arms) = (Entry::Body, &IN_CODE[..], &CODE[..]);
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
