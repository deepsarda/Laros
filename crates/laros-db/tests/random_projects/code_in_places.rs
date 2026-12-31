//! Projects whose code does something that isn't allowed everywhere, in places of every kind: it changes state, starts
//! a call, waits or changes the page, in an `effect`, a handler, the markup. Some do it through functions of another
//! file, which call each other. So the graph has an error in nearly half of them, and in hardly any other random
//! project.
//!
//! An edit puts another piece of code into one of the places, or adds a line that changes no meaning.

use laros_test_support::fuzz::{Input, Rng};

use crate::edits::edited;
use crate::neutral_edits::add_a_line;

const TOOLS: &str = "lib/tools.lr";
const COMPONENT: &str = "ui/names.component.lr";

/// What a statement does in any of the files. The first is allowed everywhere.
const STATEMENTS: &[&str] = &[
    "log.info(\"a\")",
    "one()",
    "two()",
    "three()",
    "listTodos()",
    "addTodo(\"a\")",
    "sleep(1s)",
    "dom.document.title = \"a\"",
];

/// What else one does in the component.
const OF_COMPONENT: &[&str] = &["count += 1", "Theme.toggle()", "local()", "save.run(\"a\")"];

/// What gives a number, in the component. The first two do anywhere.
const VALUES: &[&str] = &[
    "1",
    "worth()",
    "count",
    "Theme.size",
    "names.count((string n) => { §; return n == \"a\" })",
];

/// The files, with `§` for each statement and `$` for each number.
const FILES: [(&str, &str); 4] = [
    (
        "lib/todos.server.lr",
        "\
@public
expose function List<string> listTodos() { return [] }
@public
expose function void addTodo(string title) { log.info(\"a\", b: title) }
",
    ),
    (
        "lib/theme.store.lr",
        "\
import { listTodos, addTodo } from \"~/lib/todos.server\"
import { one, two, three, worth } from \"~/lib/tools\"
store Theme {
  mut number size = 1
  function void toggle() { size += $; § }
}
",
    ),
    (
        TOOLS,
        "\
import { listTodos, addTodo } from \"~/lib/todos.server\"
function void one() { § }
function void two() { §; § }
function void three() { one(); § }
function number worth() { §; return 1 }
",
    ),
    (
        COMPONENT,
        "\
import { listTodos, addTodo } from \"~/lib/todos.server\"
import { Theme } from \"~/lib/theme.store\"
import { one, two, three, worth } from \"~/lib/tools\"
component Names(List<string> names) uses Theme {
  mut number count = 1
  derived number most = $
  Action<string, void> save = action((string title) => { §; addTodo(title) }, onDone: () => { § })
  function void local() { § }
  effect { § } cleanup { § }
  after(3s) { § }
  <button on:click=@{() => { §; § }} title=@{\"@{$}\"}>@{$}</button>
  <p>@{most} @if ($ > 1) { <b>more</b> }</p>
}
",
    ),
];

const SIGNS: [char; 2] = ['§', '$'];

pub(crate) fn code_in_places(rng: &mut Rng) -> Input {
    let files = FILES.map(|(path, text)| {
        let codes = codes(rng, path, text);
        (path.to_owned(), with_codes(text, &codes))
    });
    Input {
        files: files.into(),
    }
}

/// A project, and up to three edits, one after the other.
pub(crate) fn edited_code_in_places(rng: &mut Rng) -> Input {
    let mut all = FILES.map(|(path, text)| codes(rng, path, text));
    let texts = FILES.iter().zip(&all);
    let mut files: Vec<(String, String)> = texts
        .map(|((path, text), codes)| ((*path).to_owned(), with_codes(text, codes)))
        .collect();
    let edits = rng.between(1, 3);
    for edit in 1..=edits {
        // What the functions of `TOOLS` do counts for the other files too. The first file has no place.
        let of_tools = FILES.iter().position(|(path, _)| *path == TOOLS);
        let any = rng.between(1, FILES.len() - 1);
        let nth = of_tools.filter(|_| rng.one_in(2)).unwrap_or(any);
        let ((path, text), codes) = (FILES[nth], &mut all[nth]);
        let after = if edit == edits && rng.one_in(2) {
            add_a_line(rng, &with_codes(text, codes))
        } else {
            let place = rng.below(codes.len());
            let sign = text.matches(SIGNS).nth(place).expect("a sign");
            let old = codes[place].clone();
            while codes[place] == old {
                codes[place] = code(rng, path, sign);
            }
            with_codes(text, codes)
        };
        files.push((edited(path, edit), after));
    }
    Input { files }
}

/// Code for each place in `text`, one of [`FILES`], in their order.
fn codes(rng: &mut Rng, path: &str, text: &str) -> Vec<String> {
    let signs = text.matches(SIGNS);
    signs.map(|sign| code(rng, path, sign)).collect()
}

/// `text` with the `codes` in its places.
fn with_codes(text: &str, codes: &[String]) -> String {
    let mut codes = codes.iter();
    let mut written = String::new();
    for part in text.split_inclusive(SIGNS) {
        written.push_str(part.trim_end_matches(SIGNS));
        if part.ends_with(SIGNS) {
            written.push_str(codes.next().expect("code for each place"));
        }
    }
    written
}

/// Code for a place with this `sign` in the file at `path`. Most is allowed everywhere.
fn code(rng: &mut Rng, path: &str, sign: &str) -> String {
    let in_component = path == COMPONENT;
    let statement = match rng.below(12) {
        0..=2 => *rng.pick(STATEMENTS),
        3 if in_component => *rng.pick(OF_COMPONENT),
        _ => STATEMENTS[0],
    };
    if sign == "§" {
        return statement.to_owned();
    }
    let known = if in_component { VALUES } else { &VALUES[..2] };
    let value = if rng.one_in(3) {
        *rng.pick(known)
    } else {
        VALUES[0]
    };
    value.replace('§', statement)
}
