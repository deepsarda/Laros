//! Behind an `if` or a `match` holds "what holds at the end of every branch (a missing `else` too) that doesn't leave"
//! (Language specification → Expressions → is, rule 3).

use laros_diagnostics::messages::{T014, T016, T025};

use super::how_long_it_lasts::CARD;
use super::{WORK, guest_has_no_name};
use crate::programs::Says;

/// Behind a row that leaves where the `text` is `null`.
const LENGTH: (&str, &[&str]) = (
    "number length = text.length",
    &["text: string", "text.length: number"],
);

/// Behind one that leaves where `who` is a `Guest`.
const NAME: (&str, &[&str]) = (
    "string name = who.name",
    &["who: Visitor", "who.name: string"],
);

fn may_be_null() -> Says {
    T014::NullableReceiver {
        inner: "string",
        name: "length",
    }
    .into()
}

#[test]
fn a_chain_whose_branches_leave_says_what_each_of_its_tests_does() {
    let (length, of_text) = LENGTH;
    let (name, of_who) = NAME;
    WORK.assert_types_both_ways(&[
        (
            [
                "if (isOpen) { return } else if (text == null) { return }\n§",
                "if (isOpen || text == null) { return }\n§",
            ],
            length,
            of_text,
        ),
        (
            [
                "if (isOpen) { return } else if (words.isEmpty) { panic(\"no words\") } else if (text == null) { return }\n§",
                "if (isOpen || words.isEmpty || text == null) { return }\n§",
            ],
            length,
            of_text,
        ),
        (
            [
                "for (Visitor one of everyone) {\n  if (isOpen) { break } else if (one is Guest) { continue }\n  §\n}",
                "for (Visitor one of everyone) {\n  if (isOpen || one is Guest) { continue }\n  §\n}",
            ],
            "string name = one.name",
            &["one: Visitor", "one.name: string"],
        ),
        // Only the last `else` leaves.
        (
            [
                "if (who is User) { log.info(\"a user\") } else if (who is Admin) { log.info(\"an admin\") } else { return }\n§",
                "match (who) { User => { log.info(\"a user\") }; Admin => { log.info(\"an admin\") }; Guest => { return } }\n§",
            ],
            name,
            of_who,
        ),
        // As a value.
        (
            [
                "string shown = if (isOpen) { return } else if (text == null) { return } else \"a\"\n§",
                "string shown = if (isOpen || text == null) { return } else \"a\"\n§",
            ],
            length,
            of_text,
        ),
    ]);
    CARD.assert_types_both_ways(&[(
        [
            "if (all.isEmpty) { notFound } else if (note == null) { notFound }\n<p>§</p>",
            "if (all.isEmpty || note == null) { notFound }\n<p>§</p>",
        ],
        "@{note.length}",
        &["note: string", "note.length: number"],
    )]);
}

#[test]
fn a_test_inside_each_branch_counts_behind_all_of_them() {
    let (length, of_text) = LENGTH;
    let (name, of_who) = NAME;
    WORK.assert_types_both_ways(&[
        (
            [
                "if (isOpen) { if (text == null) { return } } else { if (text == null) { panic(\"no text\") } }\n§",
                "match (plan) { Free => { if (text == null) { return } }; Pro | Team => { if (text == null) { return } } }\n§",
            ],
            length,
            of_text,
        ),
        // It's a `User` behind the one and an `Admin` behind the other.
        (
            [
                "if (isOpen) { if (!(who is User)) { return } } else { if (!(who is Admin)) { return } }\n§",
                "match (plan) { Free => { if (!(who is User)) { return } }; Pro | Team => { if (!(who is Admin)) { return } } }\n§",
            ],
            name,
            of_who,
        ),
        // There's a value already where the first test is false, and behind the second one where it's true.
        (
            [
                "mut string? own = text\nif (own == null) {\n  own = words.first\n  if (own == null) { return }\n}\n§",
                "mut string? own = text\nmatch (own) {\n  null => {\n    own = words.first\n    if (own == null) { return }\n  }\n  _ => {}\n}\n§",
            ],
            "number length = own.length",
            &["own: string", "own.length: number"],
        ),
    ]);
}

#[test]
fn a_branch_that_goes_on_without_the_test_leaves_the_value_as_it_was() {
    let length = "number length = «text.length»";
    WORK.assert_mistakes_both_ways(vec![
        (
            [
                "if (isOpen) { log.info(\"open\") } else if (text == null) { return }\n§",
                "match (plan) { Free => { log.info(\"open\") }; Pro | Team => { if (text == null) { return } } }\n§",
            ],
            length,
            may_be_null(),
        ),
        // The missing `else` is a branch, too.
        (
            [
                "if (isOpen) { return } else if (words.isEmpty) { if (text == null) { return } }\n§",
                "if (words.isEmpty) { if (text == null) { return } }\n§",
            ],
            length,
            may_be_null(),
        ),
        // One of them rules out the `Guest`, and the other one the `User`.
        (
            [
                "if (isOpen) { if (who is Guest) { return } } else { if (who is User) { return } }\n§",
                "match (plan) { Free => { if (who is Guest) { return } }; Pro | Team => { if (who is User) { return } } }\n§",
            ],
            "string name = «who.name»",
            guest_has_no_name("who"),
        ),
    ]);
}

#[test]
fn an_assignment_in_a_branch_that_goes_on_ends_what_the_chain_said() {
    let length = "number length = «own.length»";
    WORK.assert_mistakes_both_ways(vec![
        (
            [
                "mut string? own = text\nif (isOpen) { return } else if (own == null) { return } else { own = words.first }\n§",
                "mut string? own = text\nif (isOpen || own == null) { return }\nown = words.first\n§",
            ],
            length,
            may_be_null(),
        ),
        (
            [
                "mut string? own = text\nif (own == null) { return } else if (isOpen) { own = words.first }\n§",
                "mut string? own = text\nif (own == null) { return }\nif (isOpen) { own = words.first }\n§",
            ],
            length,
            may_be_null(),
        ),
        (
            [
                "mut string? own = text\nif (isOpen) { return } else if (own == null) { return } else { for (string word of words) { own = word } }\n§",
                "mut string? own = text\nif (isOpen || own == null) { return }\nfor (string word of words) { own = word }\n§",
            ],
            length,
            T016::NarrowingEndedByLoop { name: "own" }.into(),
        ),
        // What the field is in was assigned.
        (
            [
                "mut Post own = post\nif (own.author is Guest) { return } else if (isOpen) { own = found ?? post }\n§",
                "mut Post own = post\nif (own.author is Guest) { return }\nif (isOpen) { own = found ?? post }\n§",
            ],
            "string name = «own.author.name»",
            guest_has_no_name("own.author"),
        ),
    ]);
}

#[test]
fn a_match_behind_a_chain_needs_no_arm_for_a_case_that_left() {
    let free_leaves = [
        "if (isOpen) { return } else if (plan is Free) { return }\n§",
        "if (isOpen || plan is Free) { return }\n§",
    ];
    WORK.assert_types_both_ways(&[(
        free_leaves,
        "number seats = match (plan) { Pro(own) => own; Team(own, _) => own }",
        &[
            "plan: Plan",
            "own: number",
            "own: number",
            "match (plan) { Pro(own) => own; Team(own, _) => own }: number",
        ],
    )]);
    WORK.assert_mistakes_both_ways(vec![(
        free_leaves,
        "number seats = match (plan) { «Free» => 0; Pro(own) => own; Team(own, _) => own }",
        T025::NeverMatches {}.into(),
    )]);
}

/// State has its whole type again in a handler, behind a chain as behind one test.
#[test]
fn a_chain_in_a_handler_says_nothing_about_state() {
    CARD.assert_mistakes_both_ways(vec![(
        [
            "function void hello() {\n  if (all.isEmpty) { return } else if (who is Guest) { return }\n  §\n}",
            "function void hello() {\n  if (who is Guest) { return }\n  §\n}",
        ],
        "greet(«who.name»)",
        T016::NarrowingEndedByHandler { name: "who" }.into(),
    )]);
}
