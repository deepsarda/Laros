//! "Every endpoint states who may call it": an exposed function and a raw route `requires` a provider that can turn the
//! caller away, or says `@public`, and never both (Language specification → Effects and contexts → requires, rule 1).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T031};

use super::{COMPONENT, PAGE, SERVER, assert_errors};

const ROUTE: &str = "routes/orders/route.server.lr";

fn nobody_says(function: &str) -> Vec<Message> {
    vec![T031::NotSaid { function }.into()]
}

/// At the first value of the clause that turns callers away.
fn both(function: &str, value: &str) -> Vec<Message> {
    vec![T031::Both { function, value }.into()]
}

#[test]
fn an_exposed_function_says_public_or_requires_who_may_call_it() {
    assert_errors(vec![
        (
            SERVER,
            "expose function string «listOrders»() { return \"none\" }",
            nobody_says("listOrders"),
        ),
        // Other attributes say nothing about it.
        (
            SERVER,
            "@rateLimit(5 per 1m, by: Ip)\nexpose function string «listOrders»() { return \"none\" }",
            nobody_says("listOrders"),
        ),
        (
            ROUTE,
            "@get\nexpose function string «listOrders»() { return \"none\" }",
            nobody_says("listOrders"),
        ),
        // `uses` never turns anyone away.
        (
            SERVER,
            "expose function string? «myName»() uses Viewer? { return Viewer?.name }",
            nobody_says("myName"),
        ),
        (
            SERVER,
            "expose function boolean «isNew»() uses Rollout { return Rollout.newCheckout }",
            nobody_says("isNew"),
        ),
        // "Requiring only values whose providers can't turn anyone away … is requiring nothing."
        (
            SERVER,
            "expose function boolean «isNew»() requires Rollout { return Rollout.newCheckout }",
            nobody_says("isNew"),
        ),
    ]);
}

#[test]
fn a_raw_route_says_public_or_requires_who_may_call_it() {
    assert_errors(vec![
        (
            ROUTE,
            "@get\nfunction Response «orders»(Request req) { return Response(200) }",
            nobody_says("orders"),
        ),
        (
            ROUTE,
            "@post @maxBody(1MB)\nfunction Response «paid»(Request req) { return Response(200) }",
            nobody_says("paid"),
        ),
        (
            ROUTE,
            "@public @get\nfunction Response orders(Request req) { return Response(200) }",
            vec![],
        ),
        (
            ROUTE,
            "@get\nfunction Response orders(Request req) requires Viewer { return Response(200, body: Viewer.name) }",
            vec![],
        ),
        // A webhook's provider reads the signature.
        (
            ROUTE,
            "\
record Hook { string event }

@provides
function Result<Hook, Denial> hook(Request req) {
  if (req.header(\"x-signature\") == null) { return Err(Forbidden) }
  return Ok(Hook { event: req.path })
}

@post
function Response paid(Request req) requires Hook { return Response(200, body: Hook.event) }",
            vec![],
        ),
    ]);
}

#[test]
fn each_way_to_say_who_may_call_is_right() {
    assert_errors(vec![
        (
            SERVER,
            "@public\nexpose function string listOrders() { return \"none\" }",
            vec![],
        ),
        (
            SERVER,
            "@public @rateLimit(5 per 1m, by: Ip)\nexpose function string listOrders() { return \"none\" }",
            vec![],
        ),
        (
            SERVER,
            "@rateLimit(5 per 1m, by: Ip) @public\nexpose function string listOrders() { return \"none\" }",
            vec![],
        ),
        // The provider of who is signed in gives `null` for a visitor, and turns that one away.
        (
            SERVER,
            "expose function string myName() requires Viewer { return Viewer.name }",
            vec![],
        ),
        (
            SERVER,
            "expose function number myLevel() requires Admin { return Admin.level }",
            vec![],
        ),
        // One of the two is enough.
        (
            SERVER,
            "expose function boolean isNew() requires Rollout, Viewer { return Rollout.newCheckout }",
            vec![],
        ),
        (
            SERVER,
            "expose function boolean isNew() requires Viewer uses Rollout, Cart? { return Rollout.newCheckout }",
            vec![],
        ),
        // It gives a plain `Org`, and "turns away everyone that provider does" which it requires (Security →
        // Providers).
        (
            SERVER,
            "\
record Org { UserId owner }

@provides
function Org org() requires Viewer { return Org { owner: Viewer.userId } }

expose function UserId myOrg() requires Org { return Org.owner }",
            vec![],
        ),
        // For everyone, and different for whoever is signed in.
        (
            SERVER,
            "@public\nexpose function string? myName() uses Viewer? { return Viewer?.name }",
            vec![],
        ),
        (
            SERVER,
            "@public\nexpose function boolean isAdmin() uses Admin? { return Admin != null }",
            vec![],
        ),
        (
            SERVER,
            "@public\nexpose function boolean isNew() uses Rollout { return Rollout.newCheckout }",
            vec![],
        ),
        // "It's `@public` because the device ends the session before the call is sent" (6.1).
        (
            SERVER,
            "@public\nexpose function void signOut() { session.clear() }",
            vec![],
        ),
    ]);
}

#[test]
fn what_no_caller_reaches_from_outside_says_nothing() {
    assert_errors(vec![
        (
            SERVER,
            "function string listOrders() { return \"none\" }",
            vec![],
        ),
        (
            SERVER,
            "export function string listOrders() { return \"none\" }",
            vec![],
        ),
        (
            SERVER,
            "record Org { string name }\n\n@provides\nfunction Org org() { return Org { name: \"Shop\" } }",
            vec![],
        ),
        (
            "db/orders.lr",
            "@reads()\nfunction string listOrders() { return \"none\" }",
            vec![],
        ),
        // "A page with no `requires` is open to everyone" (Security → Every endpoint states its authority).
        (PAGE, "page CartPage() { <p>Your cart</p> }", vec![]),
        (COMPONENT, "component Badge() { <p>Hello</p> }", vec![]),
    ]);
}

#[test]
fn public_beside_a_requires_that_turns_callers_away_is_an_error() {
    assert_errors(vec![
        (
            SERVER,
            "@public\nexpose function string getStats() requires «Viewer» { return Viewer.name }",
            both("getStats", "Viewer"),
        ),
        (
            SERVER,
            "@public\nexpose function number getStats() requires «Admin» { return Admin.level }",
            both("getStats", "Admin"),
        ),
        (
            SERVER,
            "@public\nexpose function string getStats() requires Rollout, «Viewer» { return Viewer.name }",
            both("getStats", "Viewer"),
        ),
        // It turns away whom `Viewer` turns away.
        (
            SERVER,
            "\
record Org { UserId owner }

@provides
function Org org() requires Viewer { return Org { owner: Viewer.userId } }

@public
expose function UserId getStats() requires «Org» { return Org.owner }",
            both("getStats", "Org"),
        ),
        (
            ROUTE,
            "@public @get\nfunction Response orders(Request req) requires «Viewer» { return Response(200, body: Viewer.name) }",
            both("orders", "Viewer"),
        ),
    ]);
}

/// The mistake is in the name, and what it says isn't known.
#[test]
fn a_requires_with_an_unknown_name_is_one_error() {
    assert_errors(vec![
        (
            SERVER,
            "expose function string listOrders() requires «Vewer» { return \"none\" }",
            vec![F034::Unknown { name: "Vewer" }.into()],
        ),
        (
            SERVER,
            "@public\nexpose function string listOrders() requires «Vewer» { return \"none\" }",
            vec![F034::Unknown { name: "Vewer" }.into()],
        ),
    ]);
}
