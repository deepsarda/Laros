//! What React and Svelte write in braces beside a value: a tag, a list, a choice, a comment and a
//! space. Each is an error where its braces open, and Laros has a form of its own for it.

use super::{assert_in_every_place, fixed, told};

#[test]
fn a_tag_behind_a_condition_in_braces_is_one_error() {
    assert_in_every_place(&[
        told("«{»open && <p>Hi</p>}", "@if (open) { <p>Hi</p> }"),
        told(
            "«{»open && (\n  <p>Hi</p>\n)}",
            "@if (open) {\n  <p>Hi</p>\n}",
        ),
        told("«{»open && <br />}", "@if (open) { <br /> }"),
    ]);
}

#[test]
fn a_choice_in_braces_is_one_error() {
    assert_in_every_place(&[
        told("«{»open ? a : b}", "@{if (open) a else b}"),
        told("«{»open ? \"a\" : \"b\"}", "@{if (open) \"a\" else \"b\"}"),
        told(
            "«{»open ? <b>a</b> : <i>b</i>}",
            "@if (open) { <b>a</b> } else { <i>b</i> }",
        ),
    ]);
}

/// What the tags in the braces show is page text as well, so a name in braces there is a mistake of
/// its own, with its own quick fix. One on the line of the braces around it shows once those are gone.
#[test]
fn a_list_in_braces_is_one_mistake_beside_those_in_its_items() {
    assert_in_every_place(&[
        told(
            "«{»xs.map((x) => <li>one</li>)}",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
        fixed(
            "«{»xs.map((x) => <li>«{x}»</li>)}",
            &[None, Some("@{x}")],
            "@for (string x of xs; key x) { <li>@{x}</li> }",
        ),
        fixed(
            "«{»xs.map((x) => (\n  <li>«{x.name}»: «{x.price}»</li>\n))}",
            &[None, Some("@{x.name}"), Some("@{x.price}")],
            "@for (Item x of xs; key x.id) {\n  <li>@{x.name}: @{x.price}</li>\n}",
        ),
        told(
            "«{»xs.map((x) => { return <li>one</li> })}",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
    ]);
}

/// "Inside markup a comment is `<!-- -->`" too.
#[test]
fn a_comment_in_braces_is_one_error() {
    assert_in_every_place(&[
        told("«{»/* a comment */}", "<!-- a comment -->"),
        told("«{»/* a } b */}", "<!-- a } b -->"),
        told("a «{»/* a comment */} b", "a <!-- a comment --> b"),
    ]);
}

/// On one line, only the first of them shows.
#[test]
fn sveltes_blocks_are_a_mistake_at_each_of_their_tags() {
    assert_in_every_place(&[
        fixed(
            "«{»#if open}<p>a</p>«{»/if}",
            &[None, None],
            "@if (open) { <p>a</p> }",
        ),
        fixed(
            "«{»#if open}<p>a</p>«{»:else}<p>b</p>«{»/if}",
            &[None, None, None],
            "@if (open) { <p>a</p> } else { <p>b</p> }",
        ),
        fixed(
            "«{»#each xs as x}<li>«{x}»</li>«{»/each}",
            &[None, Some("@{x}"), None],
            "@for (string x of xs; key x) { <li>@{x}</li> }",
        ),
        told("«{»@html text}", "@{text}"),
    ]);
}
