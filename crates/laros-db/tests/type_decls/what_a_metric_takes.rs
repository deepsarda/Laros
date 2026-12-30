//! "The type is `Counter`, `Gauge` or `Histogram`, with the label record as its first type argument" (Language
//! specification → Declarations), and `void` where it has no labels. What a `Gauge` and a `Histogram` count is a
//! `number`, a `Duration`, a `Size`, a `Percent` or a `Money` (API reference → 16.2 Metrics).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T010;

use crate::marked_rows::{Around, assert_one_error_each, assert_rows};

const SERVER: Around<'_> = Around {
    path: "shop/checkout.server.lr",
    above: "union Plan = Free | Pro\nrecord CheckoutLabels { Plan plan; boolean firstOrder; Currency paid }\n",
    beside: &[],
};

fn not_expected(found: &str, expected: &str) -> Message {
    T010::Mismatch { found, expected }.into()
}

#[test]
fn a_metric_has_a_record_of_labels_or_none() {
    let rows = [
        "metric Counter<CheckoutLabels> checkouts",
        "metric Counter<void> signups",
        "metric Gauge<CheckoutLabels, number> open",
        "metric Gauge<void, number> open",
        "metric Histogram<CheckoutLabels, Duration> took",
        "metric Histogram<void, Duration> took",
    ];
    assert_rows(SERVER, rows.map(|row| (row, vec![])).into());

    let found = [
        "string",
        "boolean",
        "Plan",
        "Currency",
        "CheckoutLabels?",
        "List<CheckoutLabels>",
    ];
    let rows = found.map(|found| {
        let kinds = [
            format!("metric Counter<«{found}»> checkouts"),
            format!("metric Gauge<«{found}», number> open"),
            format!("metric Histogram<«{found}», Duration> took"),
        ];
        kinds.map(|row| (row, not_expected(found, "record")))
    });
    assert_one_error_each(SERVER, rows.as_flattened());
}

#[test]
fn what_a_metric_measures_is_a_number_or_an_amount_with_a_unit() {
    let measured = [
        "number",
        "Duration",
        "Size",
        "Percent",
        "Money<Inr>",
        "Money<Currency>",
    ];
    let rows = measured
        .map(|ty| format!("metric Gauge<void, {ty}> open\nmetric Histogram<void, {ty}> took"));
    assert_rows(
        SERVER,
        rows.iter().map(|row| (row.as_str(), vec![])).collect(),
    );

    let found = [
        "string",
        "boolean",
        "void",
        "Instant",
        "Rate",
        "number?",
        "List<number>",
    ];
    let rows = found.map(|found| {
        let kinds = [
            format!("metric Gauge<void, «{found}»> open"),
            format!("metric Histogram<CheckoutLabels, «{found}»> took"),
        ];
        kinds.map(|row| (row, not_expected(found, "number")))
    });
    assert_one_error_each(SERVER, rows.as_flattened());
}

/// "Each field a `boolean`, a `Currency`, or a union whose cases carry no data; never nullable, never `Pii`".
#[test]
fn a_label_has_only_a_few_values() {
    let beside_it = "newtype UserId(string)\nunion Shape = Circle(number radius) | Square\nrecord Guest {}\nunion Who = type Guest | Staff\n";
    let labels = |ty: &str| format!("{beside_it}record Labels {{ boolean isNew; {ty} it }}\n");

    let right = ["boolean", "Currency", "Plan", "Who", "Weekday"].map(|ty| {
        let labels = labels(ty);
        format!("{labels}metric Counter<Labels> visits\nmetric Gauge<Labels, number> open\nmetric Histogram<Labels, Duration> took")
    });
    assert_rows(
        SERVER,
        right.iter().map(|row| (row.as_str(), vec![])).collect(),
    );

    let wrong = [
        "string",
        "number",
        "Pii<string>",
        "Pii<Plan>",
        "Plan?",
        "boolean?",
        "UserId",
        "Shape",
        "List<Plan>",
        "Instant",
    ];
    let rows = wrong.map(|ty| {
        let says = Message::from(T010::NotALabel {
            labels: "Labels",
            field: "it",
            ty,
        });
        let labels = labels(ty);
        let kinds = [
            format!("{labels}metric Counter<«Labels»> visits"),
            format!("{labels}metric Gauge<«Labels», number> open"),
            format!("{labels}metric Histogram<«Labels», Duration> took"),
        ];
        kinds.map(|row| (row, says.clone()))
    });
    assert_one_error_each(SERVER, rows.as_flattened());
}

/// A record that no metric counts by may hold anything, and one without fields has nothing to count by.
#[test]
fn only_the_record_of_a_metric_is_read_as_labels() {
    let says = || {
        Message::from(T010::NotALabel {
            labels: "By<string>",
            field: "it",
            ty: "string",
        })
    };
    assert_rows(
        SERVER,
        vec![
            (
                "record Visit { string route }\nmetric Counter<CheckoutLabels> visits",
                vec![],
            ),
            ("record Empty {}\nmetric Counter<Empty> visits", vec![]),
            (
                "record By<T> { T it }\nmetric Counter<By<Plan>> visits",
                vec![],
            ),
            (
                "record By<T> { T it }\nmetric Counter<«By<string>»> visits",
                vec![says()],
            ),
        ],
    );
}

/// A function may take a metric with any labels and any value.
#[test]
fn a_type_parameter_stands_for_the_labels_and_for_the_value() {
    let row = "function void count<L, V>(Counter<L> all, Gauge<L, V> open, Histogram<L, V> took, L labels) { all.add(labels) }";
    assert_rows(SERVER, vec![(row, vec![])]);
}
