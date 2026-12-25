//! `type T = [string, number]`, a list of types with a name. Laros has no tuples: "`a: [string,
//! number]`" is "`record Value { string first; number second }`" (Language specification →
//! Declarations → Scope), and one that has a name already is the record of that name, with a field
//! for each of its types.

use laros_diagnostics::{Arg, NoteId, messages::S156};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What's written, and the record.
#[rustfmt::skip]
const TUPLES: [(&str, &str); 11] = [
    ("type T = [string, number]", "record T { string first; number second }"),
    ("type T = [string]", "record T { string first }"),
    ("type T = [string, string]", "record T { string first; string second }"),
    ("type T = [\n  string,\n  number,\n]", "record T { string first; number second }"),
    // Each type is written as Laros writes it.
    ("type T = [string[], number | null, Array<User>]", "record T { List<string> first; number? second; List<User> third }"),
    ("type T = [int, User]", "record T { number first; User second }"),
    ("type T = [Map<string, HTMLElement>, ReactNode]", "record T { Map<string, dom.HTMLElement> first; Markup second }"),
    ("type T<A, B> = [A, B]", "record T<A, B> { A first; B second }"),
    // The words for a place end with the eighth, and no two fields have one name.
    (
        "type T = [string, string, string, string, string, string, string, number]",
        "record T { string first; string second; string third; string fourth; string fifth; string sixth; string seventh; number eighth }",
    ),
    (
        "type T = [string, string, string, string, string, string, string, string, number]",
        "record T { string first; string second; string third; string fourth; string fifth; string sixth; string seventh; string eighth; number item9 }",
    ),
    (
        "type T = [string, string, string, string, string, string, string, string, number, boolean]",
        "record T { string first; string second; string third; string fourth; string fifth; string sixth; string seventh; string eighth; number item9; boolean item10 }",
    ),
];

/// The one error, at the `type` that starts at `start`.
fn no_type(start: usize, record: &str) -> Diag {
    diag(
        S156 {
            word: "type",
            fix: NoteId::WriteOneLike.with([Arg::from(NoteId::ARecord), Arg::from(record)]),
        },
        start..start + "type".len(),
        "type",
    )
}

/// The record stands in place of what's written, with no error.
#[test]
fn a_tuple_with_a_name_is_one_error_that_writes_a_record_with_a_field_for_each_type() {
    let mut wrong = Vec::new();
    let files = [
        "§\nrecord R { string s }\n",
        "number n = 1\n§\n\nfunction void f(T a) { g(a.first) }\n",
        "record R { string s }\n§",
    ];
    for file in files {
        for (written, record) in TUPLES {
            wrong.extend(differs((Entry::File, file), written, record, |start| {
                no_type(start, record)
            }));
        }
    }
    assert_none(&wrong, files.len() * TUPLES.len());
}

#[test]
fn a_tuple_with_a_name_after_export_is_the_same_error() {
    for (written, record) in TUPLES {
        let input = format!("export {written}\nrecord R {{ string s }}\n");
        let expected = no_type("export ".len(), record);
        assert_eq!(check(Entry::File, &input).diags, [expected], "{input:?}");
    }
}

#[test]
fn the_trees_of_tuples_with_a_name() {
    let input = concat!(
        "type Pair = [string, number]\n",
        "export type Row<T> = [T, string | null]\n",
        "record R { string s }\n",
    );
    assert_parse(
        "tuples_with_a_name",
        Entry::File,
        input,
        &[
            no_type(
                at(input, "type Pair", 0).start,
                "record Pair { string first; number second }",
            ),
            no_type(
                at(input, "type Row", 0).start,
                "record Row<T> { T first; string? second }",
            ),
        ],
    );
}
