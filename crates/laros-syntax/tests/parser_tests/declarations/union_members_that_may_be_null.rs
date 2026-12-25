//! A member of a union with a `?`: `union Lazy = type string? | Nothing`. `UnionMember = { Attribute }
//! ( "type" BaseType | PlainMember | CaseDecl )`, and only a `Type` is a `BaseType` with a `?` (Language
//! specification → Types → Unions, and Writing types). So no member may be `null`, and a value of the
//! union that may be is one of the type `Lazy?`.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The one error of `member`, which starts at `start`, in the union `Lazy`.
fn may_be_null(start: usize, member: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::AUnionMember,
            found: NoteId::Quoted.with([member]),
            fix: NoteId::WriteUnionNullableInstead.with(["Lazy?"]),
        },
        start..start + member.len(),
        member,
    )
}

/// Members as they're right, of each kind: a type with its word, one that needs none, and a case.
const MEMBERS: [&str; 13] = [
    "type string",
    "type User",
    "type List<string>",
    "type stripe.Event",
    "type (() => string)",
    "type ((number) => void)",
    "string",
    "number",
    "List<string>",
    "Map<string, List<number?>>",
    "stripe.Event",
    "Gone",
    "Loaded(string? text)",
];

/// Files with `§` for a member of `Lazy`.
const UNIONS: [&str; 8] = [
    "union Lazy = § | Nothing\nrecord R { string s }\n",
    "union Lazy = Nothing | §\nrecord R { string s }\n",
    "union Lazy = Nothing | § | type Admin\nrecord R { string s }\n",
    "union Lazy = Nothing | §",
    "union Lazy =\n  | Nothing\n  | §\n  | Other(string s)\nrecord R { string s }\n",
    "union Lazy = @named(\"a\") § | @named(\"b\") Nothing\nrecord R { string s }\n",
    "union Lazy = Nothing | § <!-- why -->\n<!-- below -->\nnumber n = 1\n",
    "record R { string s }\nunion Lazy = Nothing | §\n@public\nfunction Lazy? f() { return null }\n",
];

#[test]
fn a_member_with_a_question_mark_is_one_error_over_it_and_every_member_stays() {
    let mut wrong = Vec::new();
    for union in UNIONS {
        for member in MEMBERS {
            let written = format!("{member}?");
            wrong.extend(differs((Entry::File, union), &written, member, |start| {
                may_be_null(start, &written)
            }));
        }
    }
    assert_none(&wrong, UNIONS.len() * MEMBERS.len());
}

#[test]
fn a_type_with_a_question_mark_on_the_line_below_the_equals_sign_is_the_unions_first_member() {
    let unions = [
        "union Lazy =\n  § |\n  Nothing\nrecord R { string s }\n",
        "union Lazy =\n  §\n  | Nothing\nrecord R { string s }\n",
    ];
    let types = [
        "type string",
        "type User",
        "string",
        "List<string>",
        "stripe.Event",
    ];
    let mut wrong = Vec::new();
    for union in unions {
        for member in types {
            let written = format!("{member}?");
            wrong.extend(differs((Entry::File, union), &written, member, |start| {
                may_be_null(start, &written)
            }));
        }
    }
    assert_none(&wrong, unions.len() * types.len());
}

#[test]
fn each_such_member_is_an_error_and_the_tree_has_them_all() {
    let input = concat!(
        "export union Lazy = type string?\n",
        "  | Nothing? | @named(\"n\") number\n",
        "  | List<User>?\n",
        "record R { string s }\n",
    );
    let error = |member: &str| may_be_null(at(input, member, 0).start, member);
    let checked = assert_parse(
        "union_members_that_may_be_null",
        Entry::File,
        input,
        &[
            error("type string?"),
            error("Nothing?"),
            error("List<User>?"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::UNION_MEMBER), 4);
}

/// The type of a union with type parameters has their names behind its own.
#[test]
fn the_advice_for_a_union_with_type_parameters_writes_its_whole_type() {
    let mut wrong = Vec::new();
    for (union, own_type) in [
        (
            "union Lazy<T> = § | Nothing\nrecord R { string s }\n",
            "Lazy<T>",
        ),
        (
            "union Either<A, B> =\n  | type A\n  | §\nrecord R { string s }\n",
            "Either<A, B>",
        ),
    ] {
        for member in ["type User", "string", "Gone"] {
            let written = format!("{member}?");
            wrong.extend(differs((Entry::File, union), &written, member, |start| {
                Diag {
                    fix: format!(
                        "Leave out the `?`, and write `{own_type}?` where a value may be `null`."
                    ),
                    ..may_be_null(start, &written)
                }
            }));
        }
    }
    assert_none(&wrong, 6);
}
