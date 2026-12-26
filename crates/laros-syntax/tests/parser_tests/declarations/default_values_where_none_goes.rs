//! A cookie, a metric, a `tag`'s parameter, a field of a union's case and a lambda's parameter are
//! a type and a name and nothing more: `CookieDecl`, `MetricDecl` and `TagParam` (Language
//! specification → Declarations → Other declarations), `CaseField` (Types → Unions) and
//! `LambdaParam` (Expressions → Lambdas) end at their name. So a default value there is one error
//! over it, and the quick fix takes it out.

use laros_diagnostics::messages::S109;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Who has no default value, and a file with `§` right after its name.
const DECLARED: [(&str, &str); 7] = [
    ("cookie", "cookie string a§\nrecord R { string s }\n"),
    (
        "cookie",
        "@maxAge(1d)\ncookie string? a§\nfunction void f() { g() }\n",
    ),
    ("metric", "metric Counter a§\nrecord R { string s }\n"),
    (
        "field of a case",
        "union U = One(number a§) | Two(string b)\nnumber n = 1\n",
    ),
    (
        "field of a case",
        "union U = One(string b, number a§)\nnumber n = 1\n",
    ),
    ("parameter of a `tag`", "tag T(string a§)\nnumber n = 1\n"),
    (
        "parameter of a `tag`",
        "tag T(string a§, @owner string b)\nnumber n = 1\n",
    ),
];

const LAMBDAS: [(&str, &str); 2] = [
    (
        "parameter of a lambda",
        "function void f() {\n  l.map((number a§) => a)\n  g()\n}\n",
    ),
    (
        "parameter of a lambda",
        "function void f() {\n  l.map((number a§, number b) => a)\n  g()\n}\n",
    ),
];

/// The error over the `default` that stands one blank behind what ends at `end`.
fn no_default(kind: &str, end: usize, default: &str) -> Diag {
    let whole = end..end + 1 + default.len();
    diag(S109::Default { kind }, end + 1..whole.end, default).safe_over(whole, "")
}

/// What's around the default reads as it does with none.
#[test]
fn a_default_value_where_none_goes_is_one_error_over_it() {
    let owners = [&DECLARED[..], &LAMBDAS].concat();
    let values = ["= 1", "= \"x\"", "= f(1, 2)", "= [1, 2]"];
    let mut wrong = Vec::new();
    for &(owner, file) in &owners {
        for value in values {
            let written = format!(" {value}");
            wrong.extend(differs((Entry::File, file), &written, "", |start| {
                no_default(owner, start, value)
            }));
        }
    }
    assert_none(&wrong, owners.len() * values.len());
}

#[test]
fn the_trees_of_default_values_where_none_goes() {
    let input = concat!(
        "cookie string a = \"x\"\n",
        "metric Counter c = 2\n",
        "union U = One(number d = 3) | Two\n",
        "tag T(string e = 4)\n",
        "record R { number f = 5 }\n",
    );
    let removed = |kind: &str, value: &str| no_default(kind, at(input, value, 0).start - 1, value);
    assert_parse(
        "default_values_where_none_goes",
        Entry::File,
        input,
        &[
            removed("cookie", "= \"x\""),
            removed("metric", "= 2"),
            removed("field of a case", "= 3"),
            removed("parameter of a `tag`", "= 4"),
        ],
    );
}
