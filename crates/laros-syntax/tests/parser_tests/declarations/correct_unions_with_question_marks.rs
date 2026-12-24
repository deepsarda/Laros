//! Every place in and beside a union where a `?` is right: a function's result and its parameters, a
//! field of a case, a type's argument, and the union's own type where it's used. Only the member itself
//! takes none (Language specification → Types → Unions).

use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

#[test]
fn a_question_mark_inside_a_member_has_no_error() {
    let members = [
        "type () => string?",
        "type () => List<User?>",
        "type (string?) => string",
        "type (string?, number?) => User?",
        "type () => () => string?",
        "type (() => string?)",
        "type List<string?>",
        "List<string?>",
        "Map<string, User?>",
        "stripe.Page<User?>",
        "Loaded(string? text)",
        "Loaded(string? text, List<User?>? all)",
        "Loaded((() => string)? later)",
    ];
    let unions = [
        "union Lazy = § | Nothing\nrecord R { string s }\n",
        "union Lazy = Nothing | §\nrecord R { string s }\n",
        "union Lazy =\n  | @named(\"a\") §\n  | Nothing\nrecord R { string s }\n",
        "export union Lazy<T> = Nothing | §",
    ];
    let mut wrong = Vec::new();
    for union in unions {
        for member in members {
            let input = union.replace('§', member);
            let checked = check(Entry::File, &input);
            if !checked.diags.is_empty() || checked.count(SyntaxKind::UNION_MEMBER) != 2 {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, unions.len() * members.len());
}

/// "Write `Lazy?` where a value may be `null`" is the advice, and this is where.
#[test]
fn the_type_of_a_union_takes_a_question_mark_wherever_it_is_used() {
    let below = [
        "Lazy? x = null\n",
        "record R { Lazy? x }\n",
        "function Lazy? f(Lazy? x) { return x }\n",
        "@public\nfunction Lazy? f() { return null }\n",
        "component C(Lazy? x = null) { <p>a</p> }\n",
        "function void f() {\n  mut Lazy? x = null\n}\n",
        "List<Lazy?> all = []\n",
        "union Other = Held(Lazy? x)\n",
    ];
    let mut wrong = Vec::new();
    for item in below {
        for union in [
            "union Lazy = type string | Nothing",
            "union Lazy =\n  | Gone\n  | type User",
        ] {
            for input in [format!("{union}\n{item}"), format!("{item}{union}\n")] {
                let checked = check(Entry::File, &input);
                if !checked.diags.is_empty() || checked.count(SyntaxKind::NULLABLE_TYPE) == 0 {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, below.len() * 4);
}

#[test]
fn the_tree_of_a_correct_union_with_question_marks_in_it() {
    assert_parse(
        "correct_union_with_question_marks",
        Entry::File,
        concat!(
            "union Lazy = type () => string? | List<User?> | Loaded(string? text)\n",
            "Lazy? x = null\n",
        ),
        &[],
    );
}
