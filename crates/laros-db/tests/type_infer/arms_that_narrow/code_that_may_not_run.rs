//! "Code that may not run is a branch like that, beside a missing `else`" (Language specification → Expressions → is, rule
//! 3): the right side of `??`, `&&` and `||`, what a `?.` skips, a default, and what's between a component's tags. A
//! `Panel` that's shut never shows it.

use super::how_long_it_lasts::CARD;
use super::{LENGTH, WORK, may_be_null};
use crate::rows_in_a_project::InProject;

#[test]
fn a_test_that_may_not_run_says_nothing_behind_it() {
    let length = "number length = «text.length»";
    WORK.assert_mistakes_both_ways(vec![
        (
            [
                "string shown = words.first ?? match (text) { null => { return }; _ => text }\n§",
                "string shown = words.first ?? if (text == null) { return } else text\n§",
            ],
            length,
            may_be_null(),
        ),
        (
            [
                "boolean both = isOpen && match (text) { null => { return }; _ => text.isEmpty }\n§",
                "boolean both = isOpen || match (text) { null => { return }; _ => text.isEmpty }\n§",
            ],
            length,
            may_be_null(),
        ),
        // What a `?.` skips, in its own step and in a later one.
        (
            [
                "boolean? known = tags?.has(match (text) { null => { return }; _ => text })\n§",
                "boolean? known = tags?.skip(1).has(match (text) { null => { return }; _ => text })\n§",
            ],
            length,
            may_be_null(),
        ),
        // The index of a list and of a map that may be missing.
        (
            [
                "string? tag = tags[match (text) { null => { return }; _ => text.length }]\n§",
                "string? label = labels[match (text) { null => { return }; _ => text }]\n§",
            ],
            length,
            may_be_null(),
        ),
    ]);
    let (length, of_text) = LENGTH;
    WORK.assert_types_both_ways(&[
        // In a statement of its own, it always runs.
        (
            [
                "string own = match (text) { null => { return }; _ => text }\nstring shown = words.first ?? own\n§",
                "string own = if (text == null) { return } else text\nstring shown = words.first ?? own\n§",
            ],
            length,
            of_text,
        ),
        // So does the left side.
        (
            [
                "string shown = (match (text) { null => { return }; _ => words.first }) ?? \"none\"\n§",
                "boolean both = (match (text) { null => { return }; _ => isOpen }) && words.isEmpty\n§",
            ],
            length,
            of_text,
        ),
        // The list is there, and the index stands in front of the `?.`.
        (
            [
                "string? word = words[match (text) { null => { return }; _ => text.length }]\n§",
                "number? size = words[match (text) { null => { return }; _ => text.length }]?.length\n§",
            ],
            length,
            of_text,
        ),
    ]);
}

/// It runs only where nothing is passed.
#[test]
fn a_test_in_a_default_says_nothing_about_the_next_one() {
    WORK.assert_mistakes_both_ways(vec![(
        [
            "function number size(string? word, number a = match (word) { null => panic(\"no word\"); _ => word.length }, number b = §) { return a + b }",
            "function number size(string? word, number a = if (word == null) panic(\"no word\") else word.length, number b = §) { return a + b }",
        ],
        "«word.length»",
        may_be_null(),
    )]);
    WORK.assert_types_both_ways(&[(
        [
            "function number size(string? word, number a = if (word == null) 0 else word.length, number b = match (word) { null => a; _ => § }) { return a + b }",
            "function number size(string? word, number a = if (word == null) 0 else word.length, number b = if (word == null) a else §) { return a + b }",
        ],
        "word.length",
        &["word: string", "word.length: number"],
    )]);
}

#[test]
fn an_assignment_that_may_have_run_ends_what_was_known() {
    let length = "number length = «own.length»";
    WORK.assert_mistakes_both_ways(vec![
        (
            [
                "mut string? own = text\nif (own == null) { return }\nboolean both = isOpen && if (words.isEmpty) { own = null; true } else false\n§",
                "mut string? own = text\nif (own == null) { return }\nboolean both = isOpen || if (words.isEmpty) { own = null; true } else false\n§",
            ],
            length,
            may_be_null(),
        ),
        (
            [
                "mut string? own = text\nif (own == null) { return }\nstring shown = words.first ?? if (isOpen) { own = null; \"a\" } else \"b\"\n§",
                "mut string? own = text\nif (own == null) { return }\nstring shown = words.first ?? match (plan) { Free => { own = null; \"a\" }; Pro | Team => \"b\" }\n§",
            ],
            length,
            may_be_null(),
        ),
        // Beside the test, in the same condition.
        (
            [
                "mut string? own = text\nif (own != null && if (isOpen) { own = null; true } else true) { § }",
                "mut string? own = text\nif (own == null || if (isOpen) { own = null; false } else false) { return }\n§",
            ],
            length,
            may_be_null(),
        ),
    ]);
    let length = "number length = own.length";
    let of_own = &["own: string", "own.length: number"];
    WORK.assert_types_both_ways(&[
        // Nothing is assigned.
        (
            [
                "mut string? own = text\nif (own == null) { return }\nboolean both = isOpen && if (words.isEmpty) { own.isEmpty } else false\n§",
                "mut string? own = text\nif (own == null) { return }\nstring shown = words.first ?? if (isOpen) { own } else \"b\"\n§",
            ],
            length,
            of_own,
        ),
        // The branch that assigns leaves.
        (
            [
                "mut string? own = text\nif (own == null) { return }\nboolean both = isOpen && if (words.isEmpty) { own = null; return } else false\n§",
                "mut string? own = text\nif (own == null) { return }\nstring shown = words.first ?? if (isOpen) { own = null; return } else \"b\"\n§",
            ],
            length,
            of_own,
        ),
    ]);
}

#[test]
fn a_test_between_the_tags_of_a_component_says_nothing_behind_them() {
    let before = format!(
        "import {{ Panel }} from \"./panel.component\"\n{}",
        CARD.before
    );
    let panel = "component Panel(Markup children, Markup? foot, boolean open = false) {\n  <section>@if (open) { children }</section>\n  <footer>@{foot ?? nothing}</footer>\n}\n";
    let card = InProject {
        before: &before,
        beside: &[("ui/panel.component.lr", panel)],
        ..CARD
    };
    card.assert_mistakes_both_ways(vec![
        (
            [
                "<Panel>\n@if (note == null) { notFound }\n<p>@{note.length}</p>\n</Panel>\n<p>§</p>",
                "<Boundary>\n@if (note == null) { notFound }\n<p>@{note.length}</p>\n@catch (err, ctx) { <p>Quote @{ctx.errorId}</p> }\n</Boundary>\n<p>§</p>",
            ],
            "@{«note.length»}",
            may_be_null(),
        ),
        // Behind a part of them.
        (
            [
                "<Panel><slot foot>@if (note == null) { notFound }</slot><p>§</p></Panel>",
                "<Panel><slot foot>@match (note) { null => { notFound }; _ => <p>Seen</p> }</slot><p>§</p></Panel>",
            ],
            "@{«note.length»}",
            may_be_null(),
        ),
    ]);
    card.assert_types_both_ways(&[(
        [
            // In front of the tags, it always runs. An element shows all that's in it.
            "if (note == null) { notFound }\n<Panel><p>@{note.length}</p></Panel>\n<p>§</p>",
            "<section>\n@if (note == null) { notFound }\n<p>@{note.length}</p>\n</section>\n<p>§</p>",
        ],
        "@{note.length}",
        &["note: string", "note.length: number"],
    )]);
}

/// A list may have nothing to go through.
#[test]
fn a_test_in_the_key_of_a_loop_says_nothing_behind_it() {
    CARD.assert_mistakes_both_ways(vec![(
        [
            "for (Visitor one of all; key match (note) { null => panic(\"no note\"); _ => one.id }) { <p>@{one.id}</p> }\n<p>§</p>",
            "for (Visitor one of all; key if (note == null) panic(\"no note\") else one.id) { <p>@{one.id}</p> }\n<p>§</p>",
        ],
        "@{«note.length»}",
        may_be_null(),
    )]);
}
