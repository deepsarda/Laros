//! What an edit of the design's `receipt.server.lr` checks again (Compiler → 12. Diagnostics → Queries, and what an edit
//! rebuilds). Its two mistakes come one after the other: while `Ordr` names nothing, nothing is said about what `o`
//! holds.

use laros_diagnostics::messages::{F034, T010};

use crate::after_an_edit::{CHECKED, Edit, Files, Said, assert_edits_after};

const ORDERS: (&str, &str) = (
    "lib/orders.lr",
    "\
record Order { string id; Pii<string> email }

function string shown(Order order) { return order.email.reveal(\"It's their own page\") }
",
);

const RECEIPT: &str = "orders/receipt.server.lr";

const WEBHOOK: (&str, &str) = (
    "orders/paid.server.lr",
    "\
import Database from \"better-sqlite3\"
import { Order } from \"~/lib/orders\"
import { sendReceipt } from \"./receipt.server\"

function void paid(Database mails, Order order) { sendReceipt(mails, order) }
",
);

/// The package stands in for one that sends an email: it takes anything.
const PACKAGE: (&str, &str) = (
    ".laros/npm/better-sqlite3.json",
    include_str!("../correct_programs/apps/clinic/.laros/npm/better-sqlite3.json"),
);

const WITH_ORDR: &Files = &[
    ORDERS,
    (
        RECEIPT,
        "\
import Database from \"better-sqlite3\"
import { Order } from \"~/lib/orders\"

export function void sendReceipt(Database mails, Ordr o) {
  mails.prepare(\"send\").run(o.email).orBug(\"The mail goes out\")
}
",
    ),
    WEBHOOK,
    PACKAGE,
];

const WITH_ORDER: &Files = &[
    ORDERS,
    (
        RECEIPT,
        "\
import Database from \"better-sqlite3\"
import { Order } from \"~/lib/orders\"

export function void sendReceipt(Database mails, Order o) {
  mails.prepare(\"send\").run(o.email).orBug(\"The mail goes out\")
}
",
    ),
    WEBHOOK,
    PACKAGE,
];

fn needs_reveal() -> Said {
    let inner = "string";
    let place = "«o.email»";
    (RECEIPT, place, T010::LabelNeedsReveal { inner }.into())
}

#[test]
fn a_blank_line_moves_the_error_and_checks_nothing_again() {
    assert_edits_after(
        WITH_ORDER,
        &[needs_reveal()],
        &[Edit {
            path: RECEIPT,
            from: "\nexport function void sendReceipt",
            to: "\n\nexport function void sendReceipt",
            runs: vec![],
            equal: &[],
            says: vec![needs_reveal()],
        }],
    );
}

#[test]
fn a_corrected_type_checks_the_function_and_its_callers_again() {
    let name = "Ordr";
    let near = "Order";
    assert_edits_after(
        WITH_ORDR,
        &[(RECEIPT, "«Ordr» o", F034::Near { name, near }.into())],
        &[Edit {
            path: RECEIPT,
            from: "Ordr o",
            to: "Order o",
            runs: vec![
                ("sendReceipt", &["signature", "decl_checks"]),
                ("sendReceipt", CHECKED),
                ("paid", &["infer"]),
            ],
            equal: &["paid"],
            says: vec![needs_reveal()],
        }],
    );
}

#[test]
fn a_reveal_checks_its_function_alone_again() {
    assert_edits_after(
        WITH_ORDER,
        &[needs_reveal()],
        &[Edit {
            path: RECEIPT,
            from: "run(o.email)",
            to: "run(o.email.reveal(\"The receipt goes there\"))",
            runs: vec![("sendReceipt", CHECKED)],
            equal: &[],
            says: vec![],
        }],
    );
}
