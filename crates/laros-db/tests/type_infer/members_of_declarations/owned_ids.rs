//! `asOwner` (API reference → 5.3 Limits and permissions on an endpoint): code that acts with no visitor, like a webhook,
//! gives an id an owner's type, with the reason in writing. A plain id never fills in for one.

use laros_diagnostics::messages::A004;

use crate::{programs::Says, rows_in_a_project::InProject};

use super::{may_be_null, mismatch, missing_argument, near_member};

const WEBHOOK: InProject<'static> = InProject {
    path: "shop/paid.server.lr",
    item: "paid",
    before: "\
newtype UserId(string)
newtype OrderId(string)
record Order { OrderId id; UserId customer; UserId? helper }

function void tellPaid(Owned<UserId> who, Order o) { log.info(\"paid\", order: o.id.value) }
function void greet(UserId who) { log.info(\"hello\", who: who.value) }

function void paid(Order o) {",
    after: "}\n",
    beside: &[],
    without_a_type: &["UserId"],
};

#[test]
fn an_id_with_a_reason_is_owned() {
    let reason = "\"the order names its customer\": string";
    WEBHOOK.assert_types(&[
        (
            "Owned<UserId> who = o.customer.asOwner(\"the order names its customer\")",
            &[
                "o: Order",
                "o.customer: UserId",
                reason,
                "o.customer.asOwner(\"the order names its customer\"): Owned<UserId>",
            ],
        ),
        (
            "Owned<UserId> who = UserId(\"u1\").asOwner(\"the order names its customer\")",
            &[
                "\"u1\": string",
                "UserId(\"u1\"): UserId",
                reason,
                "UserId(\"u1\").asOwner(\"the order names its customer\"): Owned<UserId>",
            ],
        ),
        (
            "tellPaid(o.customer.asOwner(\"the order names its customer\"), o)",
            &[
                "o: Order",
                "o.customer: UserId",
                reason,
                "o.customer.asOwner(\"the order names its customer\"): Owned<UserId>",
                "o: Order",
                "tellPaid(o.customer.asOwner(\"the order names its customer\"), o): void",
            ],
        ),
    ]);
}

/// "An `Owned<T>` is usable wherever a `T` is" (5.3).
#[test]
fn an_owned_id_is_an_id_too() {
    let made = [
        "o: Order",
        "o.customer: UserId",
        "\"the order names its customer\": string",
        "o.customer.asOwner(\"the order names its customer\"): Owned<UserId>",
    ];
    let first = "Owned<UserId> who = o.customer.asOwner(\"the order names its customer\")\n";
    let rows: [(&str, &[&str]); 4] = [
        ("UserId plain = who", &["who: Owned<UserId>"]),
        ("greet(who)", &["who: Owned<UserId>", "greet(who): void"]),
        (
            "string id = who.value",
            &["who: Owned<UserId>", "who.value: string"],
        ),
        (
            "boolean same = who == o.customer",
            &[
                "who: Owned<UserId>",
                "o: Order",
                "o.customer: UserId",
                "who == o.customer: boolean",
            ],
        ),
    ];
    let rows = rows.map(|(row, types)| (format!("{first}{row}"), [&made, types].concat()));
    WEBHOOK.assert_types(&rows.each_ref().map(|(row, types)| (&row[..], &types[..])));
}

/// A plain id goes where `asks` needs the caller's own.
fn not_the_callers(asks: &'static str) -> Says {
    A004::Plain {
        value: "o.customer",
        asks,
        function: "paid",
        ty: "UserId",
        takes: "UserId",
    }
    .into()
}

#[test]
fn an_id_that_nobody_owns_or_of_another_kind() {
    WEBHOOK.assert_mistakes(vec![
        (
            "tellPaid(«o.customer», o)",
            not_the_callers("tellPaid"),
            "tellPaid(o.customer.asOwner(\"the order names its customer\"), o)",
        ),
        (
            "Owned<UserId> who = «o.customer»",
            not_the_callers("paid"),
            "UserId who = o.customer",
        ),
        // Owned, and the id of an order.
        (
            "tellPaid(«o.id.asOwner(\"the order names its customer\")», o)",
            mismatch("Owned<OrderId>", "Owned<UserId>"),
            "tellPaid(o.customer.asOwner(\"the order names its customer\"), o)",
        ),
    ]);
}

#[test]
fn a_wrong_call_of_as_owner() {
    let right = "Owned<UserId> who = o.customer.asOwner(\"the order names its customer\")";
    WEBHOOK.assert_mistakes(vec![
        (
            "Owned<UserId> who = «o.customer.asOwner()»",
            missing_argument("asOwner", "reason"),
            right,
        ),
        (
            "Owned<UserId> who = o.customer.asOwner(«1»)",
            mismatch("number", "string"),
            right,
        ),
        (
            "Owned<UserId> who = «o.customer.asowner»(\"the order names its customer\")",
            near_member("UserId", "asowner", "asOwner"),
            right,
        ),
        (
            "Owned<UserId> who = «o.helper.asOwner»(\"the order names its helper\")",
            may_be_null("UserId", "asOwner"),
            "if (o.helper != null) { tellPaid(o.helper.asOwner(\"the order names its helper\"), o) }",
        ),
    ]);
}
