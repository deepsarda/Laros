//! `@for (todo of todos; track todo.id)` and `track $index`, as in Angular (Language specification →
//! Statements → Statements of other languages). The advice is "`key todo.id`, with the loop as it is. A
//! `track $index`, or a `let i = $index` after the key, makes it a loop over the numbers: `@for (number
//! i of List.range(0, todos.length); key i) { … }`, and `todos[i]` in the block. A key that reads the
//! item reads `todos[i]` there: `key todos[i].id`. Whatever the header holds, it's one error".
//!
//! With the item's type written, `track` alone is what's wrong: see `keys_with_another_word`.
//!
//! The last test is the other way round: loops with a `key`, and names like `track` and `index`, have
//! no error.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs, holds_whole};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The words of a loop, and texts with `§` for one of them and its header, and with its block.
const IN_MARKUP: [&str; 2] = ["@for", "@foreach"];
const MARKUP: [(Entry, &str, &str); 3] = [
    (
        Entry::Content,
        "<ul>§</ul>\n<b>c</b>\n",
        "{ <li>@{todo.title}</li> }",
    ),
    (
        Entry::Content,
        "<ul>\n  §\n</ul>\n<b>c</b>\n",
        "{\n    <li>a</li>\n  }",
    ),
    (
        Entry::File,
        "component A(List<Todo> todos) {\n  <ul>§</ul>\n}\nnumber n = 1\n",
        "{ <li>a</li> }",
    ),
];
const IN_CODE: [&str; 2] = ["for", "foreach"];
const CODE: [(Entry, &str, &str); 3] = [
    (Entry::Body, "§\ny = 2\n", "{ g(todo) }"),
    (Entry::Body, "a()\n§\nb()\n", "{\n  g(todo)\n  h()\n}"),
    (
        Entry::File,
        "function void f(List<Todo> todos) {\n  §\n}\nrecord R { string s }\n",
        "{ g(todo) }",
    ),
];

/// The error of the loop `word` with `header` in its parentheses, which starts at `start`. A word that
/// Laros has none of is the mistake itself, and the header is it otherwise.
fn no_loop(start: usize, word: &str, header: &str, fix: &str) -> Diag {
    let foreach = word.ends_with("foreach");
    let (start, text) = if foreach {
        (start, word)
    } else {
        (start + word.len() + " (".len(), header)
    };
    let shown = if foreach {
        word.to_owned()
    } else {
        format!("{word} ({header})")
    };
    diag(
        Code::S159,
        start..start + text.len(),
        text,
        &format!("Laros has no `{shown}`"),
        fix,
    )
}

/// Asserts that each of `headers` is one error in each loop of `words`, in each of `texts`, that the
/// block is whole, and that what's around the loop reads as it does around Laros's. Its advice is
/// `line` with `key`, the header's own, put in place of the `§`.
#[track_caller]
fn assert_one_error(
    (words, texts): (&[&str], &[(Entry, &str, &str)]),
    headers: &[(&str, &str)],
    line: &str,
) {
    let mut wrong = Vec::new();
    for &(entry, text, block) in texts {
        for word in words {
            for (header, key) in headers {
                let fix = line.replace('§', key);
                let laros = fix.split('`').nth(1).expect("a loop in the advice");
                let right = laros.replace("{ … }", block);
                let written = format!("{word} ({header}) {block}");
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    no_loop(start, word, header, &fix)
                }));
                let input = text.replace('§', &written);
                if !holds_whole(&check(entry, &input).root(), block) {
                    wrong.push(format!("{input:?}\n  its block isn't whole"));
                }
            }
        }
    }
    assert_none(&wrong, texts.len() * words.len() * headers.len());
}

/// Headers whose item has no type, and the key of each in Laros.
const TRACKED: [(&str, &str); 7] = [
    ("todo of todos; track todo.id", "todo.id"),
    ("todo of todos; track(todo.id)", "todo.id"),
    ("todo of todos; track (todo.id)", "todo.id"),
    ("todo of todos; track todo", "todo"),
    ("todo of todos; track todo.a + todo.b", "todo.a + todo.b"),
    ("todo in todos; track todo.id", "todo.id"),
    ("const todo of todos; track todo.id", "todo.id"),
];

#[test]
fn a_track_is_one_error_that_writes_the_loop_with_its_type_and_its_key() {
    assert_one_error(
        (&IN_MARKUP, &MARKUP),
        &TRACKED,
        "Write `@for (Todo todo of todos; key §) { … }` instead.",
    );
}

/// Only a loop that shows something needs a key.
#[test]
fn a_track_in_a_loop_that_shows_nothing_is_one_error_that_writes_no_key() {
    assert_one_error(
        (&IN_CODE, &CODE),
        &TRACKED,
        "Write `for (Todo todo of todos) { … }` instead.",
    );
}

/// Headers that read the index, and the key of each in a loop over the numbers.
const BY_INDEX: [(&str, &str); 11] = [
    ("todo of todos; track $index", "i"),
    ("todo of todos; track($index)", "i"),
    ("Todo todo of todos; track $index", "i"),
    ("Todo todo of todos; key $index", "i"),
    ("todo of todos; track $index; let i = $index", "i"),
    (
        "todo of todos; track todo.id; let i = $index",
        "todos[i].id",
    ),
    (
        "todo of todos; track(todo.id); let i = $index",
        "todos[i].id",
    ),
    (
        "Todo todo of todos; track todo.id; let i = $index",
        "todos[i].id",
    ),
    (
        "Todo todo of todos; key todo.id; let i = $index",
        "todos[i].id",
    ),
    (
        "todo of todos; track todo.id; let i = $index, last = $last",
        "todos[i].id",
    ),
    ("todo in todos; track $index", "i"),
];

#[test]
fn an_index_is_one_error_that_writes_a_loop_over_the_numbers() {
    assert_one_error(
        (&IN_MARKUP, &MARKUP),
        &BY_INDEX,
        "Write `@for (number i of List.range(0, todos.length); key §) { … }`, and read each item in the block, like `todos[i]`.",
    );
}

#[test]
fn an_index_in_a_loop_that_shows_nothing_is_one_error_that_writes_no_key() {
    assert_one_error(
        (&IN_CODE, &CODE),
        &BY_INDEX,
        "Write `for (number i of List.range(0, todos.length)) { … }`, and read each item in the block, like `todos[i]`.",
    );
}

#[test]
fn the_trees_of_loops_with_track_and_index() {
    let input = concat!(
        "<ul>@for (todo of todos; track todo.id) { <li>a</li> }</ul>\n",
        "<ul>@for (Todo todo of todos; track $index) { <li>b</li> }</ul>\n",
        "<ul>@foreach (todo of todos; track todo.id; let i = $index) { <li>c</li> }</ul>\n",
        "<b>d</b>\n",
    );
    let numbers = |key: &str| {
        format!(
            "Write `@for (number i of List.range(0, todos.length); key {key}) {{ … }}`, and read each item in the block, like `todos[i]`."
        )
    };
    let start = |text: &str, nth: usize| at(input, text, nth).start;
    assert_parse(
        "loops_with_track_and_index",
        Entry::Content,
        input,
        &[
            no_loop(
                start("@for", 0),
                "@for",
                "todo of todos; track todo.id",
                "Write `@for (Todo todo of todos; key todo.id) { … }` instead.",
            ),
            no_loop(
                start("@for (", 1),
                "@for",
                "Todo todo of todos; track $index",
                &numbers("i"),
            ),
            no_loop(
                start("@foreach", 0),
                "@foreach",
                "todo of todos; track todo.id; let i = $index",
                &numbers("todos[i].id"),
            ),
        ],
    );
}

#[test]
fn loops_with_a_key_and_names_like_track_and_index_have_no_error() {
    assert_parse(
        "loops_with_a_key_and_names_like_track",
        Entry::File,
        concat!(
            "component A(List<Track> tracks, Track track, number index) {\n",
            "  mut number i = index\n",
            "  Track first = track(track, index)\n",
            "  track.play()\n",
            "  <ul>@for (Track t of tracks; key t.id) { <li>@{t.name}</li> }</ul>\n",
            "  <ul>@for (Track track of tracks; key track.id) { <li>@{track.name}</li> }</ul>\n",
            "  <ul>@for (Track track of tracks; key track(track)) { <li>a</li> }</ul>\n",
            "  <ul>\n",
            "    @for (number i of List.range(0, tracks.length); key i) {\n",
            "      <li>@{tracks[i].name}</li>\n",
            "    }\n",
            "  </ul>\n",
            "  <ul>@for (number index of List.range(0, 3); key tracks[index].id) { <li>b</li> }</ul>\n",
            "}\n",
            "function void f(List<Track> tracks, Track track) {\n",
            "  for (Track t of tracks) { t.play() }\n",
            "  for (Track track of tracks; key track.id) { track.play() }\n",
            "}\n",
        ),
        &[],
    );
}
