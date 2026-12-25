//! A union written as another language writes one, or still being typed (Language specification →
//! Types → Unions: `UnionDecl = "union" type_identifier [ TypeParams ] "=" [ "|" ] UnionMember
//! { "|" UnionMember }`). Each is one error, and the union and its members that can be read stay, as
//! does the declaration below.

use laros_diagnostics::Code;

use super::{missing_at_the_end, missing_before};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `nth` `found`, which stands where the `=` of `union` goes.
fn no_equals(input: &str, (found, nth): (&str, usize), union: &str) -> Diag {
    diag(
        Code::S020,
        at(input, found, nth),
        found,
        &format!("expected `=`, found `{found}`"),
        &format!("Write `{union}`."),
    )
}

#[test]
fn members_with_no_equals_before_them_are_one_error_and_stay_members() {
    let input = concat!(
        "union Shape Circle | Square\n",
        "union Only Circle\n",
        "union Size\n",
        "  Small | Large\n",
        "record R { string s }\n",
    );
    assert_parse(
        "unions_with_no_equals",
        Entry::File,
        input,
        &[
            missing_before(input, "`=`", "Circle", 0),
            missing_before(input, "`=`", "Circle", 1),
            missing_before(input, "`=`", "Small", 0),
        ],
    );
}

#[test]
fn members_in_braces_or_after_a_colon_are_one_error_that_shows_the_union() {
    let input = concat!(
        "union Kind { A, B }\n",
        "union Mode { On | Off }\n",
        "union Side: Left | Right\n",
        "record R { string s }\n",
    );
    assert_parse(
        "unions_with_other_punctuation",
        Entry::File,
        input,
        &[
            no_equals(input, ("{", 0), "union Kind = A | B"),
            no_equals(input, ("{", 1), "union Mode = On | Off"),
            no_equals(input, (":", 0), "union Side = Left | Right"),
        ],
    );
}

/// A comma or a `||` ends the union, and "one word left over on a line is part of that line's one
/// error".
#[test]
fn members_joined_with_a_comma_or_two_bars_are_one_error_at_it() {
    for (name, joiner) in [("a_comma", ","), ("two_bars", " ||")] {
        let input = format!("union Shape = Circle{joiner} Square\nrecord R {{ string s }}\n");
        let joiner = joiner.trim();
        assert_parse(
            &format!("union_members_joined_with_{name}"),
            Entry::File,
            &input,
            &[diag(
                Code::S072,
                at(&input, joiner, 0),
                joiner,
                &format!(
                    "a file's top level holds declarations and setup statements, so `{joiner}` \
                     can't stand here"
                ),
                "Remove it, or make it a declaration, like `function void load() { … }`.",
            )],
        );
    }
}

/// The type of a value isn't a union's name, on its line or below it.
#[test]
fn a_union_of_types_with_no_name_is_one_error_behind_its_word() {
    for (name, members) in [("one_type", "number"), ("two_types", "number | string")] {
        let input = format!("union\n  {members}\nrecord R {{ string s }}\n");
        assert_parse(
            &format!("nameless_union_of_{name}"),
            Entry::File,
            &input,
            &[missing_before(&input, "a name", "number", 0)],
        );
    }
}

#[test]
fn a_member_of_a_package_with_no_name_after_its_dot_is_one_error_and_the_next_member_stays() {
    let input = "union A = stripe. | B\nrecord R { string s }\n";
    assert_parse(
        "union_member_that_ends_in_a_dot",
        Entry::File,
        input,
        &[missing_before(input, "a type name", "|", 0)],
    );
}

#[test]
fn a_union_the_file_ends_in_is_one_error_there() {
    for (name, unfinished, item) in [
        ("its_word", "union", "a name"),
        ("its_name", "union Size", "`=`"),
        ("a_dot", "union Size = stripe.", "a type name"),
    ] {
        let input = format!("union Shape = Circle\n{unfinished}");
        assert_parse(
            &format!("file_ends_in_a_unions_{name}"),
            Entry::File,
            &input,
            &[missing_at_the_end(&input, item)],
        );
    }
}

/// `owner UserId id` has a word more than a type and a name, and `radius number` has them the wrong
/// way round. The other member stays in both.
#[test]
fn a_cases_value_with_a_word_too_many_or_its_words_swapped_is_one_error() {
    let input = concat!(
        "union Shape = Circle(owner UserId id) | Square\n",
        "union Size = Big(radius number) | Small\n",
        "record R { string s }\n",
    );
    assert_parse(
        "case_values_with_a_slip",
        Entry::File,
        input,
        &[
            diag(
                Code::S150,
                at(input, "owner", 0),
                "owner",
                "`owner` isn't a type, and a declaration starts with its type",
                "Write it like `UserId id`.",
            ),
            diag(
                Code::S095,
                at(input, "number", 0),
                "number",
                "`number` is a keyword of the language, so it can't be a name",
                "Choose another name.",
            ),
        ],
    );
}

/// A case's name is a name, which "can't start with a digit" (Lexical structure → Names).
#[test]
fn numbers_as_a_unions_members_are_one_error_each_and_the_other_members_stay() {
    let input = concat!(
        "union Size = 1\n  | 2\n",
        "union Half = 1.5 | Whole\n",
        "record R { string s }\n",
    );
    let not_a_name = |number: &str| {
        diag(
            Code::S107,
            at(input, number, 0),
            number,
            &format!("`{number}` isn't a name: a name can't start with a digit"),
            "Write a name that starts with a letter.",
        )
    };
    assert_parse(
        "unions_of_numbers",
        Entry::File,
        input,
        &[not_a_name("1"), not_a_name("2"), not_a_name("1.5")],
    );
}
