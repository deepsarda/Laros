//! "Options follow, each passed by name; one with a default may be left out" (API reference → The rules every API
//! follows, rule 9). So one without a default is passed by its name too, like the `key` of `crypto.hmac`.

use laros_diagnostics::messages::T015;

use crate::programs::{Around, Says, assert_rows, does_not_fit};
use crate::rows_in_a_project::{InProject, assert_files, mended};

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
function number between(number x, number min, number max) { return math.clamp(x, min: min, max: max) }
function void show(string body, string secret, number count, Money<Inr> total, PlainDate day) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn by_position(callee: &'static str, name: &'static str) -> Says {
    T015::OptionByPosition { name, callee }.into()
}

fn of_module(callee: &'static str, name: &'static str, form: &'static str) -> Says {
    T015::OptionOfModule { name, callee, form }.into()
}

/// The quick fix writes the name of a function on a value, as everybody from JavaScript has it in mind.
#[test]
fn an_option_of_a_function_on_a_value_gets_its_name_from_the_quick_fix() {
    IN_SHOW.assert_mended(vec![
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
    ]);
}

/// In `hmac(secret, body)` the two are the wrong way round. With only a name in front of the second, the secret would be
/// signed with the body as its key, and nothing would say so.
#[test]
fn a_function_of_a_module_shows_how_its_written_and_has_no_quick_fix() {
    const HMAC: &str = "Bytes signature = crypto.hmac(secret, «body»)";
    let clamp = |name| of_module("clamp", name, "math.clamp(x, min: …, max: …)");
    IN_SHOW.assert_mistakes(vec![
        (
            HMAC,
            of_module("hmac", "key", "crypto.hmac(data, key: …)"),
            "Bytes signature = crypto.hmac(body, key: secret)",
        ),
        (
            "number shown = math.clamp(count, «0», max: 10)",
            clamp("min"),
            "number shown = math.clamp(count, max: 10, min: 0)",
        ),
        // `min` has its value, so this one is for `max`.
        (
            "number shown = math.clamp(count, min: 0, «10»)",
            clamp("max"),
            "number shown = math.clamp(count, min: 0, max: 10)",
        ),
    ]);
    assert_eq!(mended(&IN_SHOW, HMAC), HMAC.replace(['«', '»'], ""));
}

/// A name that the call doesn't have leads to the ones that it has. That the one without a default is missing isn't
/// said, too.
#[test]
fn another_name_for_the_key_shows_the_right_one() {
    let unknown = |callee, name, left| T015::UnknownArgName { callee, name, left }.into();
    IN_SHOW.assert_mistakes(vec![
        (
            "Bytes signature = crypto.hmac(body, «using»: secret)",
            unknown("hmac", "using", "`key:` and `algorithm:`"),
            "Bytes signature = crypto.hmac(body, key: secret)",
        ),
        (
            "Bytes signature = crypto.hmac(body, algorithm: Sha512, «secret»: secret)",
            unknown("hmac", "secret", "`key:`"),
            "Bytes signature = crypto.hmac(body, algorithm: Sha512, key: secret)",
        ),
    ]);
}

/// Nothing says which of them a value without a name is for, so the error lists each that it could be.
#[test]
fn a_value_that_could_be_for_several_options_has_all_their_names() {
    let several = |callee, names| T015::SeveralOptions { callee, names }.into();
    let units = "`years:`, `months:`, `weeks:` and `days:`";
    IN_SHOW.assert_mistakes(vec![
        (
            "PlainDate due = day.minus(«count»)",
            several("minus", units),
            "PlainDate due = day.minus(days: count)",
        ),
        // With its name it's a number already, so nothing says to divide by a second.
        (
            "PlainDate due = day.minus(days: «count * 1d»)",
            does_not_fit("Duration", "number").into(),
            "PlainDate due = day.minus(weeks: 1, days: count)",
        ),
    ]);
    let around = Around {
        path: IN_SHOW.path,
        item: IN_SHOW.item,
        before: IN_SHOW.before,
        after: IN_SHOW.after,
    };
    let both = || several("clamp", "`min:` and `max:`");
    let row = "number shown = math.clamp(count, «0», «10»)";
    assert_rows(around, &[], vec![(row, vec![both(), both()])]);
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
