//! A cookie, a metric, a `tag`'s parameter, a field of a union's case and a lambda's parameter are
//! a type and a name and nothing more: `CookieDecl`, `MetricDecl` and `TagParam` (Language
//! specification → Declarations → Other declarations), `CaseField` (Types → Unions) and
//! `LambdaParam` (Expressions → Lambdas) end at their name. So a default value there is one error
//! over it, whose advice is to remove it, whether a `=` stands before it or another language's `:=`.

use laros_diagnostics::{Arg, NoteId, messages::S109};

use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at, diag};

/// Who has no default value, and a file with `§` right after its name.
const DECLARED: [(&str, &str); 7] = [
    ("a cookie", "cookie string a§\nrecord R { string s }\n"),
    (
        "a cookie",
        "@maxAge(1d)\ncookie string? a§\nfunction void f() { g() }\n",
    ),
    ("a metric", "metric Counter a§\nrecord R { string s }\n"),
    (
        "a field of a union's case",
        "union U = One(number a§) | Two(string b)\nnumber n = 1\n",
    ),
    (
        "a field of a union's case",
        "union U = One(string b, number a§)\nnumber n = 1\n",
    ),
    ("a tag's parameter", "tag T(string a§)\nnumber n = 1\n"),
    (
        "a tag's parameter",
        "tag T(string a§, @owner string b)\nnumber n = 1\n",
    ),
];

const LAMBDAS: [(&str, &str); 2] = [
    (
        "a lambda's parameter",
        "function void f() {\n  l.map((number a§) => a)\n  g()\n}\n",
    ),
    (
        "a lambda's parameter",
        "function void f() {\n  l.map((number a§, number b) => a)\n  g()\n}\n",
    ),
];

/// Asserts that each of `values`, after the name in each of `owners`, is one error over the value,
/// and that what's around it reads as it does with none.
#[track_caller]
fn assert_one_error_over_the_value(owners: &[(&str, &str)], values: &[&str]) {
    let mut wrong = Vec::new();
    for &(owner, file) in owners {
        for value in values {
            wrong.extend(differs(
                (Entry::File, file),
                &format!(" {value}"),
                "",
                |start| {
                    diag(
                        S109 {
                            kind: owner,
                            what: NoteId::ADefaultValue,
                            fix: NoteId::RemoveIt.with([*value]),
                        },
                        start + 1..start + 1 + value.len(),
                        value,
                    )
                },
            ));
        }
    }
    assert_none(&wrong, owners.len() * values.len());
}

#[test]
fn a_default_value_where_a_declaration_takes_none_is_one_error_over_it() {
    assert_one_error_over_the_value(
        &DECLARED,
        &[
            "= 1",
            ":= 1",
            "= \"x\"",
            ":= \"x\"",
            "= f(1, 2)",
            ":= f(1, 2)",
            ":= [1, 2]",
        ],
    );
}

#[test]
fn a_default_value_of_a_lambdas_parameter_is_one_error_over_it() {
    assert_one_error_over_the_value(&LAMBDAS, &["= 1", "= \"x\"", "= f(1, 2)"]);
}

#[test]
fn the_trees_of_default_values_where_none_goes() {
    let input = concat!(
        "cookie string a = \"x\"\n",
        "cookie string b := 1\n",
        "metric Counter c := 2\n",
        "union U = One(number d := 3) | Two\n",
        "tag T(string e := 4)\n",
        "record R { number f = 5 }\n",
    );
    let removed = |owner: Arg, value: &str| {
        diag(
            S109 {
                kind: owner,
                what: NoteId::ADefaultValue,
                fix: NoteId::RemoveIt.with([value]),
            },
            at(input, value, 0),
            value,
        )
    };
    assert_parse(
        "default_values_where_none_goes",
        Entry::File,
        input,
        &[
            removed(Arg::from(NoteId::ACookie), "= \"x\""),
            removed(Arg::from(NoteId::ACookie), ":= 1"),
            removed(Arg::from(NoteId::AMetric), ":= 2"),
            removed(Arg::from(NoteId::ACaseField), ":= 3"),
            removed(Arg::from(NoteId::ATagParameter), ":= 4"),
        ],
    );
}
