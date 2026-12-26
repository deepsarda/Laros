//! "One of the wrong kind closes the bracket it was typed for, when no bracket of its own kind is
//! open" (Compiler → 10. The front end → The parser → Recovery, rule 2). So the tree is the one
//! of the text with the right closer there.

use laros_diagnostics::messages::{S021, S022, S144};

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_errors, at, check, diag};

/// The error at the `nth` `found` of `input`, typed to close an `open`.
fn wrong_kind(input: &str, open: char, found: &str, nth: usize) -> Diag {
    let close = match open {
        '(' => ")",
        '[' => "]",
        _ => "}",
    };
    let its_open = match found {
        ")" => "(",
        "]" => "[",
        _ => "{",
    };
    diag(
        S144 {
            open: open.to_string(),
            right: close,
            wrong: found,
            other: its_open,
        },
        at(input, found, nth),
        found,
    )
    .not_safe(close)
}

/// Each `(broken, open, found, nth, meant)`: the `nth` `found` of `broken` closes an `open`, so
/// it's a token of the node that opened, as the right closer would be.
fn assert_closes(entry: Entry, cases: &[(&str, char, &str, usize, &str)]) {
    for (broken, open, found, nth, meant) in cases {
        let expected = wrong_kind(broken, *open, found, *nth);
        let place = expected.at.start;
        assert_reads_as(entry, broken, meant, &[], &[expected]);

        let root = check(entry, broken).root();
        let closer = root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .find(|token| usize::from(token.text_range().start()) == place)
            .expect("the closer is a token of its own");
        let opened = closer.parent().is_some_and(|node| {
            node.children_with_tokens()
                .filter_map(|element| element.into_token())
                .any(|token| token.text() == open.to_string())
        });
        assert!(
            opened,
            "the closer of {broken:?} is outside its bracket's node"
        );
    }
}

#[test]
fn it_closes_a_list_a_call_an_index_or_parentheses_and_the_value_goes_on() {
    assert_closes(
        Entry::Body,
        &[
            ("x = [1, 2)\nc()\n", '[', ")", 0, "x = [1, 2]\nc()\n"),
            (
                "x = [1, 2).length + 1\nc()\n",
                '[',
                ")",
                0,
                "x = [1, 2].length + 1\nc()\n",
            ),
            ("x = [1, )\nc()\n", '[', ")", 0, "x = [1, ]\nc()\n"),
            ("x = [)\nc()\n", '[', ")", 0, "x = []\nc()\n"),
            ("f(a]\nc()\n", '(', "]", 0, "f(a)\nc()\n"),
            ("f(a, b] + 1\nc()\n", '(', "]", 0, "f(a, b) + 1\nc()\n"),
            ("f(]\nc()\n", '(', "]", 0, "f()\nc()\n"),
            ("x = (1 + 2]\nc()\n", '(', "]", 0, "x = (1 + 2)\nc()\n"),
            ("x = l[0)\nc()\n", '[', ")", 0, "x = l[0]\nc()\n"),
            ("x = l[0) + 1\nc()\n", '[', ")", 0, "x = l[0] + 1\nc()\n"),
            (
                "s = \"a @{[1, 2)} c\"\nd()\n",
                '[',
                ")",
                0,
                "s = \"a @{[1, 2]} c\"\nd()\n",
            ),
        ],
    );
}

#[test]
fn it_closes_a_list_over_lines() {
    assert_closes(
        Entry::Body,
        &[
            (
                "l = [\n  1,\n  2\n)\nc()\n",
                '[',
                ")",
                0,
                "l = [\n  1,\n  2\n]\nc()\n",
            ),
            (
                "f(\n  1,\n  2]\nc()\n",
                '(',
                "]",
                0,
                "f(\n  1,\n  2)\nc()\n",
            ),
        ],
    );
}

#[test]
fn it_closes_a_map_and_a_list_inside_one() {
    assert_closes(
        Entry::Body,
        &[
            (
                "Map<string, number> m = { \"b\": 1 ]\nc()\n",
                '{',
                "]",
                0,
                "Map<string, number> m = { \"b\": 1 }\nc()\n",
            ),
            (
                "m = { \"a\": [1, 2), \"b\": 3 }\nc()\n",
                '[',
                ")",
                0,
                "m = { \"a\": [1, 2], \"b\": 3 }\nc()\n",
            ),
            (
                "m = { \"a\": (1 + 2], \"b\": 3 }\nc()\n",
                '(',
                "]",
                0,
                "m = { \"a\": (1 + 2), \"b\": 3 }\nc()\n",
            ),
        ],
    );
}

#[test]
fn it_closes_a_header_and_the_body_stays() {
    assert_closes(
        Entry::Body,
        &[
            (
                "if (a] { b() }\nc()\n",
                '(',
                "]",
                0,
                "if (a) { b() }\nc()\n",
            ),
            (
                "while (a] { b() }\nc()\n",
                '(',
                "]",
                0,
                "while (a) { b() }\nc()\n",
            ),
            (
                "number n = match (s) {\n  Box(w] => 3\n  _ => 4\n}\nc()\n",
                '(',
                "]",
                0,
                "number n = match (s) {\n  Box(w) => 3\n  _ => 4\n}\nc()\n",
            ),
        ],
    );
}

#[test]
fn it_closes_a_functions_parameters_and_a_list_in_an_insertion() {
    assert_closes(
        Entry::File,
        &[
            (
                "function void g(number a] {\n  c()\n}\nfunction void h() { }\n",
                '(',
                "]",
                0,
                "function void g(number a) {\n  c()\n}\nfunction void h() { }\n",
            ),
            (
                "component A() {\n  <p>@{[1, 2)}</p>\n  <b>x</b>\n}\n",
                '[',
                ")",
                1,
                "component A() {\n  <p>@{[1, 2]}</p>\n  <b>x</b>\n}\n",
            ),
        ],
    );
}

fn extra(input: &str, closer: &'static str, nth: usize) -> Diag {
    let open = if closer == ")" { "(" } else { "[" };
    diag(
        S022 {
            close: closer,
            open,
        },
        at(input, closer, nth),
        closer,
    )
    .with_its_edit(Entry::Body, input)
}

/// A block with a `}` of its own, or with lines of its own below, is closed by neither: the
/// closer after its statement is one too many, and "the text after it is read as if it weren't
/// there".
#[test]
fn it_is_one_too_many_in_a_block_that_goes_on_or_closes_itself() {
    for (input, meant) in [
        ("if (a) { g() ) }\nh()\n", "if (a) { g()  }\nh()\n"),
        ("if (a) { g() ) h() }\nb()\n", "if (a) { g(); h() }\nb()\n"),
        (
            "if (a) { g() )\n  h()\n}\nb()\n",
            "if (a) { g()\n  h()\n}\nb()\n",
        ),
        (
            "if (a) {\n  g())\n  h()\n}\nb()\n",
            "if (a) {\n  g()\n  h()\n}\nb()\n",
        ),
    ] {
        assert_reads_as(Entry::Body, input, meant, &[")"], &[extra(input, ")", 2)]);
    }
}

/// A block over lines closes with its own `}` only: a closer of the wrong kind on a line of its
/// own is one too many, wherever that `}` is.
#[test]
fn it_never_closes_a_block_over_lines() {
    for (input, closer, nth, meant) in [
        (
            "if (a) {\n  g()\n)\n  h()\n}\nb()\n",
            ")",
            2,
            "if (a) {\n  g()\n  h()\n}\nb()\n",
        ),
        (
            "while (a) {\n  g()\n  ]\n}\nb()\n",
            "]",
            0,
            "while (a) {\n  g()\n}\nb()\n",
        ),
        (
            "f(() => {\n  g()\n]\n  h()\n})\nb()\n",
            "]",
            0,
            "f(() => {\n  g()\n  h()\n})\nb()\n",
        ),
    ] {
        assert_reads_as(
            Entry::Body,
            input,
            meant,
            &[closer],
            &[extra(input, closer, nth)],
        );
    }
}

/// With no `}` at all, the block is never closed either, which is a mistake of its own. On one line it's the
/// one that's shown.
#[test]
fn it_leaves_a_block_with_no_closer_never_closed() {
    for (input, closer, nth) in [
        ("if (a) {\n  g()\n)\nh()\n", ")", 2),
        ("if (a) { g() )\nh()\n", ")", 2),
        ("while (a) { g(); b() ]\nh()\n", "]", 0),
    ] {
        let never_closed = diag(S021::Brace {}, at(input, "{", 0), "{");
        let place = at(input, closer, nth);
        let one_too_many = diag(
            S022 {
                close: closer,
                open: if closer == ")" { "(" } else { "[" },
            },
            place.clone(),
            closer,
        );
        let is_on_one_line = !input.starts_with("if (a) {\n");
        // The space before the closer goes with it.
        let one_too_many = if is_on_one_line {
            one_too_many.not_safe_over(place.start - 1..place.end, "")
        } else {
            one_too_many.not_safe("")
        };
        let found = [never_closed, one_too_many];
        let shown = if is_on_one_line { 1 } else { 2 };
        let checked = assert_errors(Entry::Body, input, &found[..shown]);
        assert_eq!(checked.found, found, "all in {input:?}");
    }
}

/// With a bracket of its own kind open, a closer closes that one, and the bracket inside it is
/// the one never closed: "an unclosed `(` met by an outer block's `}` closes there, with an error
/// at the `(`".
#[test]
fn it_closes_the_bracket_of_its_own_kind_when_one_is_open() {
    for (input, open, nth, close, meant) in [
        ("x = f([1, 2)\ng()\n", "[", 0, "]", "x = f([1, 2])\ng()\n"),
        ("x = [f(1, 2]\ng()\n", "(", 0, ")", "x = [f(1, 2)]\ng()\n"),
        (
            "f(() => { g(1 })\ng()\n",
            "(",
            2,
            ")",
            "f(() => { g(1) })\ng()\n",
        ),
    ] {
        // It's missing where the two texts part.
        let both = input.bytes().zip(meant.bytes());
        let end = both.take_while(|(written, meant)| written == meant).count();
        let never_closed = diag(S021::Bracket { open, close }, at(input, open, nth), open)
            .safe_over(end..end, close);
        assert_reads_as(Entry::Body, input, meant, &[], &[never_closed]);
    }
}
