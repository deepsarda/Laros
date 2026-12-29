//! An arm that can never match, because the arms above it take every value it would (Language specification →
//! Patterns → Arms).

use super::{In, also_catches, assert_errors, assert_right, never_matches};

#[test]
fn an_arm_below_the_arms_that_take_all_its_values_can_never_match() {
    assert_errors(
        In::Function,
        vec![
            (
                "number x = match (plan) {
                  Free       => 1
                  Pro | Team => 2
                  «Free»       => 3
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (plan) {
                  Free       => 1
                  Pro | Team => 2
                  «_»          => 3
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (plan) {
                  Free         => 1
                  Pro          => 2
                  «Free | Pro» => 3
                  Team         => 4
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (ready) {
                  true  => 1
                  false => 2
                  «_»     => 3
                }",
                vec![never_matches()],
            ),
            // One number may be written in two ways.
            (
                "number x = match (count) {
                  1     => 1
                  2     => 2
                  «1.0»   => 3
                  other => other
                }",
                vec![never_matches()],
            ),
            (
                r#"number x = match (word) {
                  "a"       => 1
                  "b"       => 2
                  «"a"»       => 3
                  _         => 4
                }"#,
                vec![never_matches()],
            ),
            (
                "number x = match (text) {
                  t    => 1
                  «null» => 2
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (text) {
                  null     => 0
                  string t => 1
                  «_»        => 2
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (shape) {
                  Circle(_)  => 1
                  «Circle(1)»  => 2
                  Rect(w, h) => 3
                }",
                vec![never_matches()],
            ),
            // The two forms of a member that is a type mean the same.
            (
                "number x = match (who) {
                  User u  => 1
                  «User(w)» => 2
                  Admin a => 3
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (author) {
                  User u => 1
                  «_»      => 2
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (door) {
                  Open(true, _)  => 1
                  Open(false, _) => 2
                  «Open(_, _)»     => 3
                  Closed         => 4
                }",
                vec![never_matches()],
            ),
        ],
    );
}

#[test]
fn a_catch_all_at_the_top_also_catches_the_cases_that_nobody_names() {
    assert_errors(
        In::Function,
        vec![(
            "number x = match (plan) {
              «_»    => 1
              «Free» => 2
            }",
            vec![also_catches("`Pro` and `Team`", "Pro"), never_matches()],
        )],
    );
}

#[test]
fn one_side_of_a_bar_may_be_taken_already() {
    assert_right(
        In::Function,
        &["number x = match (plan) {
          Free       => 1
          Free | Pro => 2
          Team       => 3
        }"],
    );
}
