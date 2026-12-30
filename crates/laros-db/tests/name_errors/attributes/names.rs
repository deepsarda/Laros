//! What an argument names: a type, a tag or a field.

use laros_diagnostics::messages::{F034, S206, T015};

use crate::{Expected, assert_errors, assert_no_errors, error, no_type_near, unknown, unknown_tag};

/// `right` and `wrong` stand in the `§` of `text` in turn, and `wrong` has the one error that's marked in it.
#[track_caller]
fn assert_names(path: &str, text: &str, rows: &[(&str, &str, Expected)]) {
    for (right, wrong, expected) in rows {
        println!("{wrong}");
        assert_no_errors(&[(path, &text.replace('§', right))]);
        let wrong = text.replace('§', wrong);
        assert_errors(&[(path, &wrong)], std::slice::from_ref(expected));
    }
}

#[test]
fn a_type_that_a_limit_counts_by_is_looked_up_like_any_type() {
    let text = "record Viewer { string userId }\n@provides function Result<Viewer, Denial> viewer() { return Err(Unauthenticated) }\n§\nexpose function number one() requires Viewer { return 1 }\n";
    assert_names(
        "lib/a.server.lr",
        text,
        &[
            (
                "@rateLimit(5 per 1m, by: Viewer)",
                "@rateLimit(5 per 1m, by: «Viewr»)",
                no_type_near("Viewr", "Viewer"),
            ),
            (
                "@rateLimit(5 per 1m, by: Global)",
                "@rateLimit(5 per 1m, by: «Account»)",
                error(F034::Unknown { name: "Account" }),
            ),
            (
                "@actsFor(Viewer)",
                "@actsFor(«Viewr»)",
                no_type_near("Viewr", "Viewer"),
            ),
        ],
    );
}

/// A tag with parameters may stand without its arguments, for all of its data.
#[test]
fn a_tag_is_a_declared_one_with_or_without_its_arguments() {
    let text = "tag Teas\ntag Orders(string customer)\n§\nfunction number count(string name) { return 1 }\n";
    assert_names(
        "db/orders.lr",
        text,
        &[
            (
                "@reads(Orders)",
                "@reads(«Ordres»)",
                unknown("Ordres", Some("Orders")),
            ),
            (
                "@reads(Orders(customer: name))",
                "@reads(«Ordres»(customer: name))",
                unknown("Ordres", Some("Orders")),
            ),
            (
                "@reads(Orders(customer: name), Teas)",
                "@reads(Orders(customer: «nme»), Teas)",
                unknown("nme", Some("name")),
            ),
            (
                "@writes(Teas, Orders)",
                "@writes(Teas, «Users»)",
                unknown_tag("Users"),
            ),
        ],
    );
}

/// "A name that isn't a lint's name is a compile error" (Silencing a lint, rule 3), and `useAltText` "has a name and is
/// an error". No code declares a lint.
#[test]
fn only_a_lint_can_be_silenced() {
    let unknown = |name| error(S206::UnknownLint { name });
    let near = S206::NearLint {
        name: "unusedSelecter",
        near: "unusedSelector",
    };
    assert_names(
        "lib/tea.component.lr",
        "§\ncomponent Tea() { <p>Tea</p> }\n",
        &[
            (
                "@allow(unusedSelector, \"A script adds the class.\")",
                "@allow(«unusedSelecter», \"A script adds the class.\")",
                error(near).rewritten_to_do("unusedSelector"),
            ),
            (
                "@allow(useMediaCaption, \"It has no sound.\")",
                "@allow(«slowPage», \"It has no sound.\")",
                unknown("slowPage"),
            ),
            (
                "@allow(noRedundantAlt, \"It's decorative.\")",
                "@allow(«useAltText», \"It's decorative.\")",
                unknown("useAltText"),
            ),
        ],
    );
}

/// "`@allow(<rule>, \"reason\")` on the `test` lets one pass": a rule of axe-core (API reference → 19.3), whose names
/// Laros doesn't have.
#[test]
fn a_test_lets_a_rule_of_axe_core_pass() {
    assert_no_errors(&[(
        "lib/a.test.lr",
        "@allow(region, \"It's one part of a page.\")\ntest \"one is one\" { assert 1 == 1 }\n",
    )]);
}

/// "`user:` … None: **required**" (API reference → 6.1 The session). Which fields there are is known with the types.
#[test]
fn the_provider_of_the_visitor_says_which_field_is_the_person() {
    let missing = || {
        error(T015::MissingArg {
            callee: "@identity",
            name: "user",
        })
    };
    assert_names(
        "lib/a.server.lr",
        "record Visit { string userId }\n@maxAge(30d) session Visit\nrecord Viewer { string userId }\n§\nfunction Viewer? viewer(Visit data) { return Viewer { userId: data.userId } }\n",
        &[
            ("@identity(user: userId)", "@«identity»", missing()),
            ("@identity(user: userId)", "@«identity»()", missing()),
        ],
    );
}
