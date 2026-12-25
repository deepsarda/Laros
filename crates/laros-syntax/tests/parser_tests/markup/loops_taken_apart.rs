//! A `@for` whose item is taken apart in its header, as JavaScript, Svelte and Vue write it. An
//! `@for` names one item, `Type identifier "of" Expression` (Language specification → Markup), so
//! it's one error over the parts, a key left out included. Each name in them is still declared,
//! and the block is still read as code, so the lines that use the names have what they stand for.
//!
//! The advice is the loop that reads those parts (Statements → Statements of other languages): over
//! the items for an item's fields, over a map's entries for the two parts of one, and over the
//! indexes for an item and its index.

use laros_diagnostics::messages::S159;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The advice for the parts of a map's entry, `[name, age]`.
const READ_ENTRIES: &str = "Write `@for (MapEntry<string, number> e of ages.entries; key e.key) { … }`, and read `e.key` and `e.value` in the block.";
/// The advice for the fields of an item of `todos`, the first of them `id`.
const READ_FIELDS: &str = "Write `@for (Todo todo of todos; key todo.id) { … }`, and read its fields in the block, like `todo.id`.";
/// The advice for an item of `todos` and its index.
const COUNT: &str = "Write `@for (number i of List.range(0, todos.length); key i) { … }`, and read each item in the block, like `todos[i]`.";

fn taken_apart(input: &str, parts: &str, fix: &str) -> Diag {
    let written = format!("@for ({parts}");
    diag(
        S159 {
            word: format!("@for ({parts} of …)"),
            fix,
        },
        at(input, &written, 0),
        &written,
    )
}

macro_rules! one_error_over_the_parts {
    ($($(#[$note:meta])* $name:ident: $input:literal, $parts:literal, $fix:expr;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            let expected = [taken_apart(input, $parts, $fix)];
            assert_parse(stringify!($name), Entry::Content, input, &expected);
        }
    )*};
}

one_error_over_the_parts! {
    a_for_over_an_items_fields:
        "<ul>@for ({ id, title } of todos; key id) { <li>@{id} @{title}</li> }</ul>\n",
        "{ id, title }", READ_FIELDS;
    /// The header is written anew either way, so the key it lacks is no second error.
    a_for_over_an_items_fields_with_no_key:
        "<ul>@for ({ id, title } of todos) { <li>@{id} @{title}</li> }</ul>\n",
        "{ id, title }", READ_FIELDS;
    a_for_over_an_items_fields_by_other_names:
        "<ul>@for ({ id: a, title: b } of todos; key a) { <li>@{a} @{b}</li> }</ul>\n",
        "{ id: a, title: b }", READ_FIELDS;
    a_for_over_the_two_parts_of_a_list:
        "<ul>@for ([name, age] of ages; key name) { <li>@{name} @{age}</li> }</ul>\n",
        "[name, age]", READ_ENTRIES;
    a_for_over_parts_that_const_declares:
        "<ul>@for (const [name, age] of ages; key name) { <li>@{name} @{age}</li> }</ul>\n",
        "const [name, age]", READ_ENTRIES;
    /// Vue's item and index.
    a_for_over_an_item_and_its_index_in_parentheses:
        "<ul>@for ((todo, i) of todos; key i) { <li>@{i} @{todo.title}</li> }</ul>\n",
        "(todo, i)", COUNT;
    a_for_over_an_item_and_its_index_with_types:
        "<ul>@for (Todo t, number i of todos; key t.id) { <li>@{i} @{t.title}</li> }</ul>\n",
        "Todo t, number i", COUNT;
}

/// What's after the loop, and the loop after that, read as usual.
#[test]
fn a_for_over_parts_before_a_well_written_one_is_the_only_error() {
    let input = concat!(
        "<ul>\n",
        "  @for ({ id } of todos; key id) {\n",
        "    <li>@{id}</li>\n",
        "  }\n",
        "  a\n",
        "  @for (Todo t of todos; key t.id) { <li>@{t.id}</li> }\n",
        "</ul>\n",
    );
    assert_parse(
        "for_over_parts_before_a_well_written_one",
        Entry::Content,
        input,
        &[taken_apart(input, "{ id }", READ_FIELDS)],
    );
}
