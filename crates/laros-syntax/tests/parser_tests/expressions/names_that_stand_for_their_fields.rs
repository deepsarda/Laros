//! JavaScript's `{ id, title }`, where a name alone is a field and its value. A `FieldInit` and a
//! `MapEntry` of Laros are a name or a key, a `:` and a value (Language specification → Expressions
//! → Grammar), so it's one mistake however many names there are: one error at the first name with no
//! `:` after it, which writes all of the braces, `{ id: id, title: title }`. A field that's written
//! out stays as it is.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, diag};

/// Texts with `§` for braces that hold fields or entries.
pub(super) const PLACES: [(Entry, &str); 14] = [
    (Entry::Body, "save(§)\ny = 2\n"),
    (Entry::Body, "save(1, §, 2)\ny = 2\n"),
    (Entry::Body, "save(1, body: §)\ny = 2\n"),
    (Entry::Body, "x = §\ny = 2\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = [§, 1]\ny = 2\n"),
    (Entry::Body, "g(() => (§))\ny = 2\n"),
    (Entry::Body, "x = Todo §\ny = 2\n"),
    (Entry::Body, "save(Todo §, 1)\ny = 2\n"),
    (Entry::Body, "return Ok(Todo §)\n"),
    (Entry::Content, "<Card data=@{§} />\n<i>z</i>\n"),
    (Entry::Content, "<p>@{g(§)}</p>\n<i>z</i>\n"),
    (Entry::Content, "<p>@{show(Todo §)}</p>\n<i>z</i>\n"),
    (
        Entry::File,
        "function void f(string id, string title) {\n  save(§)\n}\nrecord R { string s }\n",
    ),
];

/// The braces, with `¦` before the first name that has no `:`, and before the token that stands where that
/// goes, and what Laros has for them.
#[rustfmt::skip]
const BRACES: [(&str, &str); 10] = [
    ("{ ¦id¦, title }", "{ id: id, title: title }"),
    ("{ ¦id¦, title, done }", "{ id: id, title: title, done: done }"),
    ("{ ¦id ¦}", "{ id: id }"),
    ("{ id: 1, ¦title ¦}", "{ id: 1, title: title }"),
    ("{ ¦id¦, title: \"a\" }", "{ id: id, title: \"a\" }"),
    ("{ id: 1, ¦title¦, done: true }", "{ id: 1, title: title, done: true }"),
    ("{ ¦id¦, title: t.name, done }", "{ id: id, title: t.name, done: done }"),
    ("{ id: g(1, 2), ¦title ¦}", "{ id: g(1, 2), title: title }"),
    ("{ id: \"a, b\", ¦title ¦}", "{ id: \"a, b\", title: title }"),
    ("{ at: Point { x: 1 }, ¦title¦, done }", "{ at: Point { x: 1 }, title: title, done: done }"),
];

/// The error at `name`, which starts at `start` and has `found` after it. The specification has the code
/// to write, and leaves the rest of the error open.
pub(super) fn no_colon(start: usize, name: &str, found: &str, right: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with([":"]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::WriteInstead.with([right]),
        },
        start..start + name.len(),
        name,
    )
}

/// The braces that `marked` stands for, where the name after its first `¦` starts, that name, and the
/// token after its second one.
pub(super) fn unmarked(marked: &str) -> (String, usize, &str, &str) {
    let word = |text: &str| {
        let end = text.find(|c: char| !c.is_ascii_alphanumeric());
        end.expect("a name before the end of the braces")
    };
    let (before, rest) = marked.split_once('¦').expect("the name's place");
    let (alone, after) = rest.split_once('¦').expect("the token's place");
    let found = &after[..word(after).max(1)];
    let name = &alone[..word(&rest.replace('¦', " "))];
    (format!("{before}{alone}{after}"), before.len(), name, found)
}

#[test]
fn names_alone_in_braces_are_one_error_that_writes_each_with_its_value() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (marked, right) in BRACES {
            let (written, at, name, found) = unmarked(marked);
            wrong.extend(misleads(place, Slip::whole(&written, right), |start| {
                no_colon(start + at, name, found, right)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * BRACES.len());
}

/// Each pair of braces is a mistake of its own, and the fields written out in them stay.
#[test]
fn the_tree_of_names_alone_in_a_calls_and_a_records_braces() {
    let input = concat!(
        "function void f(string id, string title) {\n",
        "  save({ id, title })\n",
        "  Todo t = Todo { id: 1, title }\n",
        "  save(t, { done: true, id, title })\n",
        "}\n",
        "component C(string id) {\n",
        "  <Card data=@{{ id }} />\n",
        "}\n",
        "record R { string s }\n",
    );
    let error = |marked: &str, right: &str| {
        let (braces, start, name, found) = unmarked(marked);
        no_colon(at(input, &braces, 0).start + start, name, found, right)
    };
    let checked = assert_parse(
        "names_that_stand_for_their_fields",
        Entry::File,
        input,
        &[
            error("{ ¦id¦, title }", "{ id: id, title: title }"),
            error("{ id: 1, ¦title ¦}", "{ id: 1, title: title }"),
            error(
                "{ done: true, ¦id¦, title }",
                "{ done: true, id: id, title: title }",
            ),
            error("{ ¦id ¦}", "{ id: id }"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 8);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 3);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
}

/// With their values written, the same braces have no error.
#[test]
fn braces_with_a_value_for_each_name_have_no_error() {
    let input = concat!(
        "save({ id: id, title: title })\n",
        "Todo t = Todo { id: id, title: title }\n",
        "x = { id: id }\n",
    );
    let checked = assert_parse("fields_with_their_names_as_values", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 5);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
}
