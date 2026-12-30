//! Attributes as React, Vue, Svelte and HTML have them (Language specification → Markup → Attributes).
//! The parser asks for them where an attribute's value has failed already, so no correct one is ever told
//! that its name is wrong.

use crate::words::Place::Attribute;
use crate::words::Topic::{self, Attributes, Conditions, Forms, Loops, Markup};
use crate::words::WordRow;

use super::{LACKS, UNSAFE};

const EVENT: &str = "In Laros, an event starts with `on:`, so there's no `«word»`";
const NO_COLON: &str = "You don't need the `:` in front of an attribute";
const ON: &str = "Write `on:` and the event's name in lowercase, for example: `on:click=@{save}`. An event of your own component keeps its name, for example: `on:itemAdded=@{add}`.";

/// `onClick`, `onKeyDown`: an event as React writes it.
fn is_event(word: &str) -> bool {
    word.strip_prefix("on")
        .is_some_and(|event| event.starts_with(|c: char| c.is_ascii_uppercase()))
}

/// `@click`, `@submit.prevent`: an event as Vue writes it.
fn is_event_of_vue(word: &str) -> bool {
    word.starts_with('@')
}

/// `:class`, `:href`: a value as Vue writes it.
fn is_value_of_vue(word: &str) -> bool {
    word.starts_with(':')
}

/// `use:tooltip`: a function that runs with the element, as Svelte writes it.
fn is_action_of_svelte(word: &str) -> bool {
    word.starts_with("use:")
}

/// `transition:fade`.
fn is_transition_of_svelte(word: &str) -> bool {
    word.starts_with("transition:")
}

const fn attribute(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Attribute, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    // React calls `onChange` at every key, and `on:change` waits until the reader leaves the field.
    attribute(&["onChange", "onInput", "onchange", "oninput"], EVENT, Forms, &[
        "To get what someone types, use `field`, for example: `field=@{name}`. It shows the value, and changes it by itself.",
        "For anything else, write `on:` and the event's name in lowercase, for example: `on:change=@{save}`.",
    ]),
    attribute(&["onDoubleClick"], EVENT, Attributes, &[
        "The browser calls this one `dblclick`, so write `on:dblclick` instead, for example: `on:dblclick=@{edit}`.",
    ]).own_fix(),
    attribute(&["onClick"], EVENT, Attributes, &[ON]).and_each(is_event).own_fix(),
    // HTML's own. By their spelling alone, `once` would be one of them.
    attribute(&[
        "onblur", "onclick", "onfocus", "onkeydown", "onkeyup", "onload", "onsubmit",
    ], EVENT, Attributes, &[ON]),
    attribute(&["@click"], EVENT, Attributes, &[ON]).and_each(is_event_of_vue),
    attribute(&[":class"], NO_COLON, Attributes, &[
        "To add a class only sometimes, write `class:` and its name, for example: `class:open=@{isOpen}`.",
        "Otherwise, take the `:` out and put the value in `@{ }`, for example: `class=@{name}`.",
    ]),
    attribute(&[":href"], NO_COLON, Attributes, &[
        "Take it out, and put the value in `@{ }`, for example: `href=@{link}`.",
    ]).and_each(is_value_of_vue),
    // The value may lack its `@` too, which the quick fix adds.
    attribute(&["className"], "In Laros it's `class`, as in HTML", Attributes, &[
        "Write `class` instead.",
    ]).own_fix(),
    attribute(&["htmlFor"], "In Laros it's `for`, as in HTML", Attributes, &[
        "Write `for` instead.",
    ]).own_fix(),
    attribute(&["style={{ … }}"], "A style doesn't go in `{{ }}` in Laros", Attributes, &[
        "To set a style from your code, write `style:` and its name, for example: `style:color=@{\"red\"}`. Write one of these for each style.",
        "If the styles never change, write them as text, for example: `style=\"color: red\"`.",
    ]),
    attribute(&["bind:value", "v-model"], "Laros calls this `field`, not `«word»`", Forms, &[
        "Write `field`, for example: `field=@{name}`. It shows the value, and changes it when someone types.",
    ]),
    attribute(&["defaultValue"], "In Laros a field's first value is that of its variable", Forms, &[
        "Give the variable the value, for example: `mut string name = \"Asha\"`, and write `field=@{name}`.",
    ]),
    attribute(&["key"], "A `key` goes in the loop, not on the tag", Loops, &[
        "Write it behind the list, for example: `@for (Task task of tasks; key task.id) { … }`.",
    ]),
    attribute(&["use:tooltip"], LACKS, Attributes, &[
        "Name the element with `ref`, and run your code in a `mount` or an `effect`.",
    ]).and_each(is_action_of_svelte),
    attribute(&["transition:fade"], LACKS, Attributes, &[
        "Write the transition in the `style` block.",
    ]).and_each(is_transition_of_svelte),
    attribute(&["v-if"], LACKS, Conditions, &[
        "Put an `@if` around the tag, for example: `@if (open) { … }`. You only need the `@` right inside of a tag, not at the top of a component or inside of another block.",
    ]),
    attribute(&["v-show"], LACKS, Conditions, &[
        "To only hide the tag, write `hidden`, for example: `hidden=@{!open}`.",
        "To leave it out completely, put an `@if` around the tag, for example: `@if (open) { … }`. You only need the `@` right inside of a tag, not at the top of a component or inside of another block.",
    ]),
    attribute(&["v-for"], LACKS, Loops, &[
        "Put an `@for` around the tag, for example: `@for (Task task of tasks; key task.id) { … }`. You only need the `@` right inside of a tag, not at the top of a component or inside of another block.",
    ]),
    attribute(&["dangerouslySetInnerHTML"], LACKS, Markup, &[
        "Make the HTML safe first, and put it between the tags, for example: `@{html.sanitize(text)}`.",
        UNSAFE,
    ]),
    attribute(&["{...props}"], "You can't pass on all attributes at once", Attributes, &[
        "Write each one by itself, for example: `title=@{title}`.",
    ]),
];
