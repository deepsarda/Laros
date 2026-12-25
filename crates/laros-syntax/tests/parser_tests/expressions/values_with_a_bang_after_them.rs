//! TypeScript's `u!`, for a value that isn't `null`. "There's no `undefined`, and no force-unwrap. Where
//! you know a value is there, `.orBug("reason")` says why" (Language specification → Types →
//! Nullable types, rule 4). So a `!` after a value is one error, which says to test the value or to
//! write that reason. Before a value, a `!` is "not", and `a != b` compares.

use laros_diagnostics::Code;

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the `bangs` behind `value`, which starts at `start`.
fn no_bang(start: usize, value: &str, bangs: &str) -> Diag {
    let at = start + value.len();
    diag(
        Code::S149,
        at..at + bangs.len(),
        bangs,
        &format!("Laros has no `{value}{bangs}`"),
        &format!("Test it first, like `if ({value} != null)`, or write `{value}.orBug(\"…\")`."),
    )
}

/// A value and its bangs, what's written after them, and all of it once the advice is followed.
const FORMS: [(&str, &str, &str, &str); 11] = [
    ("u", "!", "", "u.orBug(\"set\")"),
    ("u", "!", ".length", "u.orBug(\"set\").length"),
    ("u", "!", "[0]", "u.orBug(\"set\")[0]"),
    ("u", "!!", "", "u.orBug(\"set\")"),
    ("u", "!!", ".length", "u.orBug(\"set\").length"),
    ("u", "!", ".f(a).g", "u.orBug(\"set\").f(a).g"),
    ("u", "!", "?.v", "u.orBug(\"set\")?.v"),
    ("u.v", "!", "", "u.v.orBug(\"set\")"),
    ("u.v", "!", ".w", "u.v.orBug(\"set\").w"),
    ("u", "!", " + 1", "u.orBug(\"set\") + 1"),
    ("u", "!", " == b", "u.orBug(\"set\") == b"),
];

/// What stands around it reads as it does around both forms of the advice: the value with its reason,
/// and the value alone, which is what's written once it's tested.
#[test]
fn a_bang_after_a_value_is_one_error_in_every_place_of_a_value() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (value, bangs, after, with_a_reason) in FORMS {
            let written = format!("{value}{bangs}{after}");
            let expected = |start| no_bang(start, value, bangs);
            wrong.extend(differs(place, &written, with_a_reason, expected));
            let tested = format!("{value}{after}");
            wrong.extend(differs(place, &written, &tested, expected));
        }
    }
    assert_none(&wrong, 2 * PLACES.len() * FORMS.len());
}

/// "Only a name or a field path narrows. A call or an index, like `list[0]`, never does: bind the
/// result to a name first" (Expressions → is, rule 5). So a test of one of these is no advice.
#[test]
fn a_bang_after_what_no_test_narrows_is_told_to_name_it_or_give_the_reason() {
    let mut wrong = Vec::new();
    let values = ["f(a)", "u[0]", "u.f()", "f(a).v"];
    for place in PLACES {
        for value in values {
            let right = format!("{value}.orBug(\"set\")");
            wrong.extend(differs(place, &format!("{value}!"), &right, |start| Diag {
                fix: format!("Give it a name and test that, or write `{value}.orBug(\"…\")`."),
                ..no_bang(start, value, "!")
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}

/// "Parentheses end the chain" (Expressions → Member access and indexing, rule 2), and nothing
/// to the right of a `?.` runs where that finds `null`. So the reason goes behind parentheses there.
#[test]
fn a_bang_after_a_chain_that_may_end_early_is_told_to_give_the_reason_behind_parentheses() {
    let mut wrong = Vec::new();
    let values = ["u?.v", "u?.v.w", "u?.f()", "u?.v[0]"];
    for place in PLACES {
        for value in values {
            let right = format!("({value}).orBug(\"set\")");
            wrong.extend(differs(place, &format!("{value}!"), &right, |start| Diag {
                fix: format!("Give it a name and test that, or write `({value}).orBug(\"…\")`."),
                ..no_bang(start, value, "!")
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}

/// A literal is there and `null` never is, so nothing is to be tested.
#[test]
fn a_bang_after_a_literal_or_null_is_told_to_leave_it_out() {
    let mut wrong = Vec::new();
    let values = ["null", "1", "5s", "true"];
    for place in PLACES {
        for value in values {
            wrong.extend(differs(place, &format!("{value}!"), value, |start| Diag {
                fix: format!("Write `{value}` instead."),
                ..no_bang(start, value, "!")
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}

/// The same after an operator, a comma or a `!`, and with more behind the value.
#[test]
fn a_bang_after_a_value_beside_others_is_one_error() {
    let mut wrong = Vec::new();
    let places = [
        "x = a + §\nz = 1\n",
        "x = a && §\nz = 1\n",
        "x = !§\nz = 1\n",
        "x = a != §\nz = 1\n",
        "x = §?.w ?? a\nz = 1\n",
        "g(a, §)\nz = 1\n",
        "g(§.v, a)\nz = 1\n",
        "x = [§, a]\nz = 1\n",
        "return §\n",
    ];
    for place in places {
        let expected = |start| no_bang(start, "u", "!");
        let right = "u.orBug(\"set\")";
        wrong.extend(differs((Entry::Body, place), "u!", right, expected));
    }
    assert_none(&wrong, places.len());
}

#[test]
fn the_tree_of_values_with_a_bang_after_them() {
    let input = concat!(
        "x = a!.length\n",
        "g(b!)\n",
        "x = c!\n",
        "x = d![0]\n",
        "x = e!!\n",
        "if (h!.ok) {\n  g(k.l!) }\n",
        "x = [m!, 1]\n",
        "y = 2\n",
    );
    let error = |value: &str, bangs: &str| {
        let start = at(input, &format!("{value}{bangs}"), 0).start;
        no_bang(start, value, bangs)
    };
    assert_parse(
        "values_with_a_bang_after_them",
        Entry::Body,
        input,
        &[
            error("a", "!"),
            error("b", "!"),
            error("c", "!"),
            error("d", "!"),
            error("e", "!!"),
            error("h", "!"),
            error("k.l", "!"),
            error("m", "!"),
        ],
    );
}

#[test]
fn the_tree_of_values_with_a_bang_after_them_in_markups_code() {
    let input = concat!(
        "<p class=@{a!}\n",
        "  title=\"b! @{c!.d}\">\n",
        "  @{e!}! f!.g</p>\n",
        "@if (h!) { <b>x</b> }\n",
    );
    let error = |value: &str, written: &str| no_bang(at(input, written, 0).start, value, "!");
    assert_parse(
        "values_with_a_bang_after_them_in_markup",
        Entry::Content,
        input,
        &[
            error("a", "a!}"),
            error("c", "c!.d"),
            error("e", "e!}"),
            error("h", "h!)"),
        ],
    );
}

/// "What the advice writes has to compile" (Declarations → The order of parts), and a target is made
/// of names, fields and indexes alone (Statements → Grammar, `Target`). So the advice there is the
/// test, and no `orBug`.
#[test]
fn a_bang_in_what_is_assigned_to_is_one_error_that_tells_to_test_the_value() {
    let mut wrong = Vec::new();
    let targets = [("u!.v", "u.v"), ("u![0]", "u[0]"), ("u!.v.w", "u.v.w")];
    let places = [
        "§ = 1\nz = 1\n",
        "§ += 1\nz = 1\n",
        "g(() => { § = 1 })\nz = 1\n",
    ];
    for place in places {
        for (written, tested) in targets {
            let expected = |start| Diag {
                fix: "Test it first, like `if (u != null)`.".to_owned(),
                ..no_bang(start, "u", "!")
            };
            wrong.extend(differs((Entry::Body, place), written, tested, expected));
        }
    }
    assert_none(&wrong, places.len() * targets.len());
}

/// What's set is set whether it's `null` or not, so nothing is to be tested.
#[test]
fn a_bang_at_the_end_of_what_is_assigned_to_is_told_to_leave_it_out() {
    let mut wrong = Vec::new();
    let targets = ["u", "u.v", "u[0]"];
    let places = ["§ = 1\nz = 1\n", "g(() => { § = 1 })\nz = 1\n"];
    for place in places {
        for target in targets {
            let written = format!("{target}!");
            wrong.extend(differs((Entry::Body, place), &written, target, |start| {
                Diag {
                    fix: format!("Write `{target}` instead."),
                    ..no_bang(start, target, "!")
                }
            }));
        }
    }
    assert_none(&wrong, places.len() * targets.len());
}

/// The message quotes what's written, and the advice for the second is what's right once the first is
/// followed. It shows on another line than the first.
#[test]
fn each_bang_of_a_chain_is_an_error_whose_advice_has_no_bang() {
    let input = "x = a!.b!.c\nx = a!\n  .b!.c\ny = 2\n";
    let first = |nth| no_bang(at(input, "a!", nth).start, "a", "!");
    let end = at(input, "  .b!", 0).end;
    let second = Diag {
        at: end - 1..end,
        // A line break in the code quoted is one space.
        message: "Laros has no `a! .b!`".to_owned(),
        ..no_bang(0, "a.b", "!")
    };
    let expected = [first(0), first(1), second];
    assert_eq!(check(Entry::Body, input).diags, expected);
}

/// A `!` before a value, the operator `!=`, the start of the next line's statement, and any `!` in a
/// text.
#[test]
fn a_bang_before_a_value_and_one_in_a_text_are_no_error() {
    let input = concat!(
        "x = a != b\n",
        "x = a!=b\n",
        "x = a!=!b\n",
        "x = !u\n",
        "x = !!u\n",
        "x = !u.v\n",
        "x = a && !b\n",
        "if (!u) { g(!u, a != b) }\n",
        "x = u\n",
        "!b\n",
        "x = \"${u}! u!.v\"\n",
        "<p title=\"@{u}! u!\">Hi @{u}! u!.v u![0]</p>\n",
    );
    let checked = assert_parse("bangs_before_values_and_in_texts", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 12);
}
