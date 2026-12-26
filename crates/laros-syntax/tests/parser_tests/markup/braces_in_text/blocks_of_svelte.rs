//! Svelte's blocks in page text. A block is one mistake, however many tags it's made of: its error stands at
//! the tag that opens it, `{#if open}`, and says how Laros writes the whole. So its `{:else}` and its `{/if}`
//! have none, on their own lines either. What's wrong between them is a mistake of its own.

use super::{Row, assert_in_every_place, form, forms, told};
use crate::{Entry, check};

const IF: &[&str; 1] = &["{#if}"];
const EACH: &[&str; 1] = &["{#each}"];
const HTML: &[&str; 1] = &["{@html}"];

#[test]
fn an_if_of_sveltes_with_its_closer_is_one_error_at_its_first_tag() {
    assert_in_every_place(&[
        form(IF, "«{#if open}»<p>a</p>{/if}", "@if (open) { <p>a</p> }"),
        form(
            IF,
            "«{#if open}»\n  <p>a</p>\n{/if}",
            "@if (open) {\n  <p>a</p>\n}",
        ),
        form(
            IF,
            "a «{#if open && count > 1}»<b>c</b>{/if} d",
            "a @if (open && count > 1) { <b>c</b> } d",
        ),
    ]);
}

#[test]
fn the_other_parts_of_such_an_if_have_no_error_of_their_own() {
    assert_in_every_place(&[
        form(
            IF,
            "«{#if open}»<p>a</p>{:else}<p>b</p>{/if}",
            "@if (open) { <p>a</p> } else { <p>b</p> }",
        ),
        form(
            IF,
            "«{#if open}»\n  <p>a</p>\n{:else}\n  <p>b</p>\n{/if}",
            "@if (open) {\n  <p>a</p>\n} else {\n  <p>b</p>\n}",
        ),
        form(
            IF,
            "«{#if a}»\n  <p>a</p>\n{:else if b}\n  <p>b</p>\n{:else if c}\n  <p>c</p>\n{:else}\n  <p>d</p>\n{/if}",
            "@if (a) {\n  <p>a</p>\n} else if (b) {\n  <p>b</p>\n} else if (c) {\n  <p>c</p>\n} else {\n  <p>d</p>\n}",
        ),
    ]);
}

#[test]
fn a_list_of_sveltes_with_its_closer_is_one_error_at_its_first_tag() {
    assert_in_every_place(&[
        form(
            EACH,
            "«{#each xs as x}»<li>one</li>{/each}",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
        // With an index, a key and names taken out of the item.
        form(
            EACH,
            "«{#each xs as x, i (x.id)}»\n  <li>one</li>\n{/each}",
            "@for (Item x of xs; key x.id) {\n  <li>one</li>\n}",
        ),
        form(
            EACH,
            "«{#each xs as { id, name }}»\n  <li>one</li>\n{/each}",
            "@for (Item x of xs; key x.id) {\n  <li>one</li>\n}",
        ),
        // What's shown for an empty list.
        form(
            EACH,
            "«{#each xs as x}»\n  <li>one</li>\n{:else}\n  <li>none</li>\n{/each}",
            "@for (string x of xs; key x) {\n  <li>one</li>\n}\n@if (xs.length == 0) { <li>none</li> }",
        ),
    ]);
}

/// One line shows one, and the others show once that's mended. On lines of their own each shows at once.
#[test]
fn a_name_in_braces_between_the_tags_of_a_block_is_a_mistake_of_its_own() {
    assert_in_every_place(&[
        forms(
            EACH,
            "«{#each xs as x}»<li>«{x}»</li>{/each}",
            &[None, Some("@{x}")],
            "@for (string x of xs; key x) { <li>@{x}</li> }",
        ),
        forms(
            EACH,
            "«{#each xs as x}»\n  <li>«{x.name}»</li>\n{/each}",
            &[None, Some("@{x.name}")],
            "@for (Item x of xs; key x.id) {\n  <li>@{x.name}</li>\n}",
        ),
        forms(
            IF,
            "«{#if open}»\n  <p>«{a}»</p>\n{:else}\n  <p>«{b}»</p>\n{/if}",
            &[None, Some("@{a}"), Some("@{b}")],
            "@if (open) {\n  <p>@{a}</p>\n} else {\n  <p>@{b}</p>\n}",
        ),
        // Straight behind the closer.
        forms(
            IF,
            "«{#if open}»<p>a</p>{/if}\n<b>«{b}»</b>",
            &[None, Some("@{b}")],
            "@if (open) { <p>a</p> }\n<b>@{b}</b>",
        ),
    ]);
}

/// Each closer belongs to the last block that's open, so it closes no other.
#[test]
fn a_block_in_a_block_and_one_behind_another_are_an_error_each() {
    assert_in_every_place(&[
        forms(
            &["{#if}", "{#if}"],
            "«{#if a}»\n  «{#if b}»\n    <p>c</p>\n  {/if}\n{/if}",
            &[None, None],
            "@if (a) {\n  if (b) {\n    <p>c</p>\n  }\n}",
        ),
        forms(
            &["{#each}", "{#if}"],
            "«{#each xs as x}»\n  «{#if x.open}»\n    <li>one</li>\n  {:else}\n    <li>two</li>\n  {/if}\n{:else}\n  <li>none</li>\n{/each}",
            &[None, None],
            "@for (Item x of xs; key x.id) {\n  if (x.open) {\n    <li>one</li>\n  } else {\n    <li>two</li>\n  }\n}\n@if (xs.length == 0) { <li>none</li> }",
        ),
        forms(
            &["{#if}", "{#each}"],
            "«{#if a}»<b>a</b>{/if}\n«{#each xs as x}»<i>one</i>{/each}",
            &[None, None],
            "@if (a) { <b>a</b> }\n@for (string x of xs; key x) { <i>one</i> }",
        ),
    ]);
}

#[test]
fn html_of_sveltes_is_one_error_over_its_braces() {
    assert_in_every_place(&[form(HTML, "«{@html text}»", "@{html.sanitize(text)}")]);
}

/// "Write `}` instead", the row of `{/if}`, would leave a `}` that's left over too, and `} else {` as well. So
/// here they're braces like any other, whose message says to take out what's left over.
#[test]
fn a_tag_of_sveltes_that_closes_nothing_is_a_brace_like_any_other() {
    assert_in_every_place(&[
        told("a «{»/if}", "a \\{/if\\}"),
        told("a «{»/each} b", "a \\{/each\\} b"),
        told("a «{»:else} b", "a \\{:else\\} b"),
        told("a «{»:else if b} c", "a \\{:else if b\\} c"),
    ]);
    // Behind a whole block, one more.
    assert_in_every_place(&[Row {
        rows: IF,
        ..super::fixed(
            "«{#if a}»<p>b</p>{/if}\n<b>«{»/if}</b>",
            &[None, None],
            "@if (a) { <p>b</p> }\n<b>\\{/if\\}</b>",
        )
    }]);
}

#[test]
fn the_tags_of_a_block_with_a_backslash_in_front_of_their_braces_are_text() {
    for input in [
        "<p>\\{#if a\\} b \\{:else\\} c \\{/if\\}</p>\n",
        "<p>\\{#each a as b\\} c \\{/each\\}</p>\n",
        "<p>#if a, :else and /if</p>\n",
        "<p>@{\"{#if a}\"}</p>\n",
        "<p title=\"{#if a} b {/if}\">c</p>\n",
    ] {
        assert_eq!(check(Entry::Content, input).diags, [], "{input:?}");
    }
}
