//! A union written as another language writes one, or still being typed (Language specification →
//! Types → Unions: `UnionDecl = "union" type_identifier [ TypeParams ] "=" [ "|" ] UnionMember
//! { "|" UnionMember }`). Each is one error, and the union and its members that can be read stay, as
//! does the declaration below.

use std::ops::Range;

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S204},
};
use laros_syntax::SyntaxKind;

use crate::type_errors::type_behind;
use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, diag};

/// The error at `at`, where a union has another sign than its `=` or its `|`, or none. The edit there puts
/// `right` in its place.
fn wrong_sign(at: Range<usize>, sign: &str, right: &str) -> Diag {
    diag(S204::EqualsSign {}, at, sign).safe(right)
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
    let behind = |name: &str| {
        let end = at(input, name, 0).end;
        wrong_sign(end..end, "", " =")
    };
    assert_parse(
        "unions_with_no_equals",
        Entry::File,
        input,
        &[behind("Shape"), behind("Only"), behind("Size")],
    );
}

#[test]
fn members_in_braces_or_after_a_colon_are_one_error_at_the_sign() {
    let input = concat!(
        "union Kind { A, B }\n",
        "union Mode { On | Off }\n",
        "union Side: Left | Right\n",
        "record R { string s }\n",
    );
    let in_braces = |members: &str, right: &str| {
        let members = at(input, members, 0);
        let open = members.start..members.start + 1;
        diag(S204::EqualsSign {}, open, "{").safe_over(members, right)
    };
    assert_parse(
        "unions_with_other_punctuation",
        Entry::File,
        input,
        &[
            in_braces("{ A, B }", "= A | B"),
            in_braces("{ On | Off }", "= On | Off"),
            wrong_sign(at(input, ":", 0), ":", " ="),
        ],
    );
}

/// With no case between them, nothing right is left once the braces are gone.
#[test]
fn braces_after_the_equals_sign_have_a_quick_fix_only_where_a_member_stands_in_them() {
    let braces = |input: &str| diag(S204::EqualsSign {}, at(input, "{", 0), "{");
    for input in [
        "union U = {}\n",
        "union U = { }\n",
        "union U = { <!-- none yet --> }\n",
    ] {
        assert_errors(Entry::File, input, &[braces(input)]);
    }
    let input = "union U = { A, B }\n";
    let members = at(input, "{ A, B }", 0);
    assert_errors(
        Entry::File,
        input,
        &[braces(input).safe_over(members, "A | B")],
    );
}

#[test]
fn members_joined_with_a_comma_or_two_bars_are_one_error_at_it() {
    for (name, joiner, right) in [("a_comma", ",", " |"), ("two_bars", " ||", "|")] {
        let input = format!("union Shape = Circle{joiner} Square\nrecord R {{ string s }}\n");
        let joiner = joiner.trim();
        assert_parse(
            &format!("union_members_joined_with_{name}"),
            Entry::File,
            &input,
            &[wrong_sign(at(&input, joiner, 0), joiner, right)],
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
        &[diag(
            S020::AfterADot {
                before: NoteId::Quoted.with(["stripe"]),
            },
            behind(input, ".", 0),
            "",
        )],
    );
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
                S020::Leftover {
                    found: NoteId::Quoted.with(["owner"]),
                },
                at(input, "owner", 0),
                "owner",
            )
            .not_safe(""),
            type_behind(
                at(input, "radius", 0).start,
                "radius number",
                "number radius",
            ),
        ],
    );
}

#[test]
fn numbers_as_a_unions_members_are_one_error_at_the_first_and_the_other_members_stay() {
    let input = concat!(
        "union Size = 1\n  | 2\n",
        "union Half = 1.5 | Whole\n",
        "record R { string s }\n",
    );
    let error = |number: &str| diag(S204::Values {}, at(input, number, 0), number);
    assert_parse(
        "unions_of_numbers",
        Entry::File,
        input,
        &[error("1"), error("1.5")],
    );
}

/// `UnionMember = { Attribute } ( "type" BaseType | … )`, and no value is a type. The `|` behind it is
/// the union's, so the next member stays.
#[test]
fn a_value_where_a_members_type_goes_is_one_error_over_it() {
    let text = || Arg::from(NoteId::ThisText);
    for (union, value, found) in [
        ("union L = type () => § | N", "\"a\"", text()),
        (
            "union L = type () => § | N",
            "1",
            NoteId::Quoted.with(["1"]),
        ),
        (
            "union L = type () => § | N",
            "null",
            NoteId::Quoted.with(["null"]),
        ),
        ("union L = type § | N", "\"a\"", text()),
        ("union L =\n  | type §\n  | N", "\"a\"", text()),
    ] {
        let input = format!("{}\nrecord R {{ string s }}\n", union.replace('§', value));
        let error = diag(S020::Leftover { found }, at(&input, value, 0), value);
        let checked = assert_errors(Entry::File, &input, &[error]);
        assert_eq!(checked.count(SyntaxKind::UNION_MEMBER), 2, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input:?}");
    }
}
