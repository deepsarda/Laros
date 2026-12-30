//! What an edit of the server files with the session and the providers checks again. `once_per_app` reads the
//! declarations of every server file, so it runs again after each new name there. It comes out equal, and that keeps
//! everything else from being checked again. Where a provider or the session changed, `signed_in` and `provided` are
//! asked again too.
//!
//! What `signed_in` gives after an edit is in `who_is_signed_in`, and which types a provider's edit asks about again in
//! `provided_values`.

use laros_diagnostics::messages::{T010, T015, T033};

use crate::after_an_edit::{CHECKED, Edit, Files, MEMBERS, NEW, Runs, assert_edits};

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

/// The query that reads every server file.
const OF_ALL_SERVER_FILES: (&str, &[&str]) = ("", &["once_per_app"]);

/// What runs once that query comes out different. Each of these may still give what it gave.
const ASKED_AGAIN: [(&str, &[&str]); 5] = [
    OF_ALL_SERVER_FILES,
    ("", &["signed_in"]),
    ("type:Cart", &["provided"]),
    ("type:Rollout", &["provided"]),
    ("type:Viewer", &["provided"]),
];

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

/// What runs for each type of a file whose names changed: whether an `impl` of it came or went.
fn looks_for_impls(types: &[&'static str]) -> Runs {
    types
        .iter()
        .map(|ty| (*ty, ["impls_of"].as_slice()))
        .collect()
}

const OF_IDENTITY: &[&str] = &[
    "type:Guest",
    "type:SessionData",
    "type:UserId",
    "type:Viewer",
];
const OF_SHOP: &[&str] = &["type:Cart", "type:Rollout"];

/// The session is still about `SessionData`, so whoever only ends it isn't checked again.
#[test]
fn another_field_of_the_session_checks_what_reads_or_starts_one_again() {
    let mut runs = looks_for_impls(OF_IDENTITY);
    runs.extend([
        OF_ALL_SERVER_FILES,
        ("SessionData", MEMBERS),
        ("type:SessionData", &["inhabited"]),
        ("session SessionData", &["decl_checks"]),
        ("currentViewer", &["infer"]),
        ("signIn", CHECKED),
    ]);
    let record = "SessionData";
    let field = "device";
    assert_edits(
        PROJECT,
        &[Edit {
            equal: &["currentViewer"],
            says: vec![(
                IDENTITY,
                "«SessionData { userId: UserId(name) }»",
                T015::MissingField { record, field }.into(),
            )],
            ..edit(
                IDENTITY,
                "SessionData { UserId userId }",
                "SessionData { UserId userId; string device }",
                runs,
            )
        }],
    );
}

/// `session` is about another type now, for everyone who names it, and `currentViewer` is given that type.
#[test]
fn a_session_of_another_type_checks_everyone_who_names_the_session_again() {
    let mut runs = looks_for_impls(OF_IDENTITY);
    runs.extend(ASKED_AGAIN);
    runs.extend([
        ("session Guest", NEW),
        ("currentViewer", &["signature", "decl_checks"]),
        ("currentViewer", CHECKED),
        ("signIn", CHECKED),
        ("signOut", CHECKED),
        ("test nobody is signed in", &["infer"]),
    ]);
    let found = "SessionData";
    let expected = "Guest";
    assert_edits(
        PROJECT,
        &[Edit {
            equal: &["test nobody is signed in"],
            says: vec![(
                IDENTITY,
                "«SessionData { userId: UserId(name) }»",
                T010::Mismatch { found, expected }.into(),
            )],
            ..edit(
                IDENTITY,
                "session SessionData\n\n@identity(user: userId)\nfunction Viewer? currentViewer(SessionData data)",
                "session Guest\n\n@identity(user: userId)\nfunction Viewer? currentViewer(Guest data)",
                runs,
            )
        }],
    );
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
                    ("", &["signed_in"]),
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

#[test]
fn another_field_of_what_is_provided_checks_what_reads_its_fields_again() {
    let mut of_viewer = looks_for_impls(OF_IDENTITY);
    of_viewer.extend([
        OF_ALL_SERVER_FILES,
        ("Viewer", NEW),
        ("type:Viewer", &["inhabited"]),
        ("currentViewer", &["infer"]),
        ("whoIsIt", &["infer"]),
    ]);
    let mut of_cart = looks_for_impls(OF_SHOP);
    of_cart.extend([
        OF_ALL_SERVER_FILES,
        ("Cart", MEMBERS),
        ("type:Cart", &["inhabited"]),
        ("inCart", &["infer"]),
    ]);
    assert_edits(
        PROJECT,
        &[
            Edit {
                equal: &["currentViewer", "whoIsIt"],
                ..edit(
                    IDENTITY,
                    "number level = 1 }",
                    "number level = 1; boolean isNew = false }",
                    of_viewer,
                )
            },
            Edit {
                equal: &["inCart"],
                ..edit(
                    SHOP,
                    "Cart { number count }",
                    "Cart { number count; string? note }",
                    of_cart,
                )
            },
        ],
    );
}

/// There's always a cart now, so `inCart` is checked again, and nobody who reads another value.
#[test]
fn another_answer_of_a_provider_checks_only_who_uses_its_type_again() {
    let value = "Cart";
    let mut runs = Vec::from(ASKED_AGAIN);
    runs.extend([
        ("cart", ["signature", "decl_checks"].as_slice()),
        ("cart", CHECKED),
        ("inCart", &["decl_checks"]),
        ("inCart", CHECKED),
    ]);
    assert_edits(
        PROJECT,
        &[Edit {
            says: vec![(ORDERS, "uses «Cart?»", T033::AlwaysThere { value }.into())],
            ..edit(
                SHOP,
                "function Cart? cart() { return null }",
                "function Cart cart() { return Cart { count: 1 } }",
                runs,
            )
        }],
    );
}

/// The error at the second is one of the project. Here it's about who reads a `Cart`: where the two give the same,
/// nothing changes for them, and where they don't, neither counts.
#[test]
fn a_second_provider_of_a_type_checks_who_uses_it_again_only_if_the_two_differ() {
    let mut runs = looks_for_impls(OF_SHOP);
    runs.extend(ASKED_AGAIN);
    runs.push(("savedCart", NEW));
    let mut runs_of_one_that_differs = runs.clone();
    runs_of_one_that_differs.push(("inCart", &["decl_checks", "infer"]));
    assert_edits(
        PROJECT,
        &[
            edit(
                SHOP,
                "\nfunction number twice",
                "\n@provides\nfunction Cart? savedCart() { return null }\nfunction number twice",
                runs,
            ),
            Edit {
                equal: &["inCart"],
                ..edit(
                    SHOP,
                    "\nfunction number twice",
                    "\n@provides\nfunction Cart savedCart() { return Cart { count: 1 } }\nfunction number twice",
                    runs_of_one_that_differs,
                )
            },
        ],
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

#[test]
fn another_function_that_provides_nothing_checks_nobody_again() {
    let mut of_shop = looks_for_impls(OF_SHOP);
    of_shop.extend([OF_ALL_SERVER_FILES, ("two", NEW)]);
    assert_edits(
        PROJECT,
        &[
            edit(
                SHOP,
                "\nfunction number twice",
                "\nfunction number two() { return 2 }\nfunction number twice",
                of_shop,
            ),
            // No server file.
            edit(
                LIBRARY,
                "function number thrice",
                "function number two() { return 2 }\nfunction number thrice",
                vec![("two", NEW)],
            ),
        ],
    );
}
