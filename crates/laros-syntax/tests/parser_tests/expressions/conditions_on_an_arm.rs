//! A condition between an arm's pattern and its `=>`, which Rust, Scala and Python have: `number n if
//! (n > 1) => "a"`. "`MatchArm = Pattern "=>" ( Expression | Block | ArmStatement )`" (Language
//! specification → Patterns → Grammar) has none, so it's one error, which tells to put the `if` behind
//! the `=>`. The arm is one all the same, and the arms around it stay.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use super::arms_of_other_languages::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the `if` behind `pattern`, whose arm starts at `start`, with its `condition` in
/// parentheses.
/// The error at the `if` behind `pattern`. What the `if` gives is left out, with the `else` that a value
/// needs: no later arm is tried where the condition fails, so only the reader knows what's given then.
fn no_condition(start: usize, pattern: &str, condition: &str) -> Diag {
    let at = start + pattern.len() + 1;
    diag(
        S020 {
            expected: NoteId::Quoted.with(["=>"]),
            found: NoteId::Quoted.with(["if"]),
            fix: NoteId::WriteTheIfAfterTheArrow.with([format!("{pattern} => if {condition} …")]),
        },
        at..at + "if".len(),
        "if",
    )
}

/// A pattern, the condition as it's written, and the same in parentheses.
const CONDITIONS: [(&str, &str, &str); 10] = [
    ("number n", "(n > 1)", "(n > 1)"),
    ("n", "(n > 1)", "(n > 1)"),
    ("Paid(by)", "(by == a)", "(by == a)"),
    ("User u", "(u.ok && b)", "(u.ok && b)"),
    ("Paid", "(f(a))", "(f(a))"),
    ("_", "(a)", "(a)"),
    ("1 | 2", "(a)", "(a)"),
    ("number n", "n > 1", "(n > 1)"),
    ("Paid(by)", "by == a && b", "(by == a && b)"),
    ("User u", "!u.ok", "(!u.ok)"),
];

/// What the arm holds, and the same with the `if` before it.
const VALUES: [(&str, &str); 5] = [
    ("\"a\"", "\"a\" else \"b\""),
    ("n + 1", "n + 1 else 0"),
    ("save(a: 1)", "save(a: 1) else 0"),
    ("<p>a: b</p>", "<p>a: b</p> else nothing"),
    ("{ save() }", "{ save() } else { b() }"),
];

#[test]
fn a_condition_on_an_arm_is_one_error_that_puts_it_behind_the_arrow() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (pattern, condition, in_parentheses) in CONDITIONS {
            for (value, with_else) in VALUES {
                let written = format!("{pattern} if {condition} => {value}");
                let right = format!("{pattern} => if {in_parentheses} {with_else}");
                wrong.extend(differs(place, &written, &right, |start| {
                    no_condition(start, pattern, in_parentheses)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * CONDITIONS.len() * VALUES.len());
}

/// The arm has its pattern and its value, so the `match` has as many arms as were written.
#[test]
fn an_arm_with_a_condition_is_an_arm_with_its_value() {
    for (entry, text) in PLACES {
        let count = |arm: &str| {
            let checked = check(entry, &text.replace('§', arm));
            [SyntaxKind::MATCH_ARM, SyntaxKind::CALL_EXPR].map(|kind| checked.count(kind))
        };
        assert_eq!(
            count("number n if (n > 1) => save(a: 1)"),
            count("number n => save(a: 1)"),
            "{text:?}"
        );
    }
}

/// Each condition is a mistake of its own, as each arm of another language is.
#[test]
fn the_tree_of_matches_with_conditions_on_their_arms() {
    let input = concat!(
        "x = match (s) {\n",
        "  number n if (n > 1) => \"a\"\n",
        "  number n => \"b\"\n",
        "}\n",
        "match (t) {\n",
        "  Paid(by) if by == a => { g(by) }\n",
        "  Sent(by) if (by != a) => h()\n",
        "  _ => k()\n",
        "}\n",
        "y = 2\n",
    );
    let error = |pattern: &str, condition: &str| {
        let start = at(input, &format!("{pattern} if"), 0).start;
        no_condition(start, pattern, condition)
    };
    let checked = assert_parse(
        "conditions_on_arms",
        Entry::Body,
        input,
        &[
            error("number n", "(n > 1)"),
            error("Paid(by)", "(by == a)"),
            error("Sent(by)", "(by != a)"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 5);
}

/// The `if` where it belongs: behind the `=>`, as a value with its `else`, and as a statement.
#[test]
fn an_if_behind_an_arms_arrow_is_no_error() {
    let input = concat!(
        "x = match (s) {\n",
        "  number n => if (n > 1) \"a\" else \"b\"\n",
        "  _ => \"c\"\n",
        "}\n",
        "match (t) {\n",
        "  Paid(by) => if (by == a) { g(by) }\n",
        "  _ => k()\n",
        "}\n",
    );
    let checked = assert_parse("conditions_behind_arrows", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 4);
}
