//! What stands in markup in other languages: words behind an `@`, and signs and words in the text of a
//! page (Language specification → Markup → Text).

use crate::words::Place::{MarkupWord, PageText};
use crate::words::Topic::{self, Comments, Conditions, Loops, Markup};
use crate::words::WordRow;

use super::{ELSE_IF, LACKS, NOT_NEEDED, UNSAFE};

const ELSE_WITHOUT_AT: &str = "You don't need an `@` in front of an `else`";
const SVELTES_AT: &str = "`«word»` comes from Svelte, and Laros uses an `@` for this";
const SVELTES_BRACE: &str = "`«word»` comes from Svelte, and Laros uses normal braces for this";
const CLOSE: &str = "Write `}` instead.";
const AS_IT_IS: &str =
    "To show this on the page as it is, put a `\\` in front of each brace: `\\{` and `\\}`.";

const fn word(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, MarkupWord, wrong, topic, help)
}

const fn text(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, PageText, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    word(&["@foreach"], "Laros writes `@for`, not `@foreach`", Loops, &[
        "Write the type of the items, a name for each and a key, for example: `@for (Task task of tasks; key task.id) { … }`. You only need the `@` right inside of a tag, not at the top of a component or inside of another block.",
    ]),
    word(&["@while"], LACKS, Loops, &[
        "To show a list, use `@for` and give each item a key, for example: `@for (Task task of tasks; key task.id) { … }`. You only need the `@` right inside of a tag, not at the top of a component or inside of another block.",
    ]),
    word(&["@switch"], "Laros calls this `@match`, not `@switch`", Topic::Match, &[
        "Write each case with an arrow after it, for example: `@match (plan) { Free => <p>Free</p>; Pro => <p>Pro</p> }`. You only need the `@` right inside of a tag, not at the top of a component or inside of another block.",
    ]),
    word(&["@unless"], LACKS, Conditions, &[
        "Use `@if`, put a `!` in front and the whole test in parentheses, for example: `@if (!(a == b)) { … }`. You only need the `@` right inside of a tag, not at the top of a component or inside of another block.",
    ]),
    word(&["@elif", "@else if", "@elseif", "@elsif"], ELSE_WITHOUT_AT, Conditions, &[
        ELSE_IF,
    ]).swap("else if"),
    word(&["@else"], ELSE_WITHOUT_AT, Conditions, &["Write `else` instead."]).swap("else"),
    word(&["<>"], NOT_NEEDED, Markup, &[
        "Take it out, and the `</>` that belongs to it. You can put as many tags as you like under each other.",
    ]).own_fix(),
    // Svelte's blocks. Each part has its own answer, so the lines of one are mended one by one.
    text(&["{#if}"], SVELTES_AT, Conditions, &[
        "Write `@if` and put what it shows in braces, for example: `@if (open) { … }`.",
    ]),
    text(&["{:else if}"], SVELTES_BRACE, Conditions, &[
        "Close the part above and open the next one, for example: `} else if (open) {`.",
    ]),
    // The quick fix is for the `{:else}` of an `{#if}`: a `@for` has no `else`.
    text(&["{:else}"], SVELTES_BRACE, Conditions, &[
        "Write `} else {` instead.",
        "After a list, write `}` instead, and add an `@if` below it, for example: `@if (tasks.length == 0) { … }`.",
    ]).own_fix(),
    text(&["{/if}"], SVELTES_BRACE, Conditions, &[CLOSE]).swap("}"),
    text(&["{#each}"], SVELTES_AT, Loops, &[
        "Write `@for` and give each item a key, for example: `@for (Task task of tasks; key task.id) { … }`.",
    ]),
    text(&["{/each}"], SVELTES_BRACE, Loops, &[CLOSE]).swap("}"),
    text(&["{@html}"], "`«word»` comes from Svelte, and Laros doesn't have it", Markup, &[
        "Make the HTML safe first, and then show it, for example: `@{html.sanitize(text)}`.",
        UNSAFE,
    ]),
    // Code in braces that has a form of its own. Any other brace has the parser's errors, `S191` and `S192`.
    text(&["{… && …}"], "This brace would show up on your page", Markup, &[
        "To show something only sometimes, use `@if`, for example: `@if (open) { … }`.",
        "To show a list, use `@for` and give each item a key, for example: `@for (Task task of tasks; key task.id) { … }`.",
        AS_IT_IS,
    ]),
    text(&["{… ? … : …}"], "These braces would show up on your page", Conditions, &[
        "To show one of two things, use `@if` with an `else`, for example: `@if (open) { <p>Open</p> } else { <p>Closed</p> }`.",
        AS_IT_IS,
    ]),
    text(&["{/* … */}"], "`{/* … */}` isn't a comment in Laros", Comments, &[
        "Write it between `<!--` and `-->`, for example: `<!-- the title -->`.",
    ]).own_fix(),
];
