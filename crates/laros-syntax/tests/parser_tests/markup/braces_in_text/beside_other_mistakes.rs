//! Bare braces beside another mistake. One mistake has one error: braces that are only bare since
//! something else is wrong have none of their own, and those that are a second mistake have theirs.

use laros_diagnostics::Code;

use super::bare;
use crate::recovery::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, check, diag};

#[track_caller]
fn assert_errors(entry: Entry, input: &str, expected: &[Diag]) {
    assert_eq!(check(entry, input).diags, expected, "{input}");
}

/// The error at the only `tag`, which nothing closes.
fn never_closed(input: &str, tag: &str) -> Diag {
    diag(
        Code::S082,
        at(input, &format!("<{tag}"), 0),
        &format!("<{tag}"),
        &format!("<{tag}> is never closed"),
        &format!("Close it with `</{tag}>`."),
    )
}

/// The braces behind an element that's never closed may be the code's that comes after it: its own
/// closing tag is what's missing.
#[test]
fn braces_behind_a_tag_that_is_never_closed_are_told_once_it_is() {
    for text in ["Hello {name}", "if (a) { b }", "a } b"] {
        let input = format!("component C() {{\n  <p>{text}\n}}\nnumber n = 1\n");
        assert_errors(Entry::File, &input, &[never_closed(&input, "p")]);
    }
    let closed = "component C() {\n  <p>Hello {name}</p>\n}\nnumber n = 1\n";
    let braces = bare(closed, at(closed, "{name}", 0)).not_safe("@{name}");
    assert_errors(Entry::File, closed, &[braces]);
}

/// A `}` may close a `{` that's elsewhere, so behind another mistake of its element it has no error of
/// its own.
#[test]
fn a_closing_brace_alone_is_told_only_as_its_elements_first_mistake() {
    for (input, first) in [
        ("<p>a } b } c</p>", "}"),
        ("<p>{a + b}}</p>", "{"),
        ("<p>{ a } b }</p>", "{ a }"),
    ] {
        let error = bare(input, at(input, first, 0));
        let error = match first {
            "{ a }" => error.not_safe("@{a}"),
            _ => error,
        };
        assert_errors(Entry::Content, input, &[error]);
    }
    // With the first mended, the second is the first.
    for (input, nth) in [("<p>a \\} b } c</p>", 1), ("<p>@{a + b}}</p>", 1)] {
        assert_errors(Entry::Content, input, &[bare(input, at(input, "}", nth))]);
    }
    // One in another element isn't behind that mistake.
    let two = "<p>a } b</p>\n<p>c } d</p>";
    let expected = [0, 1].map(|nth| bare(two, at(two, "}", nth)));
    assert_errors(Entry::Content, two, &expected);
}

/// The block of an `@if` or an `@for` is code, and so it is where the parentheses before it hold a
/// mistake.
#[test]
fn the_block_behind_a_broken_header_has_no_error_of_its_own() {
    for input in [
        "<p>@if (a + ) { <b>b</b> } c</p>",
        "<p>@if (a + ) { <b>b</b> } else { <b>c</b> }</p>",
        "<p>@match (a + ) { A => <b>b</b> }</p>",
    ] {
        let expected = diag(
            Code::S065,
            behind_the_token_before(input, ")", 0),
            "",
            "a value is missing after `+`",
            "Write the value, or remove the `+`.",
        );
        assert_errors(Entry::Content, input, &[expected]);
    }
}

/// Without the end of a tag, what's read as text may be more of that tag.
#[test]
fn braces_behind_a_tag_that_isnt_whole_are_part_of_its_mistake() {
    let never_closed = "<p title=@{a>{b}</p>";
    let expected = diag(
        Code::S021,
        at(never_closed, "@{", 0),
        "@{",
        "this `@{` is never closed",
        "Close it with `}` where its code ends.",
    );
    assert_errors(Entry::Content, never_closed, &[expected]);

    let no_value = "<p><b title=>{b}</b></p>";
    let expected = diag(
        Code::S065,
        behind_the_token_before(no_value, ">", 1),
        "",
        "a value is missing after `=`",
        "Write the value, or remove the `=`.",
    );
    assert_errors(Entry::Content, no_value, &[expected]);

    let handler = "<p on:click=() => { save() }>x</p>";
    let expected = diag(
        Code::S120,
        at(handler, "()", 0),
        "()",
        "an attribute's value goes in double quotes, or in @{ } when it's code",
        "Write `on:click=@{() => …}`.",
    );
    assert_errors(Entry::Content, handler, &[expected]);
}

/// The block of an `else` belongs to the block before it, and so does what's wrong there.
#[test]
fn the_else_behind_a_broken_for_or_match_has_no_error_of_its_own() {
    let list = "<p>@for (string x in xs; key x) { <b>a</b> } else { c }</p>";
    let expected = diag(
        Code::S020,
        at(list, "in", 1),
        "in",
        "expected `of`, found `in`",
        "Remove `in`, or write `of` in its place.",
    );
    assert_errors(Entry::Content, list, &[expected]);

    let arms = "<p>@match (a) { A = <b>a</b> } else { c }</p>";
    let expected = diag(
        Code::S020,
        at(arms, "=", 0),
        "=",
        "expected `=>`, found `=`",
        "Add `=>` here.",
    );
    assert_errors(Entry::Content, arms, &[expected]);
}

#[test]
fn the_blocks_of_an_at_else_with_no_if_have_no_error_of_their_own() {
    for input in [
        "<p>hi @else { x }</p>",
        "<p>hi @else if (b) { y }</p>",
        "<p>hi @else if (b) { y } else { z }</p>",
    ] {
        let expected = diag(
            Code::S026,
            at(input, "@else", 0),
            "@else",
            "this @else doesn't follow an @if block, so there's nothing for it to continue",
            "Write `else` after the closing } of an @if, with no text between them. To show the text \"@else\", write `\\@else`.",
        );
        assert_errors(Entry::Content, input, &[expected]);
    }
}

/// Three mistakes, none of which comes from another.
#[test]
fn braces_beside_a_mistake_in_code_have_their_own_error() {
    let input = "<p title=@{a b}>\n  {name} and\n  @{c d}</p>\n";
    let two_values = |nth: usize, value: &str| {
        let start = at(input, "@{", nth).end + "a ".len();
        diag(
            Code::S067,
            start..start + 1,
            value,
            &format!(
                "`{value}` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does"
            ),
            &format!("Put `{value}` on a line of its own, or write `;` before it."),
        )
    };
    let braces = bare(input, at(input, "{name}", 0)).not_safe("@{name}");
    let expected = [two_values(0, "b"), braces, two_values(1, "d")];
    assert_errors(Entry::Content, input, &expected);
}

/// The whole tree, for the one way that a page with bare braces is read: they stay in its text.
#[test]
fn the_tree_of_bare_braces_has_them_in_the_text() {
    let input = concat!(
        "component C(string a, boolean b) {\n",
        "  <p>{a} is @{a}, and \\{ or \\} alone is right</p>\n",
        "  <ul>\n",
        "    @if (b) {\n",
        "      <li>}</li>\n",
        "    } else {\n",
        "      <li>{</li>\n",
        "    }\n",
        "    {xs.map((x) =>\n",
        "      <li>{x}</li>)}\n",
        "    if (b) { <li>c</li> }\n",
        "  </ul>\n",
        "}\n",
        "record Below { string s }\n",
    );
    let close = at(input, "<li>}", 0).end;
    let open = at(input, "<li>{", 0).end;
    let map = at(input, "{xs", 0).start;
    let expected = [
        bare(input, at(input, "{a}", 0)).not_safe("@{a}"),
        bare(input, close - 1..close),
        bare(input, open - 1..open),
        bare(input, map..map + 1),
        bare(input, at(input, "{x}", 0)).not_safe("@{x}"),
        bare(input, at(input, "if", 1)),
    ];
    assert_parse("bare_braces_in_text", Entry::File, input, &expected);
}
