//! What an edit of the server files with the session and the providers checks again. `signed_in` and `providers` read the
//! declarations of every server file, so they run again after each new name there. They come out equal, and that keeps
//! everything else from being checked again.
//!
//! What `signed_in` gives after an edit is in `who_is_signed_in`, and which types a provider's edit asks about again in
//! `provided_values`.

use laros_diagnostics::messages::{T010, T033};

use crate::after_an_edit::{CHECKED, Edit, Files, Runs, assert_edits};

const IDENTITY: &str = "identity.server.lr";
const SHOP: &str = "shop.server.lr";
const ORDERS: &str = "orders.server.lr";
const LIBRARY: &str = "lib/a.lr";

const WITH_IDENTITY: (&str, &str) = (
    IDENTITY,
    "\
newtype UserId(string)
record SessionData { UserId userId }
record Viewer { UserId userId; string name; number level = 1 }
record Guest { UserId userId; string name }

@maxAge(30d)
session SessionData

@identity(user: userId)
function Viewer? currentViewer(SessionData data) { return Viewer { userId: data.userId, name: \"Asha\" } }

@public
expose function void signIn(string name) { session.start(SessionData { userId: UserId(name) }) }
",
);

const WITH_SHOP: (&str, &str) = (
    SHOP,
    "\
record Cart { number count }
record Rollout { boolean newCheckout }

@provides
function Cart? cart() { return null }

@provides
function Rollout rollout() { return Rollout { newCheckout: true } }

function number twice(number n) { return n * 2 }
",
);

const WITH_ORDERS: (&str, &str) = (
    ORDERS,
    "\
import { Cart, Rollout } from \"./shop.server\"

@public
expose function number inCart() uses Cart? { return Cart?.count ?? 0 }

@public
expose function boolean isNew() uses Rollout { return Rollout.newCheckout }

@public
expose function void signOut() { session.clear() }
",
);

const WITH_A_TEST: (&str, &str) = (
    "orders.test.lr",
    "test \"nobody is signed in\" {\n  identity.change(to: null)\n}\n",
);

const PROJECT: &Files = &[
    WITH_IDENTITY,
    WITH_SHOP,
    WITH_ORDERS,
    WITH_A_TEST,
    (
        "account.server.lr",
        "\
import { Viewer } from \"./identity.server\"

expose function string whoIsIt() requires Viewer { return Viewer.name }
",
    ),
    (
        LIBRARY,
        "function number thrice(number n) { return n * 3 }\n",
    ),
];

/// The two queries that read every server file.
const OF_ALL_SERVER_FILES: (&str, &[&str]) = ("", &["providers", "signed_in"]);

fn edit(path: &'static str, from: &'static str, to: &'static str, runs: Runs) -> Edit {
    Edit {
        path,
        from,
        to,
        runs,
        equal: &[],
        says: vec![],
    }
}

/// `identity` is about another type now, which only the test names. One query gives the session and the visitor, so who
/// names `session` is checked again as well, and comes out equal. No function here requires a `Viewer`, since nothing
/// provides one any more.
#[test]
fn another_type_of_the_visitor_checks_everyone_who_names_the_visitor_again() {
    assert_edits(
        &[WITH_IDENTITY, WITH_SHOP, WITH_ORDERS, WITH_A_TEST],
        &[Edit {
            equal: &["signIn", "signOut"],
            ..edit(
                IDENTITY,
                "function Viewer? currentViewer(SessionData data) { return Viewer { userId: data.userId, name: \"Asha\" } }",
                "function Guest? currentViewer(SessionData data) { return Guest { userId: data.userId, name: \"Asha\" } }",
                vec![
                    OF_ALL_SERVER_FILES,
                    ("currentViewer", &["signature", "decl_checks"]),
                    ("currentViewer", CHECKED),
                    ("test nobody is signed in", CHECKED),
                    ("signIn", &["infer"]),
                    ("signOut", &["infer"]),
                    ("type:Cart", &["provided"]),
                    ("type:Rollout", &["provided"]),
                ],
            )
        }],
    );
}

/// There's always a cart now, so `inCart` is checked again, and nobody who reads another value.
#[test]
fn another_answer_of_a_provider_checks_only_who_uses_its_type_again() {
    let value = "Cart";
    assert_edits(
        PROJECT,
        &[Edit {
            says: vec![(ORDERS, "uses «Cart?»", T033::AlwaysThere { value }.into())],
            ..edit(
                SHOP,
                "function Cart? cart() { return null }",
                "function Cart cart() { return Cart { count: 1 } }",
                vec![
                    ("", &["providers"]),
                    ("type:Cart", &["provided"]),
                    ("type:Rollout", &["provided"]),
                    ("cart", &["signature", "decl_checks"]),
                    ("cart", CHECKED),
                    ("inCart", &["decl_checks"]),
                    ("inCart", CHECKED),
                ],
            )
        }],
    );
}

#[test]
fn another_signature_of_what_provides_nothing_asks_nobody_again_what_is_provided() {
    let found = "number?";
    assert_edits(
        PROJECT,
        &[Edit {
            says: vec![(SHOP, "return «n» * 2", T010::MaybeNull { found }.into())],
            ..edit(
                SHOP,
                "twice(number n)",
                "twice(number? n)",
                vec![("twice", &["signature", "decl_checks"]), ("twice", CHECKED)],
            )
        }],
    );
}
