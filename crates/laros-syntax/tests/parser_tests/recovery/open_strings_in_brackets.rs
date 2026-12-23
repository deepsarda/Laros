//! A string left open swallows the rest of its line, the closers in it too. "What a broken string
//! swallowed ends at that line too, with no error of its own, since the string's error is the
//! one: … each bracket opened on that line, as in `log.info("abc)`" (Compiler → 10. The front end
//! → The parser → Recovery, rule 3). So the tree is the one of the text with its quote written.

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `nth` `"` of `input`, whose string its line ends.
pub(super) fn left_open(input: &str, nth: usize) -> Diag {
    diag(
        Code::S007,
        at(input, "\"", nth),
        "\"",
        "this string isn't closed before the end of its line",
        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
    )
}

/// Each `(broken, nth, meant)`: the string at the `nth` quote is the one error.
pub(super) fn assert_one_open(entry: Entry, cases: &[(&str, usize, &str)]) {
    for (broken, nth, meant) in cases {
        assert_reads_as(entry, broken, meant, &[], &[left_open(broken, *nth)]);
    }
}

#[test]
fn brackets_opened_on_its_line_end_there_with_no_error() {
    assert_one_open(
        Entry::Body,
        &[
            ("log.info(\"abc)\nc()\n", 0, "log.info(\"abc\")\nc()\n"),
            ("f(g(\"abc))\nc()\n", 0, "f(g(\"abc\"))\nc()\n"),
            ("f([1, \"abc])\nc()\n", 0, "f([1, \"abc\"])\nc()\n"),
            (
                "f({ \"a\": \"abc })\nc()\n",
                2,
                "f({ \"a\": \"abc\" })\nc()\n",
            ),
            (
                "x = U { a: \"abc }\nc()\n",
                0,
                "x = U { a: \"abc\" }\nc()\n",
            ),
            ("x = (a + \"abc)\nc()\n", 0, "x = (a + \"abc\")\nc()\n"),
            (
                "number n = f(\"abc) + 1\nc()\n",
                0,
                "number n = f(\"abc\")\nc()\n",
            ),
        ],
    );
}

/// A bracket opened on an earlier line isn't the string's: it closes where it's written.
#[test]
fn brackets_opened_above_its_line_close_at_their_own_closers() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "f(\n  \"abc,\n  2\n)\nc()\n",
                0,
                "f(\n  \"abc\",\n  2\n)\nc()\n",
            ),
            (
                "f(\n  g(\"abc),\n  2\n)\nc()\n",
                0,
                "f(\n  g(\"abc\"),\n  2\n)\nc()\n",
            ),
            (
                "l = [\n  \"abc,\n  \"def\"\n]\nc()\n",
                0,
                "l = [\n  \"abc\",\n  \"def\"\n]\nc()\n",
            ),
        ],
    );
}

/// Each block that opened and closed on the string's line, whose `}` it swallowed.
#[test]
fn blocks_opened_on_its_line_end_there_with_no_error() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "function void g() { log.info(\"abc) }\nc()\n",
                0,
                "function void g() { log.info(\"abc\") }\nc()\n",
            ),
            (
                "run(() => { log.info(\"abc) })\nc()\n",
                0,
                "run(() => { log.info(\"abc\") })\nc()\n",
            ),
            (
                "if (a) { f(\"abc) }\nc()\n",
                0,
                "if (a) { f(\"abc\") }\nc()\n",
            ),
        ],
    );
    assert_one_open(
        Entry::File,
        &[(
            "record R { string a = \"abc }\nrecord T { string b }\n",
            0,
            "record R { string a = \"abc\" }\nrecord T { string b }\n",
        )],
    );
}

/// "A list goes on when the line after plainly continues it, as after a trailing `,`: `f("abc,`
/// above `b)` is the string's one error, and the `)` closes the call."
#[test]
fn a_list_goes_on_below_a_string_that_swallowed_its_comma() {
    assert_one_open(
        Entry::Body,
        &[
            ("f(\"abc,\n  b)\nc()\n", 0, "f(\"abc\",\n  b)\nc()\n"),
            ("x = f(\"abc,\nb)\nc()\n", 0, "x = f(\"abc\",\nb)\nc()\n"),
            (
                "f(g(\"abc,\n  b, d), [1, 2])\nc()\n",
                0,
                "f(g(\"abc\",\n  b, d), [1, 2])\nc()\n",
            ),
            (
                "l = [\"abc,\n  \"d\",\n  \"e\"]\nc()\n",
                0,
                "l = [\"abc\",\n  \"d\",\n  \"e\"]\nc()\n",
            ),
            (
                "x = f([\"abc,\n\"d\"], 2)\nc()\n",
                0,
                "x = f([\"abc\",\n\"d\"], 2)\nc()\n",
            ),
            (
                "m = { \"a\": \"abc,\n  \"b\": 2 }\nc()\n",
                2,
                "m = { \"a\": \"abc\",\n  \"b\": 2 }\nc()\n",
            ),
            ("f(\"abc\n  , b)\nc()\n", 0, "f(\"abc\"\n  , b)\nc()\n"),
            ("f(\"abc\n)\nc()\n", 0, "f(\"abc\"\n)\nc()\n"),
        ],
    );
    assert_one_open(
        Entry::File,
        &[(
            "function void g(string a = \"abc,\n  number b) {\n  c()\n}\nfunction void h() { }\n",
            0,
            "function void g(string a = \"abc\",\n  number b) {\n  c()\n}\nfunction void h() { }\n",
        )],
    );
}

#[test]
fn two_open_strings_in_a_list_that_goes_on_are_two_errors() {
    let broken = "f(\"abc,\n  \"d,\n  b)\nc()\n";
    assert_reads_as(
        Entry::Body,
        broken,
        "f(\"abc\",\n  \"d\",\n  b)\nc()\n",
        &[],
        &[left_open(broken, 0), left_open(broken, 1)],
    );
    let apart = "f(\"abc\ng(\"d\nc()\n";
    assert_reads_as(
        Entry::Body,
        apart,
        "f(\"abc\")\ng(\"d\")\nc()\n",
        &[],
        &[left_open(apart, 0), left_open(apart, 1)],
    );
}

/// The line below isn't the list's when it starts a statement, so the call ends with the string.
#[test]
fn a_statement_below_a_call_the_string_never_let_close_is_a_statement() {
    assert_one_open(
        Entry::Body,
        &[
            ("f(\"abc,\nc()\n", 0, "f(\"abc\")\nc()\n"),
            ("f(\"abc\nx = g(b)\nc()\n", 0, "f(\"abc\")\nx = g(b)\nc()\n"),
            (
                "x = f(\"abc,\ng(b)\nc()\n",
                0,
                "x = f(\"abc\")\ng(b)\nc()\n",
            ),
            (
                "x = f(\"abc,\nnumber z = 2\nc()\n",
                0,
                "x = f(\"abc\")\nnumber z = 2\nc()\n",
            ),
            (
                "f(\"abc,\nif (a) {\nb()\n}\nc()\n",
                0,
                "f(\"abc\")\nif (a) {\nb()\n}\nc()\n",
            ),
        ],
    );
}

/// What the string swallowed is text, whatever it looks like: no bracket was opened before it.
#[test]
fn text_that_looks_like_code_opens_nothing() {
    assert_one_open(
        Entry::Body,
        &[
            (
                "string s = \"use {\nc()\n",
                0,
                "string s = \"use {\"\nc()\n",
            ),
            (
                "string s = \"f(x) {\nc()\n",
                0,
                "string s = \"f(x) {\"\nc()\n",
            ),
            (
                "string s = \"x => {\nc()\n",
                0,
                "string s = \"x => {\"\nc()\n",
            ),
            (
                "string s = \"a) } else {\nc()\n",
                0,
                "string s = \"a) } else {\"\nc()\n",
            ),
        ],
    );
}

/// `S043`, the error of a string in single quotes, covers what an open one swallowed.
#[test]
fn a_single_quoted_string_left_open_ends_its_brackets_the_same_way() {
    for (broken, written, meant) in [
        ("log.info('abc)\nc()\n", "'abc)", "log.info(\"abc\")\nc()\n"),
        ("f('abc,\n  b)\nc()\n", "'abc,", "f(\"abc\",\n  b)\nc()\n"),
        (
            "if (a == 'abc) {\n  b()\n}\nc()\n",
            "'abc) {",
            "if (a == \"abc\") {\n  b()\n}\nc()\n",
        ),
    ] {
        let expected = diag(
            Code::S043,
            at(broken, written, 0),
            written,
            &format!("strings use double quotes, and {written} uses single ones"),
            "Write it between double quotes, closed where the string ends.",
        );
        assert_reads_as(Entry::Body, broken, meant, &[], &[expected]);
    }
}

/// What the string's line held after it has no node: a map entry's value, a start tag's end and an
/// element's closing tag ("a quoted attribute value, a start tag, its element when no closing tag
/// for it stands on a later line").
#[test]
fn a_map_entry_or_an_element_it_swallowed_the_rest_of_ends_with_it() {
    for (name, entry, input) in [
        (
            "string_left_open_as_a_maps_key",
            Entry::Body,
            "m = {\n  \"abc: 1,\n  \"d\": 2\n}\nc()\n",
        ),
        (
            "string_left_open_in_an_insertion",
            Entry::File,
            "component A() {\n  <p>@{f(\"abc)}</p>\n  <p>x</p>\n}\n",
        ),
        (
            "string_left_open_in_an_attributes_code",
            Entry::File,
            "component A() {\n  <p on:click=@{() => f(\"abc)}>a</p>\n  <p>x</p>\n}\n",
        ),
    ] {
        assert_parse(name, entry, input, &[left_open(input, 0)]);
    }
}
