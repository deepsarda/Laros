//! `; key item.id`, with another word in the place of `key`: Angular's `track`, or `key` itself with
//! a slip (Language specification → Statements, the grammar of `for`: `"for" "(" … [ ";" "key"
//! Expression ] ")"`). It's one error, which writes `key`, and the value after it is still the key: so
//! the loop has no second error for having none, and the rest reads as usual.

use laros_diagnostics::Code;

use crate::reads_as::{assert_reads_as, assert_reads_as_without, lose};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `word`, which stands where a `key` goes.
fn no_key(input: &str, word: &str, nth: usize) -> Diag {
    diag(
        Code::S020,
        at(input, word, nth),
        word,
        &format!("expected `key`, found `{word}`"),
        "Write `key` instead.",
    )
}

/// A loop in markup, with `header` for its key.
fn rows(header: &str) -> String {
    format!("<ul>@for (Row r of rows; {header}) {{ <li>a</li> }}</ul>\n<p>b</p>\n")
}

/// Takes the `key` out of a loop's outline, which the broken one has in no other form.
fn lose_key(lines: &mut [String]) {
    lose(lines, 0, "FOR_KEY key", "key");
}

#[test]
fn another_word_for_key_is_one_error_and_its_value_is_the_key() {
    for (written, word, skipped, meant) in [
        ("track r.id", "track", "track", "key r.id"),
        ("kye r.id", "kye", "kye", "key r.id"),
        ("Key r.id", "Key", "Key", "key r.id"),
        ("trackBy r.id", "trackBy", "trackBy", "key r.id"),
        ("by r", "by", "by", "key r"),
        ("id f(r.id, 1).a", "id", "id", "key f(r.id, 1).a"),
        // With a sign after it, as in Vue, Svelte and a tag's attribute.
        ("track: r.id", "track", "track:", "key r.id"),
        ("track = r.id", "track", "track =", "key r.id"),
    ] {
        let input = rows(written);
        assert_reads_as_without(
            |lines| lose_key(lines),
            Entry::Content,
            &input,
            &rows(meant),
            &[skipped],
            &[no_key(&input, word, 0)],
        );
    }
}

#[test]
fn it_is_the_same_in_a_plain_for() {
    assert_reads_as_without(
        |lines| lose_key(lines),
        Entry::Body,
        "for (Row r of rows; track r.id) { a() }\nb()\n",
        "for (Row r of rows; key r.id) { a() }\nb()\n",
        &["track"],
        &[no_key(
            "for (Row r of rows; track r.id) { a() }\nb()\n",
            "track",
            0,
        )],
    );
}

#[test]
fn a_sign_after_key_is_one_error_and_its_value_is_the_key() {
    for (written, sign) in [("key=r.id", "="), ("key: r.id", ":")] {
        let input = rows(written);
        assert_reads_as(
            Entry::Content,
            &input,
            &rows("key r.id"),
            &[sign],
            &[diag(
                Code::S020,
                at(&input, sign, 0),
                sign,
                &format!("expected a value, found `{sign}`"),
                &format!("Remove `{sign}`, or write a value in its place."),
            )],
        );
    }
}

#[test]
fn the_trees_of_loops_with_another_word_for_key() {
    let input = concat!(
        "<ul>@for (Row r of rows; track r.id) { <li>a</li> }</ul>\n",
        "<ul>\n",
        "  @for (\n",
        "    Row r of rows;\n",
        "    kye r.id\n",
        "  ) {\n",
        "    <li>b</li>\n",
        "  }\n",
        "</ul>\n",
        "<p>c</p>\n",
    );
    assert_parse(
        "loops_with_another_word_for_key",
        Entry::Content,
        input,
        &[no_key(input, "track", 0), no_key(input, "kye", 0)],
    );
}
