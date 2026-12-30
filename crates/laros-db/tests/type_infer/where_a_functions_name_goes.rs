//! Two kinds of functions that can't go everywhere: the one that an action or a form runs, which "nothing else may
//! call" (Language specification → Expressions → Calls, rule 7), and an exposed one, which is no value (Declarations →
//! Functions, rule 6).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T036;

use crate::rows_in_a_project::{File, assert_files};

const COMPONENT: &str = "ui/notes.component.lr";

const FILES: &[(&str, &str)] = &[(
    "notes.server.lr",
    "\
record NewNote { string text }

@public
expose function number save(string text) { return text.length }

@public
expose function void add(NewNote note) {}

@public
expose function List<string> listNotes() { return [] }
",
)];

/// The component `Notes` with `body`, and with a tag that takes a function.
fn component(body: &str) -> String {
    format!(
        "\
import {{ NewNote, save, add, listNotes }} from \"~/notes.server\"
function number twice(number n) {{ return n * 2 }}
component Loader(() => List<string> load) {{ <p>Hello</p> }}
component Adder(Action<string, number> sending) {{ <p>Hello</p> }}
component Notes(List<string> names) {{
{body}
}}"
    )
}

/// Checks rows that stand in the component `Notes`.
#[track_caller]
fn assert_bodies(rows: Vec<(&str, Vec<Message>)>) {
    let rows: Vec<(String, Vec<Message>)> = rows
        .into_iter()
        .map(|(body, says)| (component(body), says))
        .collect();
    let files: Vec<File<'_>> = rows
        .iter()
        .map(|(text, says)| (COMPONENT, text.as_str(), says.clone()))
        .collect();
    assert_files(FILES, files);
}

/// "Run the action instead."
#[test]
fn what_an_action_runs_is_called_by_nothing_else() {
    let of_an_action = || -> Vec<Message> {
        let (function, action) = ("send", "sending");
        vec![T036::TaskOfAnAction { function, action }.into()]
    };
    assert_bodies(vec![
        (
            "\
  function number send(string text) { return save(text)? }
  Action<string, number> sending = action(send)
  <button on:click=@{() => log.info(\"sent\", n: «send»(\"a\"))}>Send</button>",
            of_an_action(),
        ),
        (
            "\
  function number send(string text) { return save(text)? }
  Action<string, number> sending = action(send)
  function void again() { «send»(\"a\") }
  <button on:click=@{again}>Send</button>",
            of_an_action(),
        ),
        // Named, and not called.
        (
            "\
  function void send() { save(\"a\")? }
  Action<void, void> sending = action(send)
  <button on:click=@{«send»}>Send</button>",
            of_an_action(),
        ),
        (
            "\
  function number send(string text) { return save(text)? }
  Action<string, number> sending = action(send)
  <button on:click=@{() => sending.run(\"a\")}>Send</button>",
            vec![],
        ),
        // The function of a file isn't one action's.
        (
            "\
  Action<number, number> doubling = action(twice)
  <button on:click=@{() => doubling.run(1)}>@{twice(2)}</button>",
            vec![],
        ),
        // And neither is an exposed one.
        (
            "\
  Action<string, number> sending = action(save)
  Action<string, number> again = action(save)
  <button on:click=@{() => sending.run(\"a\")}>Send</button>
  <button on:click=@{() => again.run(\"a\")}>Again</button>",
            vec![],
        ),
    ]);
}

#[test]
fn what_a_form_runs_is_called_by_nothing_else() {
    let elsewhere = || vec![T036::TaskElsewhere { function: "send" }.into()];
    assert_bodies(vec![
        (
            "\
  function void send(NewNote note) { add(note)? }
  Form<NewNote, void> form = formFor(send)
  <button on:click=@{() => «send»(NewNote { text: \"a\" })}>Send</button>",
            elsewhere(),
        ),
        // The action has no variable that the advice could name.
        (
            "\
  function number send(string text) { return save(text)? }
  <Adder sending=@{action(send)} />
  <button on:click=@{() => log.info(\"sent\", n: «send»(\"a\"))}>Send</button>",
            elsewhere(),
        ),
        (
            "\
  function void send(NewNote note) { add(note)? }
  Form<NewNote, void> form = formFor(send)
  <button on:click=@{() => form.submit()}>Send</button>",
            vec![],
        ),
    ]);
}

/// "It can't be passed as any other argument or as a prop, stored in a variable or a field, or returned. This holds in
/// server code too."
#[test]
fn an_exposed_function_is_no_value() {
    let exposed = |function| vec![T036::ExposedAsValue { function }.into()];
    assert_bodies(vec![
        ("  <Loader load=@{«listNotes»} />", exposed("listNotes")),
        (
            "  (string) => number saver = «save»\n  <p>Hello</p>",
            exposed("save"),
        ),
        (
            "\
  Action<string, number> sending = action(save)
  Form<NewNote, void> form = formFor(add)
  <button on:click=@{() => sending.run(\"a\")}>Send</button>",
            vec![],
        ),
        // A function that isn't exposed is one.
        (
            "  derived List<number> all = names.map((string name) => name.length).map(twice)\n  <p>@{all.length}</p>",
            vec![],
        ),
    ]);
    assert_files(
        FILES,
        vec![
            (
                "lib/totals.server.lr",
                "\
import { save } from \"~/notes.server\"
export function List<number> all(List<string> texts) { return Async.all(texts, «save») }",
                exposed("save"),
            ),
            (
                "lib/totals.server.lr",
                "\
import { save } from \"~/notes.server\"
export function List<number> all(List<string> texts) { return Async.all(texts, (string text) => save(text)?) }",
                vec![],
            ),
            (
                "notes.test.lr",
                "\
import { save, listNotes } from \"~/notes.server\"
test \"the list shows what's there\" {
  mock listNotes => [\"a\"]
  network.fail(save, 503)
  assert listNotes() == Ok([\"a\"])
}",
                vec![],
            ),
        ],
    );
}
