//! A name that's declared around its place already can't be taken again (Language specification → Declarations → Scope,
//! rule 3). The clash is the one mistake: behind it, the name means the newer one, so nothing that uses it as that has an
//! error of its own.

use laros_diagnostics::messages::F005;
use laros_diagnostics::{Arg, Message, NoteId};

use crate::lost_parts::{errors_of_all_stages, unmarked};
use crate::programs::{assert_no_row_is_wrong, does_not_fit};

const COMPONENT: &str = "components/card.component.lr";

/// Checks the errors of all stages in programs whose places are marked.
fn assert_errors(rows: Vec<(&str, Vec<Message>)>) {
    assert_errors_in("lib/a.lr", rows);
}

fn assert_errors_in(path: &str, rows: Vec<(&str, Vec<Message>)>) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (marked, messages) in rows {
        let (text, expected) = unmarked(path, marked, &messages);
        let found = errors_of_all_stages(path, &text);
        if found != expected {
            wrong.push(format!("{text}\n  has {found:#?}\n  and not {expected:#?}"));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

fn parameter_of(function: &str, name: &str) -> Message {
    let first = NoteId::TheParameterOf.with([function]);
    F005::AnythingElse { name, first }.into()
}

fn on_line(name: &str, what: NoteId, line: &str) -> Message {
    let first = NoteId::OnLine.with([Arg::from(what), Arg::from(line)]);
    F005::AnythingElse { name, first }.into()
}

#[test]
fn a_use_behind_a_taken_name_means_the_newer_one() {
    assert_errors(vec![
        // A local with the name of a parameter, used many times.
        (
            "function number size(string text) {
  number «text» = 1
  number twice = text * 2
  if (text > 3) { return text - twice }
  return text + 1
}
",
            vec![parameter_of("size", "text")],
        ),
        // A loop variable, a lambda's parameter and a name of a pattern.
        (
            "function void show(string item, List<number> all) {
  for (number «item» of all) { log.info(\"seen\", next: item + 1) }
  string again = item.trim()
}
",
            vec![parameter_of("show", "item")],
        ),
        (
            "function List<number> next(string item, List<number> all) {
  return all.map((number «item») => item + 1)
}
",
            vec![parameter_of("next", "item")],
        ),
        (
            "function number next(string item, number? most) {
  return match (most) {
    null => 0
    «item» => item + 1
  }
}
",
            vec![parameter_of("next", "item")],
        ),
        // A name of the file.
        (
            "record User { string name }
string user = \"Asha\"
function string show(User other) {
  User «user» = other
  return user.name
}
",
            vec![on_line("user", NoteId::TheVariable, "2")],
        ),
        // Out of its block, the name is the older one again.
        (
            "function string show(string text, boolean on) {
  if (on) {
    number «text» = 1
    log.info(\"seen\", next: text + 1)
  }
  return text.trim()
}
",
            vec![parameter_of("show", "text")],
        ),
        // Three deep: each clash is with the first.
        (
            "function string show(number text, boolean on) {
  if (on) {
    string «text» = \"a\"
    if (text == \"a\") {
      boolean «text» = true
      if (text) { return \"yes\" }
    }
    return text.trim()
  }
  return \"@{text * 2}\"
}
",
            vec![parameter_of("show", "text"), parameter_of("show", "text")],
        ),
        // Side by side, two may have one name.
        (
            "function number show(boolean on) {
  if (on) {
    string text = \"a\"
    log.info(\"seen\", next: text.trim())
  }
  number text = 2
  return text * 2
}
",
            vec![],
        ),
    ]);
}

#[test]
fn a_use_in_a_component_means_the_newer_one_too() {
    assert_errors_in(
        COMPONENT,
        vec![
            // A prop, and a use in the markup.
            (
                "record User { string name }
component Card(User user) {
  derived string «user» = user.name
  <p title=@{user.toUpperCase()}>@{user}</p>
}
",
                vec![parameter_of("Card", "user")],
            ),
            // A function of the body.
            (
                "component Card() {
  mut number count = 0
  function void add() {
    number «reset» = 1
    count = count + reset
  }
  function void reset() { count = 0 }
  <button on:click=@{add}>@{count}</button>
  <button on:click=@{reset}>0</button>
}
",
                vec![on_line("reset", NoteId::TheNamedFunction, "7")],
            ),
            // The cleanup of an effect sees what the effect declares.
            (
                "component Card(number room) {
  effect {
    string «room» = \"a\"
    log.info(\"in\", room: room.trim())
  } cleanup {
    log.info(\"out\", room: room.trim())
  }
  <p>@{room + 1}</p>
}
",
                vec![parameter_of("Card", "room")],
            ),
        ],
    );
}

#[test]
fn a_taken_name_in_its_own_first_value_still_means_the_older_one() {
    assert_errors(vec![
        (
            "function number size(string text) {
  number «text» = text.length
  return text + 1
}
",
            vec![parameter_of("size", "text")],
        ),
        (
            "function number size(number count) {
  number «count» = count + 1
  return count
}
",
            vec![parameter_of("size", "count")],
        ),
    ]);
}

/// Another mistake behind it is still found, and says what the newer one is.
#[test]
fn a_mistake_with_the_newer_one_has_its_own_error() {
    assert_errors(vec![(
        "function string size(string text) {
  number «text» = 1
  return «text»
}
",
        vec![
            parameter_of("size", "text"),
            does_not_fit("number", "string"),
        ],
    )]);
}
