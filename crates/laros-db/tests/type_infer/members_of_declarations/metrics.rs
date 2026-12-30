//! What a metric counts (API reference → 16.2 Metrics): `add` of a `Counter`, `set` of a `Gauge` and `record` of a
//! `Histogram`, with a record of labels, and with none where the label type is `void`.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T015};

use crate::programs::{Says, number_for_duration};
use crate::rows_in_a_project::InProject;

use super::{mismatch, missing_argument, near_member, no_member};

const SERVER: InProject<'static> = InProject {
    path: "shop/checkout.server.lr",
    item: "count",
    before: "\
union Plan = Free | Pro
union JobKind = Email | Report
record CheckoutLabels { Plan plan; boolean firstOrder }
record QueueLabels { JobKind kind }

metric Counter<CheckoutLabels> checkouts
metric Counter<void> signups
metric Gauge<QueueLabels, number> queueDepth
metric Gauge<QueueLabels, Percent> fullness
metric Gauge<void, Size> cached
metric Histogram<CheckoutLabels, Duration> checkoutTime
metric Histogram<void, Duration> startup

function void count(CheckoutLabels labels, QueueLabels queue, List<string> jobs, Duration took) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_metric_with_labels() {
    SERVER.assert_types(&[
        (
            "checkouts.add(labels)",
            &[
                "checkouts: Counter<CheckoutLabels>",
                "labels: CheckoutLabels",
                "checkouts.add(labels): void",
            ],
        ),
        (
            "checkouts.add(labels, by: 3)",
            &[
                "checkouts: Counter<CheckoutLabels>",
                "labels: CheckoutLabels",
                "3: number",
                "checkouts.add(labels, by: 3): void",
            ],
        ),
        (
            "checkouts.add(CheckoutLabels { plan: Pro, firstOrder: true })",
            &[
                "checkouts: Counter<CheckoutLabels>",
                "Pro: Plan",
                "true: boolean",
                "CheckoutLabels { plan: Pro, firstOrder: true }: CheckoutLabels",
                "checkouts.add(CheckoutLabels { plan: Pro, firstOrder: true }): void",
            ],
        ),
        (
            "queueDepth.set(jobs.length, queue)",
            &[
                "queueDepth: Gauge<QueueLabels, number>",
                "jobs: List<string>",
                "jobs.length: number",
                "queue: QueueLabels",
                "queueDepth.set(jobs.length, queue): void",
            ],
        ),
        (
            "fullness.set(40pct, queue)",
            &[
                "fullness: Gauge<QueueLabels, Percent>",
                "40pct: Percent",
                "queue: QueueLabels",
                "fullness.set(40pct, queue): void",
            ],
        ),
        (
            "checkoutTime.record(took, labels)",
            &[
                "checkoutTime: Histogram<CheckoutLabels, Duration>",
                "took: Duration",
                "labels: CheckoutLabels",
                "checkoutTime.record(took, labels): void",
            ],
        ),
    ]);
}

/// "`void` means no labels" (16.2), so there's nothing to pass for them.
#[test]
fn a_metric_without_labels() {
    SERVER.assert_types(&[
        (
            "signups.add()",
            &["signups: Counter<void>", "signups.add(): void"],
        ),
        (
            "signups.add(by: 2)",
            &[
                "signups: Counter<void>",
                "2: number",
                "signups.add(by: 2): void",
            ],
        ),
        (
            "cached.set(12kB)",
            &[
                "cached: Gauge<void, Size>",
                "12kB: Size",
                "cached.set(12kB): void",
            ],
        ),
        (
            "startup.record(took)",
            &[
                "startup: Histogram<void, Duration>",
                "took: Duration",
                "startup.record(took): void",
            ],
        ),
    ]);
}

#[test]
fn a_member_that_a_kind_of_metric_does_not_have() {
    SERVER.assert_mistakes(vec![
        // Each kind has one function of its own.
        (
            "«checkouts.set»(1, labels)",
            no_member("Counter<CheckoutLabels>", "set"),
            "checkouts.add(labels)",
        ),
        (
            "«queueDepth.add»(queue)",
            no_member("Gauge<QueueLabels, number>", "add"),
            "queueDepth.set(1, queue)",
        ),
        (
            "«checkoutTime.set»(took, labels)",
            no_member("Histogram<CheckoutLabels, Duration>", "set"),
            "checkoutTime.record(took, labels)",
        ),
        (
            "«checkoutTime.recrod»(took, labels)",
            near_member("Histogram<CheckoutLabels, Duration>", "recrod", "record"),
            "checkoutTime.record(took, labels)",
        ),
        // No code reads what a metric has counted.
        (
            "number so = «checkouts.value»",
            no_member("Counter<CheckoutLabels>", "value"),
            "checkouts.add(labels)",
        ),
    ]);
}

#[test]
fn the_labels_a_metric_needs_and_the_ones_it_has_no_place_for() {
    let too_many = |callee, expected, found| -> Says {
        T015::WrongArgCount {
            callee,
            expected,
            found: Arg::Count(found),
        }
        .into()
    };
    SERVER.assert_mistakes(vec![
        (
            "«checkouts.add()»",
            missing_argument("add", "labels"),
            "signups.add()",
        ),
        (
            "«checkoutTime.record(took)»",
            missing_argument("record", "labels"),
            "startup.record(took)",
        ),
        (
            "«queueDepth.set(1)»",
            missing_argument("set", "labels"),
            "queueDepth.set(1, queue)",
        ),
        (
            "«cached.set(12kB, queue)»",
            too_many("set", "1 argument", 2),
            "fullness.set(40pct, queue)",
        ),
        (
            "«startup.record(took, labels)»",
            too_many("record", "1 argument", 2),
            "checkoutTime.record(took, labels)",
        ),
        // The labels of another metric.
        (
            "checkouts.add(«queue»)",
            mismatch("QueueLabels", "CheckoutLabels"),
            "checkouts.add(labels)",
        ),
        (
            "checkouts.add(«true»)",
            mismatch("boolean", "CheckoutLabels"),
            "checkouts.add(CheckoutLabels { plan: Pro, firstOrder: true })",
        ),
    ]);
}

#[test]
fn a_label_that_is_missing_or_one_too_many_or_of_another_type() {
    let right = "checkouts.add(CheckoutLabels { plan: Pro, firstOrder: true })";
    let record = "CheckoutLabels";
    SERVER.assert_mistakes(vec![
        (
            "checkouts.add(«CheckoutLabels { plan: Pro }»)",
            T015::MissingField {
                record,
                field: "firstOrder",
            }
            .into(),
            right,
        ),
        (
            "checkouts.add(CheckoutLabels { plan: Pro, firstOrder: true, «country»: \"in\" })",
            T015::UnknownField {
                record,
                field: "country",
                fields: "`plan` and `firstOrder`",
            }
            .into(),
            right,
        ),
        (
            "checkouts.add(CheckoutLabels { plan: Pro, firstOrder: «1» })",
            mismatch("number", "boolean"),
            right,
        ),
        (
            "checkouts.add(CheckoutLabels { plan: «\"Pro\"», firstOrder: true })",
            T010::CaseAsText {
                case: "Pro",
                r#union: "Plan",
            }
            .into(),
            right,
        ),
    ]);
}

#[test]
fn a_value_of_another_type_than_the_metric_holds() {
    SERVER.assert_mistakes(vec![
        (
            "checkoutTime.record(«1200», labels)",
            number_for_duration("1200").into(),
            "checkoutTime.record(1200ms, labels)",
        ),
        (
            "queueDepth.set(«jobs», queue)",
            mismatch("List<string>", "number"),
            "queueDepth.set(jobs.length, queue)",
        ),
        (
            "fullness.set(«0.4», queue)",
            mismatch("number", "Percent"),
            "fullness.set(40pct, queue)",
        ),
        (
            "checkouts.add(labels, by: «\"2\"»)",
            mismatch("string", "number"),
            "checkouts.add(labels, by: 2)",
        ),
        (
            "startup.record(«12kB»)",
            mismatch("Size", "Duration"),
            "startup.record(took)",
        ),
    ]);
}
