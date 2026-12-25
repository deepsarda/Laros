//! "Two habits from other languages are one error each, with the Laros form as advice: `x is null`
//! … is `x == null`; `x is not null` … is `x != null`; and `x is not Admin` is `!(x is Admin)`"
//! (Language specification → Expressions → is, rule 1). Any other whole value is compared with `==`
//! too. What was meant is read, so the code around it stays as it was.

use laros_diagnostics::{
    NoteId,
    messages::{S065, S149},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A comparison with a value: what's written after the tested value, and Laros's form.
const VALUES: [(&str, &str); 19] = [
    ("is null", "== null"),
    ("is not null", "!= null"),
    ("is not None", "!= null"),
    ("is not undefined", "!= null"),
    ("is not nil", "!= null"),
    ("is true", "== true"),
    ("is false", "== false"),
    ("is not true", "!= true"),
    ("is not True", "!= true"),
    ("is not false", "!= false"),
    ("is not False", "!= false"),
    ("is 3", "== 3"),
    ("is not 3", "!= 3"),
    ("is 1.5", "== 1.5"),
    ("is 10s", "== 10s"),
    ("is not 5MB", "!= 5MB"),
    ("is \"a b\"", "== \"a b\""),
    ("is not \"a\"", "!= \"a\""),
    ("is  not  null", "!= null"),
];

/// A test that isn't so for a type: what's written after `is not`, and what the advice tests for.
const TYPES: [(&str, &str); 7] = [
    ("Admin", "Admin"),
    ("lib.User", "lib.User"),
    ("string", "string"),
    ("Self", "Self"),
    ("List<Todo>", "List<Todo>"),
    ("Map<string, List<Todo>>", "Map<string, List<Todo>>"),
    // Fields stand in a pattern alone, so the advice has none.
    ("Circle(r)", "Circle"),
];

/// A value that's tested. The brackets of the last one stay, since `??` binds looser than `==`.
const TESTED: [&str; 6] = ["x", "p.q", "items[0]", "f(1)", "a?.b", "(a ?? b)"];

/// Where a condition stands.
const PLACES: [(Entry, &str); 13] = [
    (Entry::Body, "z = §\ny = 2\n"),
    (Entry::Body, "z = §;\ny = 2\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "if (§) { g() } else { h() }\n"),
    (Entry::Body, "while (§) { g() }\n"),
    (Entry::Body, "z = if (§) 1 else 2\n"),
    (Entry::Body, "z = c && §\ny = 2\n"),
    (Entry::Body, "z = § || c && d\ny = 2\n"),
    (Entry::Body, "g(1, §, 2)\n"),
    (Entry::Body, "z = [§, c]\ny = 2\n"),
    (Entry::Body, "g(() => §)\ny = 2\n"),
    (
        Entry::File,
        "component A() {\n  <div>@if (§) { <p>a</p> } b</div>\n}\n",
    ),
    (
        Entry::File,
        "component A() {\n  <p hidden=@{§}>a @{c}</p>\n}\n",
    ),
];

/// The error over `written`, which a message quotes with one space for each run of blanks.
fn no(start: usize, written: &str, fix: &str) -> Diag {
    let quoted = written.split_whitespace().collect::<Vec<_>>().join(" ");
    diag(
        S149 {
            word: &quoted,
            fix: format!("Write `{fix}`."),
        },
        start..start + written.len(),
        written,
    )
}

/// The places where `tested` before `written` isn't one error whose advice is `right`, or where the
/// code around it doesn't read as around `right`.
#[track_caller]
fn wrong_places(tested: &str, written: &str, right: &str) -> Vec<String> {
    let test = format!("{tested} {written}");
    let differs_at = |place| {
        differs(place, &test, right, |start| {
            no(start + tested.len() + 1, written, right)
        })
    };
    PLACES.into_iter().filter_map(differs_at).collect()
}

#[test]
fn a_value_after_is_is_one_error_that_writes_the_comparison() {
    let mut wrong = Vec::new();
    for tested in TESTED {
        for (written, compared) in VALUES {
            wrong.extend(wrong_places(
                tested,
                written,
                &format!("{tested} {compared}"),
            ));
        }
    }
    assert_none(&wrong, TESTED.len() * VALUES.len() * PLACES.len());
}

#[test]
fn a_type_after_is_not_is_one_error_that_writes_the_test_under_a_bang() {
    let mut wrong = Vec::new();
    for tested in TESTED {
        for (written, ty) in TYPES {
            let right = format!("!({tested} is {ty})");
            wrong.extend(wrong_places(tested, &format!("is not {written}"), &right));
        }
    }
    assert_none(&wrong, TESTED.len() * TYPES.len() * PLACES.len());
}

/// A line below that starts with a value is a statement of its own, above which a type is missing.
#[test]
fn a_value_on_the_line_below_an_is_is_not_compared() {
    for below in ["\"a\".f()", "true", "3"] {
        let input = format!("z = x is\n{below}\n");
        let missing = diag(
            S065 {
                sign: "is",
                what: NoteId::MissingType,
            },
            8..8,
            "",
        );
        assert_eq!(check(Entry::Body, &input).diags, [missing], "{input}");
    }
}

#[test]
fn the_trees_of_values_and_types_after_is() {
    let input = concat!(
        "a = x is null\n",
        "b = x is not None && c\n",
        "if (p.q is not 3) { g() }\n",
        "d = x is not Map<A, B>\n",
        "e = (x ?? 1) is not Circle(r)\n",
        "f = x is Admin\n",
    );
    let no = |written: &str, fix: &str| no(at(input, written, 0).start, written, fix);
    assert_parse(
        "values_after_is",
        Entry::Body,
        input,
        &[
            no("is null", "x == null"),
            no("is not None", "x != null"),
            no("is not 3", "p.q != 3"),
            no("is not Map<A, B>", "!(x is Map<A, B>)"),
            no("is not Circle(r)", "!((x ?? 1) is Circle)"),
        ],
    );
}
