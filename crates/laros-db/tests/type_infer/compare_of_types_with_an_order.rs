//! `a.compare(b)` is below 0, 0 or above 0, on every value with an order (API reference → 1.7 Nullable values, records
//! and newtypes): the types that `<` takes, which a function for `sortedWith` puts one behind another.

use std::collections::BTreeSet;

use laros_diagnostics::Code;
use laros_hir::{StdId, StdKind};

use crate::lost_parts::errors_of_all_stages;
use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

/// The library's own types that are `Comparable` (Language specification → Types, under Interfaces). A `Pii` and an
/// `Owned` of one are as well.
const WITH_AN_ORDER: [&str; 14] = [
    "Duration",
    "Instant",
    "Money<Inr>",
    "Owned<string>",
    "Percent",
    "Pii<string>",
    "PlainDate",
    "PlainDateTime",
    "PlainTime",
    "Rate",
    "Size",
    "ZonedDateTime",
    "number",
    "string",
];

/// The types that take no error in a function of two values that says `body` with them.
fn types_that_can(body: &str, types: &[String]) -> BTreeSet<String> {
    let functions = types.iter().enumerate();
    let functions =
        functions.map(|(n, ty)| format!("function void f{n}({ty} a, {ty} b) {{ {body} }}\n"));
    let mut lines: Vec<String> = functions.collect();
    let text: String = lines.concat();
    let errors = errors_of_all_stages("lib/a.lr", &text);
    for error in errors {
        let start = error.range.expect("a place").start as usize;
        let line = text[..start].matches('\n').count();
        lines[line].clear();
    }
    let types = types.iter().zip(lines).filter(|(_, line)| !line.is_empty());
    types.map(|(ty, _)| ty.clone()).collect()
}

/// A new type with an order that has no `compare` fails here, and so does one with a `compare` and no order.
#[test]
fn every_type_of_the_library_that_can_be_compared_with_less_than_has_a_compare() {
    let is_a_type = |id: &StdId| matches!(id.kind(), StdKind::Type | StdKind::Api);
    // An amount is in a currency. Of any other type, one of the four is how it's written, and the rest have an error
    // with both.
    let written = |id: StdId| match id.name() {
        "Money" => vec!["Money<Inr>".to_owned()],
        name => [
            "",
            "<string>",
            "<string, string>",
            "<string, string, string>",
        ]
        .map(|arguments| format!("{name}{arguments}"))
        .into(),
    };
    let types: Vec<String> = StdId::all().filter(is_a_type).flat_map(written).collect();

    // What fits everywhere has no order of its own: `never`, and a name that only stands before a dot.
    let fits_everywhere = types_that_can("string text = a; number count = a", &types);
    let can = |body| &types_that_can(body, &types) - &fits_everywhere;
    let with_an_order = can("if (a < b) {}");
    assert_eq!(Vec::from_iter(&with_an_order), WITH_AN_ORDER);
    assert_eq!(can("if (a.compare(b) < 0) {}"), with_an_order);
}

/// Values of these types, by their name in a row.
const KINDS: [(&str, &str); 12] = [
    ("count", "number"),
    ("name", "string"),
    ("wait", "Duration"),
    ("size", "Size"),
    ("share", "Percent"),
    ("limit", "Rate"),
    ("price", "Money<Inr>"),
    ("moment", "Instant"),
    ("day", "PlainDate"),
    ("clock", "PlainTime"),
    ("wall", "PlainDateTime"),
    ("there", "ZonedDateTime"),
];

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Score { number points; Instant time }
function void show(
  number count, string name, Duration wait, Size size, Percent share, Rate limit, Money<Inr> price, Instant moment,
  PlainDate day, PlainTime clock, PlainDateTime wall, ZonedDateTime there, List<Score> scores,
) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn compare_gives_a_number() {
    for (value, ty) in KINDS {
        let call = format!("{value}.compare({value})");
        let types = [
            format!("{value}: {ty}"),
            format!("{value}: {ty}"),
            format!("{call}: number"),
        ];
        let types = types.each_ref().map(String::as_str);
        IN_SHOW.assert_types(&[(&format!("number sign = {call}"), &types)]);
    }
}

/// A pair where one is a short step from the other has a sentence of its own, in `values_that_nearly_fit`. The other
/// sentences are in the test below.
#[test]
fn a_value_is_compared_with_one_of_its_own_type() {
    for (value, _) in KINDS {
        let right = format!("number sign = {value}.compare({value})");
        let others = KINDS.iter().filter(|(other, _)| *other != value);
        let mistakes: Vec<String> = others
            .map(|(other, _)| format!("number sign = {value}.compare(«{other}»)"))
            .collect();
        let rows = mistakes.iter().map(|row| {
            let says = Says::Something(Code::T010);
            (row.as_str(), says, right.as_str())
        });
        IN_SHOW.assert_mistakes(rows.collect());
    }
}

#[test]
fn the_error_of_another_type_on_the_right_names_both_types() {
    IN_SHOW.assert_mistakes(vec![
        (
            "number sign = day.compare(«clock»)",
            does_not_fit("PlainTime", "PlainDate").into(),
            "number sign = day.compare(wall.date)",
        ),
        (
            "number sign = size.compare(«wait»)",
            does_not_fit("Duration", "Size").into(),
            "number sign = size.compare(5MB)",
        ),
        (
            "number sign = price.compare(«Money(500, Usd)»)",
            does_not_fit("Money<Usd>", "Money<Inr>").into(),
            "number sign = price.compare(Money(500, Inr))",
        ),
    ]);
}

/// The most points first, and among equals the one that came first.
#[test]
fn a_function_for_sorted_with_goes_by_a_second_thing_among_equals() {
    let compare = "(Score a, Score b) => if (a.points != b.points) b.points - a.points else a.time.compare(b.time)";
    let choice = compare.split_once("=> ").expect("a lambda").1;
    let types = [
        "scores: List<Score>".to_owned(),
        "a: Score".to_owned(),
        "a.points: number".to_owned(),
        "b: Score".to_owned(),
        "b.points: number".to_owned(),
        "a.points != b.points: boolean".to_owned(),
        "b: Score".to_owned(),
        "b.points: number".to_owned(),
        "a: Score".to_owned(),
        "a.points: number".to_owned(),
        "b.points - a.points: number".to_owned(),
        "a: Score".to_owned(),
        "a.time: Instant".to_owned(),
        "b: Score".to_owned(),
        "b.time: Instant".to_owned(),
        "a.time.compare(b.time): number".to_owned(),
        format!("{choice}: number"),
        format!("{compare}: (Score, Score) => number"),
        format!("scores.sortedWith({compare}): List<Score>"),
    ];
    let types = types.each_ref().map(String::as_str);
    let row = format!("List<Score> best = scores.sortedWith({compare})");
    IN_SHOW.assert_types(&[(&row, &types)]);
}
