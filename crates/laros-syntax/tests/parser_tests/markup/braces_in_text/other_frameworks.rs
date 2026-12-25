//! What React and Svelte write in braces beside a value: a tag, a list, a choice, a comment and a
//! space. Each is an error where its braces open, and Laros has a form of its own for it.

use super::{Row, assert_in_every_place, told};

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
/// its own, with its own quick fix.
#[test]
fn a_list_in_braces_is_one_error_beside_those_in_its_items() {
    assert_in_every_place(&[
        told(
            "«{»xs.map((x) => <li>one</li>)}",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
        Row {
            marked: "«{»xs.map((x) => <li>«{x}»</li>)}",
            writes: &[None, Some("@{x}")],
            right: "@for (string x of xs; key x) { <li>@{x}</li> }",
        },
        Row {
            marked: "«{»xs.map((x) => (\n  <li>«{x.name}»: «{x.price}»</li>\n))}",
            writes: &[None, Some("@{x.name}"), Some("@{x.price}")],
            right: "@for (Item x of xs; key x.id) {\n  <li>@{x.name}: @{x.price}</li>\n}",
        },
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

#[test]
fn sveltes_blocks_are_an_error_at_each_of_their_tags() {
    assert_in_every_place(&[
        Row {
            marked: "«{»#if open}<p>a</p>«{»/if}",
            writes: &[None, None],
            right: "@if (open) { <p>a</p> }",
        },
        Row {
            marked: "«{»#if open}<p>a</p>«{»:else}<p>b</p>«{»/if}",
            writes: &[None, None, None],
            right: "@if (open) { <p>a</p> } else { <p>b</p> }",
        },
        Row {
            marked: "«{»#each xs as x}<li>«{x}»</li>«{»/each}",
            writes: &[None, Some("@{x}"), None],
            right: "@for (string x of xs; key x) { <li>@{x}</li> }",
        },
        told("«{»@html text}", "@{text}"),
    ]);
}
