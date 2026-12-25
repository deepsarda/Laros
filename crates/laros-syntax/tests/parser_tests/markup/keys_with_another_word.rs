//! `; key item.id`, with another word in the place of `key`: Angular's `track`, or `key` itself with
//! a slip (Language specification → Statements, the grammar of `for`: `"for" "(" … [ ";" "key"
//! Expression ] ")"`). It's one error, which writes `key`, and the value after it is still the key: so
//! the loop has no second error for having none, and the rest reads as usual.

use laros_diagnostics::{Arg, NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::reads_as::{assert_reads_as, assert_reads_as_without, lose, without_trivia};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at `word`, which stands where a `key` goes.
fn no_key(input: &str, word: &str, nth: usize) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["key"]),
            found: NoteId::Quoted.with([word]),
            fix: NoteId::WriteInstead.with(["key"]),
        },
        at(input, word, nth),
        word,
    )
}

/// A loop in markup, with `header` for its key.
fn rows(header: &str) -> String {
    format!("<ul>@for (Row r of rows; {header}) {{ <li>a</li> }}</ul>\n<p>b</p>\n")
}

/// Loops with `§` for the key.
const LOOPS: [(Entry, &str); 3] = [
    (
        Entry::Content,
        "<ul>@for (Row r of rows; §) { <li>a</li> }</ul>\n<p>b</p>\n",
    ),
    (
        Entry::File,
        "component A() {\n  <ul>\n    @for (\n      Row r of rows;\n      §\n    ) {\n      <li>a</li>\n    }\n  </ul>\n}\nnumber n = 1\n",
    ),
    (Entry::Body, "for (Row r of rows; §) { a() }\nb()\n"),
];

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

/// Angular's `track` may have the key in parentheses, and then the advice has the whole key without
/// them: `key(r.id)` would look like a call.
#[test]
fn a_track_with_its_key_in_parentheses_is_one_error_that_writes_the_key_without_them() {
    for (written, key) in [
        ("track(r.id)", "r.id"),
        ("track (r.id)", "r.id"),
        ("track( r.id )", "r.id"),
        ("track(r)", "r"),
        ("track(f(r.id, 1).a)", "f(r.id, 1).a"),
        ("track(r.a ?? r.b)", "r.a ?? r.b"),
        ("track((r.a + r.b) * 2)", "(r.a + r.b) * 2"),
        // The `)` of a text closes nothing.
        ("track(\"a)\" + r.id)", "\"a)\" + r.id"),
    ] {
        for (entry, place) in LOOPS {
            let input = place.replace('§', written);
            let meant = place.replace('§', &written.replace("track", "key"));
            assert_reads_as_without(
                |lines| lose_key(lines),
                entry,
                &input,
                &meant,
                &["track"],
                &[Diag {
                    at: at(&input, written, 0),
                    text: written.to_owned(),
                    fix: format!("Write `key {key}` instead."),
                    ..no_key(&input, "track", 0)
                }],
            );
        }
    }
}

/// The header's own `)` may be left out as well: a run of broken text is one error.
#[test]
fn a_track_with_its_key_in_parentheses_in_a_header_left_open_is_one_error() {
    for (written, key) in [
        ("track(r.id)", "r.id"),
        ("track (r)", "r"),
        ("track(\"a)\" + r.id)", "\"a)\" + r.id"),
    ] {
        let input = format!("<ul>@for (Row r of rows; {written} {{ <li>a</li> }}</ul>\n<p>b</p>\n");
        assert_reads_as_without(
            |lines| lose_key(lines),
            Entry::Content,
            &input,
            &rows(&written.replace("track", "key")),
            &["track"],
            &[Diag {
                at: at(&input, written, 0),
                text: written.to_owned(),
                fix: format!("Write `key {key}` instead."),
                ..no_key(&input, "track", 0)
            }],
        );
    }
}

/// Where the parentheses hold only a part of the key, they are the key's own, and `track` alone is
/// the error.
#[test]
fn a_track_with_parentheses_around_a_part_of_its_key_is_one_error_at_the_word() {
    for written in [
        "track (r.a) + r.b",
        "track(r).id",
        "track (r.a + 1) * 2",
        "track (r.a) == (r.b)",
        "track(r.rows)[0]",
    ] {
        for (entry, place) in LOOPS {
            let input = place.replace('§', written);
            let meant = place.replace('§', &written.replace("track", "key"));
            assert_reads_as_without(
                |lines| lose_key(lines),
                entry,
                &input,
                &meant,
                &["track"],
                &[no_key(&input, "track", 0)],
            );
        }
    }
}

/// `key` takes any value, so one in parentheses, and a call of a function that's named `track`.
#[test]
fn a_key_in_parentheses_and_a_call_of_a_function_named_track_are_keys() {
    for (key, meant) in [
        ("key(r.id)", "key (r.id)"),
        ("key(r).id", "key (r).id"),
        ("key track(r.id)", "key\n    track(r.id)"),
        ("key track", "key\n    track"),
        ("key track.id", "key\n    track.id"),
    ] {
        for (entry, place) in LOOPS {
            let input = place.replace('§', key);
            let checked = check(entry, &input);
            let spaced = check(entry, &place.replace('§', meant));
            assert_eq!(checked.diags, [], "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()),
                without_trivia(&spaced.root()),
                "{input:?}"
            );
            assert_eq!(checked.count(SyntaxKind::FOR_KEY), 1, "{input:?}");
        }
    }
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
                S020 {
                    expected: NoteId::AValue,
                    found: NoteId::Quoted.with([sign]),
                    fix: NoteId::RemoveOrWriteInItsPlace
                        .with([NoteId::Quoted.with([sign]), Arg::from(NoteId::AValue)]),
                },
                at(&input, sign, 0),
                sign,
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

#[test]
fn the_trees_of_loops_with_their_key_in_parentheses() {
    let input = concat!(
        "<ul>@for (Row r of rows; track(r.id)) { <li>a</li> }</ul>\n",
        "<ul>@for (Row r of rows; track (r.a) + r.b) { <li>b</li> }</ul>\n",
        "<ul>@for (Row r of rows; key(r.id)) { <li>c</li> }</ul>\n",
        "<ul>@for (Row r of rows; key track(r.id)) { <li>d</li> }</ul>\n",
    );
    let whole = at(input, "track(r.id)", 0);
    assert_parse(
        "loops_with_their_key_in_parentheses",
        Entry::Content,
        input,
        &[
            Diag {
                at: whole,
                text: "track(r.id)".to_owned(),
                fix: "Write `key r.id` instead.".to_owned(),
                ..no_key(input, "track", 0)
            },
            no_key(input, "track", 1),
        ],
    );
}
