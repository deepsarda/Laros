//! Angular's `@for (todo of todos; track todo.id)` and `track $index`: "Whatever the header holds, it's
//! one error" (Language specification → Statements → Statements of other languages), so neither `track`,
//! `$index` nor a name that the header declares is a second one that nothing declares.
//!
//! The last test is the other way round: `track` and `index` are names like any other.

use laros_diagnostics::Code;

use crate::{assert_errors, assert_no_errors, error};

const BELOW: &str = concat!(
    "record Todo { string id; string title }\n",
    "function void save(string title) { }\n",
);

/// Headers whose loop is over the items, and headers whose loop is over the numbers.
const OVER_ITEMS: [&str; 3] = [
    "todo of todos; track todo.id",
    "todo of todos; track(todo.id)",
    "todo in todos; track todo.id",
];
const OVER_NUMBERS: [(&str, &str); 4] = [
    ("todo of todos; track $index", "i"),
    ("Todo todo of todos; track $index", "i"),
    (
        "todo of todos; track todo.id; let i = $index",
        "todos[i].id",
    ),
    (
        "Todo todo of todos; track todo.id; let i = $index, last = $last",
        "todos[i].id",
    ),
];

#[test]
fn a_loop_with_track_or_index_is_one_error_and_no_name_in_it_is_undeclared() {
    let over_items = "Write `@for (Todo todo of todos; key todo.id) { … }` instead.".to_owned();
    let over_items = OVER_ITEMS.map(|header| (header, over_items.clone()));
    let over_numbers = OVER_NUMBERS.map(|(header, key)| {
        let fix = format!(
            "Write `@for (number i of List.range(0, todos.length); key {key}) {{ … }}`, and read each item in the block, like `todos[i]`."
        );
        (header, fix)
    });
    for (header, fix) in over_items.iter().chain(&over_numbers) {
        // What the header declares is read in the block.
        let index = if header.contains("let i") { "@{i}" } else { "" };
        let block = format!("{{ <li>{index}@{{todo.title}}</li> }}");
        for (marked, message) in [
            (format!("«@for ({header})»"), format!("@for ({header})")),
            (format!("«@foreach» ({header})"), "@foreach".to_owned()),
        ] {
            println!("{marked}");
            let text = format!(
                "component A(List<Todo> todos) {{\n  <ul>{marked} {block}</ul>\n}}\n{BELOW}"
            );
            assert_errors(
                &[("components/a.component.lr", &text)],
                &[error(Code::S159, &format!("Laros has no `{message}`"), fix)],
            );
        }
    }
}

#[test]
fn a_loop_that_shows_nothing_with_track_or_index_is_one_error_and_no_name_in_it_is_undeclared() {
    let over_items =
        OVER_ITEMS.map(|header| (header, "Write `for (Todo todo of todos) { … }` instead."));
    let over_numbers = OVER_NUMBERS.map(|(header, _)| {
        (
            header,
            "Write `for (number i of List.range(0, todos.length)) { … }`, and read each item in the block, like `todos[i]`.",
        )
    });
    for (header, fix) in over_items.into_iter().chain(over_numbers) {
        for (marked, message) in [
            (format!("«for ({header})»"), format!("for ({header})")),
            (format!("«foreach» ({header})"), "foreach".to_owned()),
        ] {
            println!("{marked}");
            let text = format!(
                "function void f(List<Todo> todos) {{\n  {marked} {{ save(todo.title) }}\n}}\n{BELOW}"
            );
            assert_errors(
                &[("lib/a.lr", &text)],
                &[error(Code::S159, &format!("Laros has no `{message}`"), fix)],
            );
        }
    }
}

#[test]
fn loops_with_a_key_and_names_like_track_and_index_have_no_error() {
    let loops = concat!(
        "record Track { string id; string name }\n",
        "function string idOf(Track track) { return track.id }\n",
        "component A(List<Track> tracks, number index) {\n",
        "  Track track = tracks[index]\n",
        "  <p>@{track.name}</p>\n",
        "  <ul>@for (Track t of tracks; key t.id) { <li>@{t.name}</li> }</ul>\n",
        "  <ul>@for (number i of List.range(0, tracks.length); key i) { <li>@{tracks[i].name}</li> }</ul>\n",
        "  <ul>@for (number i of List.range(0, 3); key tracks[i].id) { <li>@{i}</li> }</ul>\n",
        "}\n",
        "component B(List<Track> tracks) {\n",
        "  <ul>@for (Track track of tracks; key track.id) { <li>@{track.name}</li> }</ul>\n",
        "  <ul>@for (Track track of tracks; key idOf(track)) { <li>@{track.name}</li> }</ul>\n",
        "  <ul>@for (number index of List.range(0, 3); key index) { <li>@{index}</li> }</ul>\n",
        "}\n",
        "function void f(List<Track> tracks) {\n",
        "  for (Track track of tracks) { idOf(track) }\n",
        "  number index = 0\n",
        "  idOf(tracks[index])\n",
        "}\n",
    );
    let called = concat!(
        "function string track(string id) { return id }\n",
        "component A(List<string> ids) {\n",
        "  <ul>@for (string id of ids; key track(id)) { <li>@{track(id)}</li> }</ul>\n",
        "}\n",
    );
    assert_no_errors(&[
        ("components/a.component.lr", loops),
        ("components/b.component.lr", called),
    ]);
}
