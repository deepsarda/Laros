//! A union whose last line is the file's, with no line break after it. A file needs none: `File`
//! asks for an `end` only between two items (Language specification → Modules → Imports). So the
//! member there is the union's own, with its attributes (`UnionMember = { Attribute } ( … )`,
//! Types → Unions), whatever its form.

use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, check};

/// Every form of a member.
const MEMBERS: [&str; 9] = [
    "OverQuota",
    "OverQuota(number left)",
    "type User",
    "string",
    "number",
    "boolean",
    "List<string>",
    "Map<string, number>",
    "stripe.Event",
];

/// What stands before a member: nothing, one attribute, two, or one on a line above it.
const ATTRIBUTES: [&str; 5] = [
    "",
    "@status(402) ",
    "@named(\"a\") @status(402) ",
    "@status(402)\n  ",
    "@sealed ",
];

#[test]
fn a_member_on_the_files_last_line_is_the_unions_with_or_without_a_line_break_after_it() {
    for head in [
        "union A =\n  ",
        "union A =\n  | ",
        "union A = B |\n  ",
        "union A = ",
    ] {
        for attributes in ATTRIBUTES {
            for member in MEMBERS {
                let input = format!("{head}{attributes}{member}");
                let checked = check(Entry::File, &input);
                assert_eq!(checked.diags, [], "{input:?}");
                let ended = check(Entry::File, &format!("{input}\n"));
                assert_eq!(ended.diags, [], "{input:?} and a line break");
                assert_eq!(
                    without_trivia(&checked.root()),
                    without_trivia(&ended.root()),
                    "{input:?}"
                );
            }
        }
    }
}

#[test]
fn the_tree_of_a_union_that_ends_the_file_after_an_attribute_and_a_case() {
    assert_parse(
        "case_with_an_attribute_at_the_end_of_the_file",
        Entry::File,
        "union A =\n  @status(402) OverQuota",
        &[],
    );
}
