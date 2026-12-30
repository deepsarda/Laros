//! "Options follow, each passed by name; one with a default may be left out" (API reference → The rules every API
//! follows, rule 9). So one without a default is passed by its name too, like the `using` of `crypto.hmac`.

use laros_diagnostics::messages::T015;

use crate::programs::{Around, Says, assert_rows};
use crate::rows_in_a_project::{InProject, assert_files};

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
function number between(number x, number min, number max) { return math.clamp(x, min: min, max: max) }
function void show(string body, string secret, number count, Money<Inr> total) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn by_position(callee: &'static str, name: &'static str) -> Says {
    T015::OptionByPosition { name, callee }.into()
}

#[test]
fn an_option_of_the_library_is_passed_by_name_also_without_a_default() {
    IN_SHOW.assert_mistakes(vec![
        // Without the name nobody sees which of the two is the key. Here it's the wrong one.
        (
            "Bytes signature = crypto.hmac(secret, «body»)",
            by_position("hmac", "using"),
            "Bytes signature = crypto.hmac(body, using: secret)",
        ),
        (
            "string text = body.replaceAll(\"a\", «\"b\"»)",
            by_position("replaceAll", "with"),
            "string text = body.replaceAll(\"a\", with: \"b\")",
        ),
        (
            "string text = body.replaceAll(\"a\", «(RegexMatch m) => m.text»)",
            by_position("replaceAll", "with"),
            "string text = body.replaceAll(\"a\", with: (RegexMatch m) => m.text)",
        ),
        (
            "Money<Inr> half = total.times(0.5, «Nearest»)",
            by_position("times", "rounding"),
            "Money<Inr> half = total.times(0.5, rounding: Nearest)",
        ),
        (
            "number shown = math.clamp(count, «0», max: 10)",
            by_position("clamp", "min"),
            "number shown = math.clamp(count, max: 10, min: 0)",
        ),
    ]);
}

#[test]
fn each_of_two_options_without_a_name_has_its_error() {
    let around = Around {
        path: IN_SHOW.path,
        item: IN_SHOW.item,
        before: IN_SHOW.before,
        after: IN_SHOW.after,
    };
    let both = vec![by_position("clamp", "min"), by_position("clamp", "max")];
    let row = "number shown = math.clamp(count, «0», «10»)";
    assert_rows(around, &[], vec![(row, both)]);
}

/// Only the library says which of its parameters are options. In a project's own function, one without a default takes
/// both.
#[test]
fn a_parameter_of_a_projects_own_function_goes_by_its_place_or_by_its_name() {
    IN_SHOW.assert_right(&[
        "number shown = between(count, 0, 10)",
        "number shown = between(count, min: 0, max: 10)",
        "number shown = between(count, max: 10, min: 0)",
    ]);
}

/// All stages of the compiler together say it once.
#[test]
fn the_key_of_a_rate_limit_is_passed_by_name() {
    let file = |limit: &str| {
        format!(
            "record SignIn {{ string email }}\n@public {limit}\nexpose function void signIn(SignIn input) {{ log.info(\"signed in\") }}\n"
        )
    };
    let by = || {
        T015::OptionByPosition {
            name: "by",
            callee: "@rateLimit",
        }
        .into()
    };
    let path = "lib/a.server.lr";
    assert_files(
        &[],
        vec![
            (path, &file("@rateLimit(10 per 1m, «Ip»)"), vec![by()]),
            (path, &file("@rateLimit(10 per 1m, by: Ip)"), vec![]),
            (
                path,
                &file("@rateLimit(10 per 1h, «(SignIn i) => i.email»)"),
                vec![by()],
            ),
            (
                path,
                &file("@rateLimit(by: (SignIn i) => i.email, rate: 10 per 1h)"),
                vec![],
            ),
        ],
    );
}
