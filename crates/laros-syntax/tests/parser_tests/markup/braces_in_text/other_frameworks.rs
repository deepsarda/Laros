//! What React and Svelte write in braces beside a value: a tag behind a condition, a choice, a list and a
//! comment. Laros has a form of its own for each, so each has a row in the table of words, and is marked over
//! all of its braces: "What's marked is what the first line talks about" (docs/errors.md → What an error looks
//! like). Any other code in braces has the message with every meaning ([`values`](super::values)).
//!
//! Svelte's blocks are in [`blocks_of_svelte`](super::blocks_of_svelte).

use super::{assert_in_every_place, form, forms, told};

/// `&&` between a condition and what it shows, and React's lists.
const CONDITION: &[&str; 1] = &["{… && …}"];
const CHOICE: &[&str; 1] = &["{… ? … : …}"];
const COMMENT: &[&str; 1] = &["{/* … */}"];

#[test]
fn a_tag_behind_a_condition_in_braces_is_one_error_over_the_braces() {
    assert_in_every_place(&[
        form(
            CONDITION,
            "«{open && <p>Hi</p>}»",
            "@if (open) { <p>Hi</p> }",
        ),
        form(CONDITION, "«{open && <br />}»", "@if (open) { <br /> }"),
        form(CONDITION, "«{ open && <br> }»", "@if (open) { <br> }"),
        form(
            CONDITION,
            "«{open && (\n  <p>Hi</p>\n)}»",
            "@if (open) {\n  <p>Hi</p>\n}",
        ),
        form(
            CONDITION,
            "a «{!open && <b>b</b>}» c",
            "a @if (!open) { <b>b</b> } c",
        ),
        // The last `&&` stands before what's shown.
        form(
            CONDITION,
            "«{open && late && <p>Hi</p>}»",
            "@if (open && late) { <p>Hi</p> }",
        ),
        form(
            CONDITION,
            "«{(open || late) && <p>Hi</p>}»",
            "@if (open || late) { <p>Hi</p> }",
        ),
    ]);
}

#[test]
fn a_choice_in_braces_is_one_error_over_the_braces() {
    assert_in_every_place(&[
        form(CHOICE, "«{open ? a : b}»", "@{if (open) a else b}"),
        form(
            CHOICE,
            "«{open ? \"a\" : \"b\"}»",
            "@{if (open) \"a\" else \"b\"}",
        ),
        form(
            CHOICE,
            "«{open ? <b>a</b> : <i>b</i>}»",
            "@if (open) { <b>a</b> } else { <i>b</i> }",
        ),
        form(
            CHOICE,
            "«{open ? (\n  <b>a</b>\n) : (\n  <i>b</i>\n)}»",
            "@if (open) {\n  <b>a</b>\n} else {\n  <i>b</i>\n}",
        ),
        form(
            CHOICE,
            "«{open ? <b>a</b> : null}»",
            "@if (open) { <b>a</b> }",
        ),
        // The choice is what's left when both signs stand there, and when it holds a list.
        form(
            CHOICE,
            "«{open && late ? <b>a</b> : <i>b</i>}»",
            "@if (open && late) { <b>a</b> } else { <i>b</i> }",
        ),
        form(
            CHOICE,
            "«{open ? xs.map((x) => <li>one</li>) : null}»",
            "@if (open) { for (string x of xs; key x) { <li>one</li> } }",
        ),
    ]);
}

#[test]
fn a_list_in_braces_is_one_error_over_the_braces() {
    assert_in_every_place(&[
        form(
            CONDITION,
            "«{xs.map((x) => <li>one</li>)}»",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
        form(
            CONDITION,
            "«{xs.map(x => <li>one</li>)}»",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
        form(
            CONDITION,
            "«{xs.map((x) => { return <li>one</li> })}»",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
        form(
            CONDITION,
            "«{xs.length > 0 && xs.map((x) => <li>one</li>)}»",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
        form(
            CONDITION,
            "«{xs.filter((x) => x.open).map((x) => <li>one</li>)}»",
            "@for (Item x of xs.filter((Item x) => x.open); key x.id) { <li>one</li> }",
        ),
    ]);
}

/// What the tags in the braces show is page text as well, so a name in braces there is a mistake of
/// its own, with its own quick fix. It shows once the list is written as Laros has it: on the same line, the
/// list's error comes first, and over several, it "also stands for the errors inside it".
#[test]
fn a_name_in_braces_in_what_a_list_or_a_condition_shows_is_a_mistake_beside_it() {
    assert_in_every_place(&[
        forms(
            CONDITION,
            "«{xs.map((x) => <li>«{x}»</li>)}»",
            &[None, Some("@{x}")],
            "@for (string x of xs; key x) { <li>@{x}</li> }",
        ),
        forms(
            CONDITION,
            "«{xs.map((x) => (\n  <li>«{x.name}»: «{x.price}»</li>\n))}»",
            &[None, Some("@{x.name}"), Some("@{x.price}")],
            "@for (Item x of xs; key x.id) {\n  <li>@{x.name}: @{x.price}</li>\n}",
        ),
        forms(
            CONDITION,
            "«{open && <p>Hi «{name}»</p>}»",
            &[None, Some("@{name}")],
            "@if (open) { <p>Hi @{name}</p> }",
        ),
        forms(
            CHOICE,
            "«{open ? <b>«{a}»</b> : <i>«{b}»</i>}»",
            &[None, Some("@{a}"), Some("@{b}")],
            "@if (open) { <b>@{a}</b> } else { <i>@{b}</i> }",
        ),
    ]);
}

/// "Inside markup a comment is `<!-- -->`" too. The braces go with it.
#[test]
fn a_comment_in_braces_is_one_error_whose_quick_fix_writes_laross() {
    assert_in_every_place(&[
        forms(
            COMMENT,
            "«{/* a comment */}»",
            &[Some("<!-- a comment -->")],
            "<!-- a comment -->",
        ),
        forms(
            COMMENT,
            "a «{/* a comment */}» b",
            &[Some("<!-- a comment -->")],
            "a <!-- a comment --> b",
        ),
        // Markup that's switched off has no mistakes of its own.
        forms(
            COMMENT,
            "«{/* <p>{name}</p> */}»",
            &[Some("<!-- <p>{name}</p> -->")],
            "<!-- <p>{name}</p> -->",
        ),
        forms(
            COMMENT,
            "«{/* {open && <p>Hi</p>} */}»",
            &[Some("<!-- {open && <p>Hi</p>} -->")],
            "<!-- {open && <p>Hi</p>} -->",
        ),
        forms(
            COMMENT,
            "«{/*\n  one\n  two\n*/}»",
            &[Some("<!--\n  one\n  two\n-->")],
            "<!--\n  one\n  two\n-->",
        ),
        forms(
            &["{/* … */}", "{/* … */}"],
            "«{/* a */}» «{/* b */}»",
            &[Some("<!-- a -->"), Some("<!-- b -->")],
            "<!-- a --> <!-- b -->",
        ),
    ]);
}

/// A comment ends at its own `*/`: what stands behind it is no part of it, and neither is a `/*` of the text.
#[test]
fn only_a_whole_comment_alone_in_its_braces_is_written_as_one_of_laros() {
    assert_in_every_place(&[
        told("«{» /* a */ name /* b */ }", "@{name}"),
        forms(
            COMMENT,
            "image/* «{/* c */}» x",
            &[Some("<!-- c -->")],
            "image/* <!-- c --> x",
        ),
    ]);
}

/// The signs have to be the code's own. In a call or a list that's put together, they tell nothing of what's
/// shown, so the message is the one with every meaning, at the first brace.
#[test]
fn such_a_sign_inside_a_call_makes_no_condition_no_choice_and_no_list() {
    assert_in_every_place(&[
        told("«{»f(a && b)}", "@{f(a && b)}"),
        told(
            "«{»xs.map((x) => x.name).join(\", \")}",
            "@{xs.map((Item x) => x.name).join(\", \")}",
        ),
        told("«{»a || b}", "@{a || b}"),
        told("«{»name ?? \"x\"}", "@{name ?? \"x\"}"),
        told("«{»<b>a</b>}", "<b>a</b>"),
    ]);
}
