//! "A declaration with a syntax error where others read it has lost a part … Its uses elsewhere get no error about
//! something that isn't there, since it may be the lost part." And the order in which a line shows one of its errors
//! (`docs/errors.md` → One error for a line).

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{F007, G001, G003, S021, S065, S104, T001},
};

use super::{
    COMPONENT, LR, RenderedDiag, errors_of_all_stages, mismatch, shown_in_the_project, unmarked,
};

const CONFIG: &str = "app.config.lr";

fn never_closed() -> Message {
    let (open, close) = ("(", ")");
    S021::Bracket { open, close }.into()
}

/// Asserts the errors of the program `marked`, and that it has none with what's right in place of each part that's wrong.
#[track_caller]
fn assert_errors(
    errors_of: impl Fn(&str, &str) -> Vec<RenderedDiag>,
    path: &str,
    marked: &str,
    messages: &[Message],
    mends: &[[&str; 2]],
) {
    let (mut text, expected) = unmarked(path, marked, messages);
    assert_eq!(errors_of(path, &text), expected, "{text}");
    for [wrong, right] in mends {
        assert_eq!(text.matches(wrong).count(), 1, "{wrong} in {text}");
        text = text.replace(wrong, right);
    }
    assert_eq!(errors_of(path, &text), [], "{text}");
}

/// The parameters that are there are checked, and so is what the function gives.
#[test]
fn a_function_whose_head_broke_off_is_called_and_passed_on_without_an_error() {
    assert_errors(
        errors_of_all_stages,
        LR,
        "\
function number volume«(»number a, number b { return a * b }
function number f() { return volume(1, 2, 3) }
function (number, number, number) => number g() { return volume }
function number h() { return volume(1, «\"b\"», 3) }
function string i() { return «f()» }
",
        &[
            never_closed(),
            mismatch("number", "string"),
            mismatch("string", "number"),
        ],
        &[
            ["number b {", "number b, number c) {"],
            ["\"b\"", "2"],
            ["string i", "number i"],
        ],
    );
    assert_errors(
        errors_of_all_stages,
        COMPONENT,
        "\
component Card«(»string title { <p>@{title}</p> }
component Two() { <Card title=\"a\" size=@{2} /> }
component Three() { <Card title=@{«1»} /> }
",
        &[never_closed(), mismatch("string", "number")],
        &[["title {", "title, number size = 1) {"], ["{1}", "{\"b\"}"]],
    );
}

#[test]
fn a_case_that_broke_off_takes_any_number_of_values_in_a_pattern_and_in_a_call() {
    assert_errors(
        errors_of_all_stages,
        LR,
        "\
union Shape = Circle(number r) | Rect«(»number w
function number area(Shape shape) {
  return match (shape) {
    Circle(r) => r
    Rect(w, h) => w * h
  }
}
function Shape square(number side) { return Rect(side, side) }
function Shape round() { return Circle(«\"a\"») }
",
        &[never_closed(), mismatch("number", "string")],
        &[["number w\n", "number w, number h)\n"], ["\"a\"", "1"]],
    );
}

#[test]
fn a_record_whose_type_parameters_broke_off_takes_any_number_of_types() {
    let no_name = S065::Value {
        sign: ",",
        what: NoteId::MissingName,
    };
    let too_few = T001::Range {
        name: "Map",
        expected: "2 types",
        found: Arg::Count(1),
    };
    assert_errors(
        errors_of_all_stages,
        LR,
        "\
record Page<T,«» { List<T> items }
function number count(Page<string, number> page) { return page.items.length }
function void size(«Map<string>» seen) { }
",
        &[no_name.into(), too_few.into()],
        &[
            ["<T, {", "<T, K> {"],
            ["Map<string>", "Map<string, number>"],
        ],
    );
}

/// In TypeScript, `title?: string` is a field that may be missing.
#[test]
fn a_field_with_a_question_mark_behind_its_name_may_be_null() {
    let right = "string? title";
    assert_errors(
        errors_of_all_stages,
        LR,
        "\
record Order { «title?: string» }
function string f(Order order) { return order.title ?? \"\" }
function string g(Order order) { return «order.title» }
",
        &[
            S104::Variable { right }.into(),
            mismatch("string", "string?"),
        ],
        &[
            ["title?: string", right],
            ["order.title }", "order.title ?? \"none\" }"],
        ],
    );
}

/// "Then an error about a name or a setting, before one about types, which may only follow from it." One about types
/// shows where it's alone on its line. The row of `Slow x => …` is in `a_case_where_a_type_goes`.
#[test]
fn a_line_shows_its_error_about_a_name_or_a_setting_before_one_about_types() {
    let shown = |path: &str, text: &str| shown_in_the_project(&[(path, text)]);
    assert_errors(
        shown,
        LR,
        "\
function string label(number size, string text) { return \"@{size} @{text}\" }
function string f() { return label(\"one\", «missing») }
function string g() { return label(«\"two\"», \"cup\") }
",
        &[
            F007::UnknownOrAText { name: "missing" }.into(),
            mismatch("number", "string"),
        ],
        &[["\"one\", missing", "1, \"tea\""], ["\"two\"", "2"]],
    );
    let no_unit = G003::Value {
        name: "timeout",
        takes: "a length of time, `1s` or longer, or `null`",
        example: "destinations { rates: Destination { url: \"https://api.rates.example\", timeout: 5s } }",
    };
    let misspelled = G001::Near {
        block: "navigation",
        name: "keptPage",
        near: "keptPages",
    };
    assert_errors(
        shown,
        CONFIG,
        "\
config {
  destinations { rates: Destination { url: \"https://rates.example\", timeout: «5» } }
  env { number maxItems = \"20\" }; navigation { «keptPage»: 5 }
}
",
        &[no_unit.into(), misspelled.into()],
        &[
            ["timeout: 5", "timeout: 5s"],
            ["\"20\"", "20"],
            ["keptPage", "keptPages"],
        ],
    );
}
