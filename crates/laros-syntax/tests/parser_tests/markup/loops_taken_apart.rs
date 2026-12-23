//! A `@for` whose item is taken apart in its header, as JavaScript, Svelte and Vue write it. An
//! `@for` names one item, `Type identifier "of" Expression` (Language specification → Markup), so
//! it's one error over the parts, a key left out included. Each name in them is still declared,
//! and the block is still read as code, so the lines that use the names have what they stand for.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

fn taken_apart(input: &str, parts: &str) -> Diag {
    diag(
        Code::S159,
        at(input, parts, 0),
        parts,
        &format!("Laros has no `@for ({parts} of …)`"),
        "Write `@for (MapEntry<string, number> e of ages.entries; key e.key) { … }` instead.",
    )
}

macro_rules! one_error_over_the_parts {
    ($($(#[$note:meta])* $name:ident: $input:literal, $parts:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(stringify!($name), Entry::Content, input, &[taken_apart(input, $parts)]);
        }
    )*};
}

one_error_over_the_parts! {
    a_for_over_an_items_fields:
        "<ul>@for ({ id, title } of todos; key id) { <li>@{id} @{title}</li> }</ul>\n",
        "{ id, title }";
    /// The header is written anew either way, so the key it lacks is no second error.
    a_for_over_an_items_fields_with_no_key:
        "<ul>@for ({ id, title } of todos) { <li>@{id} @{title}</li> }</ul>\n",
        "{ id, title }";
    a_for_over_an_items_fields_by_other_names:
        "<ul>@for ({ id: a, title: b } of todos; key a) { <li>@{a} @{b}</li> }</ul>\n",
        "{ id: a, title: b }";
    a_for_over_the_two_parts_of_a_list:
        "<ul>@for ([name, age] of ages; key name) { <li>@{name} @{age}</li> }</ul>\n",
        "[name, age]";
    a_for_over_parts_that_const_declares:
        "<ul>@for (const [name, age] of ages; key name) { <li>@{name} @{age}</li> }</ul>\n",
        "const [name, age]";
    /// Vue's item and index.
    a_for_over_an_item_and_its_index_in_parentheses:
        "<ul>@for ((todo, i) of todos; key i) { <li>@{i} @{todo.title}</li> }</ul>\n",
        "(todo, i)";
    a_for_over_an_item_and_its_index_with_types:
        "<ul>@for (Todo t, number i of todos; key t.id) { <li>@{i} @{t.title}</li> }</ul>\n",
        "Todo t, number i";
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
        &[taken_apart(input, "{ id }")],
    );
}
