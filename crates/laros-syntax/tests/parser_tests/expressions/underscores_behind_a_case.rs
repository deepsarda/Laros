//! `User _ => …`, as C# takes a value that it doesn't need. "When you don't need the value, it's `User(_)`. `User _` is
//! an error that says so, since a `_` is no name" (Language specification → Patterns → Pattern forms, rule 6). The
//! quick fix writes the parentheses, and the parser goes on as if they were there.

use laros_diagnostics::messages::{S013, S020};
use laros_syntax::SyntaxKind;

use super::arms_of_other_languages::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag, place_behind};

/// Each pattern, with its case in front of the `_`.
const PATTERNS: [(&str, &str); 5] = [
    ("User _", "User"),
    ("Free | User _", "User"),
    ("User _ | Free", "User"),
    ("Ok(User _)", "User"),
    ("Shape.Circle _", "Shape.Circle"),
];

/// The error at the `_` behind `case`, which stands in `pattern`, and `pattern` starts at `start`. Its quick fix takes
/// the blank away too.
fn no_parentheses(start: usize, pattern: &str, case: &str) -> Diag {
    let blank = start + at(pattern, " _", 0).start;
    diag(S013::BehindACase { case }, blank + 1..blank + 2, "_").safe_over(blank..blank + 2, "(_)")
}

#[test]
fn an_underscore_behind_a_case_is_one_error_and_gets_its_parentheses() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (pattern, case) in PATTERNS {
            let written = format!("{pattern} => 1");
            // What the quick fix leaves in place of it, which has no error.
            let right = written.replace(" _", "(_)");
            wrong.extend(differs(place, &written, &right, |start| {
                no_parentheses(start, pattern, case)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * PATTERNS.len());
}

#[test]
fn the_tree_of_an_underscore_behind_a_case_has_it_in_the_case() {
    let input = "x = match (who) {\n  User _ => 1\n  Admin a => 2\n}\ny = 2\n";
    let error = no_parentheses(at(input, "User _", 0).start, "User _", "User");
    assert_parse("underscore_behind_a_case", Entry::Body, input, &[error]);
}

/// The `_` on the line below starts the next arm. What's wrong is that the first one has no arrow yet.
#[test]
fn an_underscore_below_a_case_is_an_arm_of_its_own() {
    let input = "x = match (who) {\n  User\n  _ => 2\n}\ny = 2\n";
    let end = at(input, "User", 0).end;
    let place = place_behind(input, end);
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, [diag(S020::Arrow { place }, end..end, "")]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
    assert_eq!(checked.count(SyntaxKind::WILDCARD_PAT), 1);
}
