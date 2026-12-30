//! "Everything about `is` holds here too: which values narrow, for how long, and that a live value doesn't" (Patterns →
//! Pattern forms, rule 11; Expressions → How long a narrowing lasts).

use laros_diagnostics::messages::{T014, T016, T025};

use crate::rows_in_a_project::InProject;

use super::{WORK, guest_has_no_name};

#[test]
fn a_parameter_stays_narrowed_in_a_lambda_in_the_arm_and_behind_the_match() {
    let types = &[
        "words: List<string>",
        "word: string",
        "who: User",
        "who.phone: string",
        "\"@{word} @{who.phone}\": string",
        "(string word) => \"@{word} @{who.phone}\": (string) => string",
        "words.map((string word) => \"@{word} @{who.phone}\"): List<string>",
    ];
    let code = "List<string> all = words.map((string word) => \"@{word} @{who.phone}\")";
    WORK.assert_types_both_ways(&[
        (
            [
                "match (who) { User => { § }; Admin | Guest => {} }",
                "if (who is User) { § }",
            ],
            code,
            types,
        ),
        (
            [
                "match (who) { User => {}; Admin | Guest => { return } }\n§",
                "if (who is Admin || who is Guest) { return }\n§",
            ],
            code,
            types,
        ),
    ]);
}

/// "A `mut` variable of the current function stays narrowed until the function assigns it again."
#[test]
fn a_variable_stays_narrowed_until_it_is_assigned() {
    let user = [
        "mut Visitor own = who\nmatch (own) { User => { § }; Admin | Guest => {} }",
        "mut Visitor own = who\nif (own is User) { § }",
    ];
    WORK.assert_types_both_ways(&[
        (
            user,
            "greet(own)\nown = other\nstring id = own.id",
            &[
                "own: User",
                "greet(own): void",
                "own: Visitor",
                "other: Visitor",
                "own: Visitor",
                "own.id: string",
            ],
        ),
        // Only a part of the record is assigned, and not the one that was matched.
        (
            [
                "mut Post own = post\nmatch (own.author) { User => { § }; Admin | Guest => {} }",
                "mut Post own = post\nif (own.author is User) { § }",
            ],
            "own.title = \"New\"\ngreet(own.author)",
            &[
                "own: Post",
                "own.title: string",
                "\"New\": string",
                "own: Post",
                "own.author: User",
                "greet(own.author): void",
            ],
        ),
        // It's assigned in an arm that leaves, which the code behind never sees.
        (
            [
                "mut Visitor own = who\nmatch (own) { Guest => {\n  own = other\n  return\n}; User | Admin => {} }\n§",
                "mut Visitor own = who\nif (own is Guest) {\n  own = other\n  return\n}\n§",
            ],
            "string name = own.name",
            &["own: Visitor", "own.name: string"],
        ),
    ]);
    WORK.assert_mistakes_both_ways(vec![
        (
            user,
            "own = other\nstring name = «own.name»",
            guest_has_no_name("own"),
        ),
        (
            user,
            "if (isOpen) { own = other }\nstring name = «own.name»",
            guest_has_no_name("own"),
        ),
        (
            user,
            "for (Visitor next of everyone) {\n  log.info(\"seen\", name: «own.name»)\n  own = next\n}",
            T016::NarrowingEndedByLoop { name: "own" }.into(),
        ),
        // In an arm that goes on.
        (
            [
                "mut Visitor own = who\nif (own is Guest) { return }\nmatch (own) { User => { own = other }; Admin => {} }\n§",
                "mut Visitor own = who\nif (own is Guest) { return }\nif (own is User) { own = other }\n§",
            ],
            "string name = «own.name»",
            guest_has_no_name("own"),
        ),
        // Beside one that leaves.
        (
            [
                "mut Visitor own = who\nmatch (own) { Guest => { return }; User => { own = other }; Admin => {} }\n§",
                "mut Visitor own = who\nif (own is Guest) { return } else if (own is User) { own = other }\n§",
            ],
            "string name = «own.name»",
            guest_has_no_name("own"),
        ),
    ]);
}

/// "It may be assigned before that code runs."
#[test]
fn a_variable_has_its_declared_type_again_in_a_lambda_in_the_arm() {
    WORK.assert_mistakes_both_ways(vec![(
        [
            "mut Visitor own = who\nmatch (own) { User => { § }; Admin | Guest => {} }",
            "mut Visitor own = who\nif (own is User) { § }",
        ],
        "List<string> all = words.map((string word) => «own.name»)",
        T016::NarrowingEndedByHandler { name: "own" }.into(),
    )]);
}

/// A row is what a component shows. `first` is a prop and `who` is state.
pub(super) const CARD: InProject<'static> = InProject {
    path: "ui/card.component.lr",
    item: "Card",
    before: "\
record User { string id; string name }
record Admin { string id; string name }
record Guest { string id; string city }
record Post { string title }
union Visitor = type User | type Admin | type Guest
component Card(Visitor first, List<Visitor> all, Async<List<Post>> posts, void greet(string name)) {
  mut Visitor who = first
  mut string? note = null",
    after: "\
  <button on:click=@{() => {
    who = first
    note = \"Seen\"
  }}>Again</button>
}
",
    beside: &[],
    without_a_type: &[],
};

/// "A value that can change while the page is open is narrowed only in markup and in initializers, which run again when
/// the value changes."
#[test]
fn state_and_a_prop_are_narrowed_in_markup_and_in_initializers() {
    let length = &["note: string", "note.length: number"];
    CARD.assert_types_both_ways(&[
        (
            [
                "match (who) { User => <p>§</p>; Admin | Guest => <p>Hello</p> }",
                "if (who is User) { <p>§</p> } else { <p>Hello</p> }",
            ],
            "@{who.name}",
            &["who: User", "who.name: string"],
        ),
        (
            [
                "<div>@match (first) { Guest => <p>§</p>; User | Admin => <p>Hello</p> }</div>",
                "<div>@if (first is Guest) { <p>§</p> } else { <p>Hello</p> }</div>",
            ],
            "@{first.city}",
            &["first: Guest", "first.city: string"],
        ),
        (
            [
                "match (note) { null => <p>None</p>; _ => <p>§</p> }",
                "if (note == null) { <p>None</p> } else { <p>§</p> }",
            ],
            "@{note.length}",
            length,
        ),
        (
            [
                "derived number length = match (note) { null => 0; _ => § }\n<p>@{length}</p>",
                "derived number length = if (note == null) 0 else §\n<p>@{length}</p>",
            ],
            "note.length",
            length,
        ),
        // Behind an arm that ends the page.
        (
            [
                "match (note) { null => notFound; _ => {} }\n<p>§</p>",
                "if (note == null) { notFound }\n<p>§</p>",
            ],
            "@{note.length}",
            length,
        ),
        // A name that a loop in markup gives.
        (
            [
                "<div>@for (Visitor one of all; key one.id) { match (one) { Guest => <p>§</p>; User | Admin => <p>Hello</p> } }</div>",
                "<div>@for (Visitor one of all; key one.id) { if (one is Guest) { <p>§</p> } else { <p>Hello</p> } }</div>",
            ],
            "@{one.city}",
            &["one: Guest", "one.city: string"],
        ),
    ]);
}

#[test]
fn state_and_a_prop_have_their_whole_type_again_in_code_that_runs_later() {
    let ended = |name| T016::NarrowingEndedByHandler { name }.into();
    let button =
        |value: &str| format!("<button on:click=@{{() => greet(«{value}.name»)}}>Hi</button>");
    CARD.assert_mistakes_both_ways(vec![
        (
            [
                "match (who) { User => §; Admin | Guest => <p>Hello</p> }",
                "if (who is User) { § } else { <p>Hello</p> }",
            ],
            &button("who"),
            ended("who"),
        ),
        (
            [
                "match (first) { User => §; Admin | Guest => <p>Hello</p> }",
                "if (first is User) { § } else { <p>Hello</p> }",
            ],
            &button("first"),
            ended("first"),
        ),
        (
            [
                "function void hello() { match (who) { User => { § }; Admin | Guest => {} } }",
                "function void hello() { if (who is User) { § } }",
            ],
            "greet(«who.name»)",
            ended("who"),
        ),
        (
            [
                "effect {\n  match (who) { Guest => { return }; User | Admin => {} }\n  §\n}",
                "effect {\n  if (who is Guest) { return }\n  §\n}",
            ],
            "greet(«who.name»)",
            ended("who"),
        ),
    ]);
}

/// The name that the arm binds never changes. So it's what `match` is for in a handler, where the matched value isn't
/// narrowed.
#[test]
fn a_name_that_the_arm_gives_the_value_keeps_its_type_in_a_handler() {
    CARD.assert_right(&[
        "match (who) { User u => <button on:click=@{() => greet(u.name)}>Hi</button>; Admin | Guest => <p>Hello</p> }",
        "match (note) { null => <p>None</p>; text => <button on:click=@{() => greet(text)}>Hi</button> }",
        "function void hello() { match (who) { User u => { greet(u.name) }; Admin | Guest => {} } }",
    ]);
}

/// "`is` on a live value is a plain test, and never narrows."
#[test]
fn an_arm_says_nothing_about_a_live_value() {
    let done = [
        "match (posts) { Done => <div>§</div>; Pending | Failed => <p>Wait</p> }",
        "if (posts is Done) { <div>§</div> } else { <p>Wait</p> }",
    ];
    CARD.assert_mistakes_both_ways(vec![
        (
            done,
            "@{«posts.value»}",
            T014::FieldNotOnLive {
                r#type: "Async<List<Post>>",
                name: "value",
            }
            .into(),
        ),
        (
            done,
            "«@match (posts) { Done(list) => <p>@{list.length}</p> }»",
            T025::LeftOut {
                cases: "`Pending` and `Failed`",
                example: "Pending",
            }
            .into(),
        ),
    ]);
    CARD.assert_right(&[
        "match (posts) { Done(list) => <p>@{list.length}</p>; Pending | Failed => <p>Wait</p> }",
    ]);
}
