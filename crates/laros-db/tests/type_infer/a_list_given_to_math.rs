//! `math.max(prices)` with a list, as in Python. `math.max` takes two values or more, and the largest of a list is
//! `prices.max()` (API reference → 1.4 `List<T>` and 3.1 `math`).

use laros_diagnostics::messages::T015;

use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "function void show(List<number> prices, List<Duration> waits, number a, number b) {",
    after: "}\n",
    beside: &[],
    without_a_type: &["math"],
};

#[test]
fn the_largest_of_a_list_is_asked_of_the_list() {
    let ask = |callee: &str| T015::AskTheList { callee }.into();
    IN_SHOW.assert_mistakes(vec![
        (
            "number? most = «math.max(prices)»",
            ask("max"),
            "number? most = prices.max()",
        ),
        (
            "number? least = «math.min(prices)»",
            ask("min"),
            "number? least = prices.min()",
        ),
        (
            "Duration? longest = «math.max(waits)»",
            ask("max"),
            "Duration? longest = waits.max()",
        ),
        (
            "number most = «math.max(prices)»",
            ask("max"),
            "number most = prices.max() ?? 0",
        ),
        // One number is no list.
        (
            "number most = «math.max(a)»",
            T015::MissingArg {
                callee: "max",
                name: "b",
            }
            .into(),
            "number most = math.max(a, 0)",
        ),
    ]);
}

#[test]
fn the_largest_of_several_values_is_asked_of_math() {
    IN_SHOW.assert_types(&[(
        "number most = math.max(a, b, 3)",
        &[
            "a: number",
            "b: number",
            "3: number",
            "math.max(a, b, 3): number",
        ],
    )]);
}
