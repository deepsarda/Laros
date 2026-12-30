//! "A narrowing holds only while the value can't have changed since the test" (Language specification → Expressions →
//! How long a narrowing lasts), and so does what a test has ruled out.

use laros_diagnostics::messages::{T014, T016, T025};

use super::VISITORS;
use crate::programs::Says;
use crate::rows_in_a_project::InProject;

fn guest_has_no_name(value: &'static str) -> Says {
    T014::FieldNotInEachCase {
        r#type: "Visitor",
        name: "name",
        none: "Guest",
        value,
        case: "User",
    }
    .into()
}

fn no_arm_for_a_guest() -> Says {
    T025::LeftOut {
        cases: "`Guest`",
        example: "Guest(value)",
    }
    .into()
}

/// Rule 1: a parameter, a variable of a loop, and a constant.
#[test]
fn it_lasts_to_the_end_of_the_code_for_a_value_that_never_changes() {
    VISITORS.assert_types(&[(
        "function List<string> work(List<Visitor> all) {\n  mut List<string> names = []\n  for (Visitor who of all) {\n    if (who is Guest) { continue }\n    names.append(who.name)\n  }\n  return names\n}",
        &[
            "[]: List<string>",
            "all: List<Visitor>",
            "who: Visitor",
            "who is Guest: boolean",
            "names: List<string>",
            "who: Visitor",
            "who.name: string",
            "names.append(who.name): void",
            "names: List<string>",
        ],
    )]);
    VISITORS.assert_right(&[
        "function string work() {\n  Visitor? found = find(\"1\")\n  if (found == null || found is Guest) { return \"\" }\n  return found.name\n}",
        // A lambda, which runs later.
        "function List<string> work(Visitor who, List<string> words) {\n  if (who is Guest) { return [] }\n  return words.map((string word) => \"@{word} @{who.name}\")\n}",
        "function List<string> work(List<Visitor> all) { return all.map((Visitor who) => if (who is Guest) \"\" else who.name) }",
        // Behind a branch that goes on, too.
        "function string work(Visitor who, boolean isOpen) {\n  if (who is Guest) { return \"\" }\n  if (isOpen) { log.info(\"seen\", name: who.name) }\n  return who.name\n}",
    ]);
}

/// Rule 2: "a `mut` variable … stays narrowed until the function assigns it again".
#[test]
fn it_ends_where_a_variable_is_assigned() {
    VISITORS.assert_right(&[
        "function string work(Visitor who, Visitor other) {\n  mut Visitor own = who\n  if (own is Guest) { return \"\" }\n  string name = own.name\n  own = other\n  return name\n}",
        // It's assigned only where the code leaves.
        "function string work(Visitor who, Visitor other, boolean isOpen) {\n  mut Visitor own = who\n  if (own is Guest) { return \"\" }\n  if (isOpen) {\n    own = other\n    return own.id\n  }\n  return own.name\n}",
    ]);
    VISITORS.assert_mistakes(vec![
        (
            "function string work(Visitor who, Visitor other) {\n  mut Visitor own = who\n  if (own is Guest) { return \"\" }\n  own = other\n  return «own.name»\n}",
            guest_has_no_name("own"),
            "function string work(Visitor who, Visitor other) {\n  mut Visitor own = who\n  own = other\n  if (own is Guest) { return \"\" }\n  return own.name\n}",
        ),
        (
            "function string work(Visitor who, Visitor other, boolean isOpen) {\n  mut Visitor own = who\n  if (own is Guest) { return \"\" }\n  if (isOpen) { own = other }\n  return «own.name»\n}",
            guest_has_no_name("own"),
            "function string work(Visitor who, Visitor other, boolean isOpen) {\n  mut Visitor own = who\n  if (isOpen) { own = other }\n  if (own is Guest) { return \"\" }\n  return own.name\n}",
        ),
        (
            "function string work(Visitor who, Visitor other) {\n  mut Visitor own = who\n  if (own is Guest) { return \"\" }\n  own = other\n  return «match (own) { User u => u.name; Admin a => a.name }»\n}",
            no_arm_for_a_guest(),
            "function string work(Visitor who, Visitor other) {\n  mut Visitor own = who\n  own = other\n  if (own is Guest) { return \"\" }\n  return match (own) { User u => u.name; Admin a => a.name }\n}",
        ),
    ]);
}

/// "When a loop inside the branch assigns it, the narrowing ends where the loop starts."
#[test]
fn it_ends_where_a_loop_starts_that_assigns_the_variable() {
    let last = |line: &str| {
        format!(
            "function void work(Visitor who, List<Visitor> all) {{\n  mut Visitor own = who\n  if (own is Guest) {{ return }}\n  for (Visitor next of all) {{\n    {line}\n    own = next\n  }}\n}}"
        )
    };
    VISITORS.assert_mistakes(vec![
        (
            &last("log.info(\"seen\", name: «own.name»)"),
            T016::NarrowingEndedByLoop { name: "own" }.into(),
            &last("if (!(own is Guest)) { log.info(\"seen\", name: own.name) }"),
        ),
        (
            &last("string name = «match (own) { User u => u.name; Admin a => a.name }»"),
            no_arm_for_a_guest(),
            &last("string name = match (own) { User u => u.name; Admin a => a.name; Guest g => g.city }"),
        ),
    ]);
}

/// Rule 3: "a value that can change while the page is open is narrowed only in markup and in initializers". A row is what
/// the component shows.
#[test]
fn it_lasts_in_markup_and_not_in_a_handler_for_state() {
    let card = InProject {
        path: "ui/card.component.lr",
        item: "Card",
        before: "\
record User { string name }
record Admin { string name }
record Guest { string city }
union Visitor = type User | type Admin | type Guest
component Card(Visitor first, void greet(string name)) {
  mut Visitor who = first",
        after: "  <button on:click=@{() => who = first}>Again</button>\n}\n",
        ..VISITORS
    };
    card.assert_right(&[
        "if (who is Guest) { <p>@{who.city}</p> } else { <p>@{who.name}</p> }",
        "<p>@if (!(who is Guest)) { <b>@{who.name}</b> }</p>",
        "derived string name = if (who is Guest) who.city else who.name\n  <p>@{name}</p>",
        "if (who is Guest) { <p>@{who.city}</p> } else {\n    match (who) { User u => <p>@{u.name}</p>; Admin a => <b>@{a.name}</b> }\n  }",
    ]);
    let in_a_handler =
        |code: &str| format!("if (!(who is Guest)) {{ <button on:click=@{{{code}}}>Hi</button> }}");
    card.assert_mistakes(vec![
        (
            &in_a_handler("() => greet(«who.name»)"),
            T016::NarrowingEndedByHandler { name: "who" }.into(),
            "match (who) {\n    User(one) => <button on:click=@{() => greet(one.name)}>Hi</button>\n    Admin(one) => <button on:click=@{() => greet(one.name)}>Hi</button>\n    Guest => <p>Hello</p>\n  }",
        ),
        (
            &in_a_handler("() => greet(«match (who) { User u => u.name; Admin a => a.name }»)"),
            no_arm_for_a_guest(),
            &in_a_handler(
                "() => greet(match (who) { User u => u.name; Admin a => a.name; Guest g => g.city })",
            ),
        ),
    ]);
}
