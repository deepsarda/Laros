//! "A provided type is your own", a provider's "only parameter, if it has one, is the `Request`", and the one with
//! `@identity` "writes no `requires` and no `uses` clause" (Language specification → Effects and contexts → Provided
//! values, rules 1, 5 and 7).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T033};

use super::assert_errors_beside;

/// Checks server files that begin with `head`.
#[track_caller]
fn assert_providers(head: &str, rows: Vec<(&'static str, Vec<Message>)>) {
    let in_a_file = |(program, says)| ("lib/providers.server.lr", program, says);
    let rows = rows.into_iter().map(in_a_file).collect();
    assert_errors_beside(&[], |_| head.to_owned(), rows);
}

fn not_your_own(value: &str, function: &str) -> Message {
    T033::NotYourOwn { value, function }.into()
}

fn no_type(name: &str) -> Message {
    F034::Unknown { name }.into()
}

#[test]
fn a_built_in_type_is_provided_in_a_record_of_your_own() {
    assert_providers(
        "",
        vec![
            (
                "@provides\nfunction «List<string>» tags() { return [\"en\"] }",
                vec![not_your_own("List<string>", "tags")],
            ),
            (
                "@provides\nfunction «Currency» currency() { return Usd }",
                vec![not_your_own("Currency", "currency")],
            ),
            // What it provides is the `string`.
            (
                "@provides\nfunction «Result<string, Denial>» lang() { return Ok(\"en\") }",
                vec![not_your_own("string", "lang")],
            ),
            (
                "@provides\nfunction «string?» lang() { return \"en\" }",
                vec![not_your_own("string", "lang")],
            ),
            (
                "\
record Visitor { string lang }
@provides
function Visitor lang() { return Visitor { lang: \"en\" } }
@public
expose function string f() uses Visitor { return Visitor.lang }",
                vec![],
            ),
        ],
    );
}

#[test]
fn a_provider_of_a_built_in_type_hides_no_missing_provider() {
    let nothing_provides = |value| T033::NothingProvides { value }.into();
    assert_providers(
        "record Viewer { string name }\n",
        vec![
            (
                "\
@provides
function «string» lang() { return \"en\" }
@public
expose function string f() uses «Viewer» { return Viewer.name }",
                vec![not_your_own("string", "lang"), nothing_provides("Viewer")],
            ),
            // What this one provides isn't known, so it could be the `Viewer`.
            (
                "\
@provides
function List<«Nope»> other() { return [] }
@public
expose function string f() uses Viewer { return Viewer.name }",
                vec![no_type("Nope")],
            ),
        ],
    );
}

#[test]
fn a_provider_takes_the_request_or_nothing() {
    let takes_the_request = || -> Vec<Message> {
        let function = "lang";
        vec![T033::ProviderTakesTheRequest { function }.into()]
    };
    assert_providers(
        "record Lang { string code }\n",
        vec![
            (
                "@provides\nfunction Lang lang(«string x», number y) { return Lang { code: x } }",
                takes_the_request(),
            ),
            (
                "@provides\nfunction Lang lang(Request req, «string y») { return Lang { code: y } }",
                takes_the_request(),
            ),
            (
                "@provides\nfunction Lang lang(Request a, «Request b») { return Lang { code: \"en\" } }",
                takes_the_request(),
            ),
            (
                "@provides\nfunction Lang lang(«Nope» x) { return Lang { code: \"en\" } }",
                vec![no_type("Nope")],
            ),
            (
                "@provides\nfunction Lang lang(Request req) { return Lang { code: \"en\" } }",
                vec![],
            ),
            (
                "@provides\nfunction Lang lang() { return Lang { code: \"en\" } }",
                vec![],
            ),
        ],
    );
}

/// "Its answer depends on the session alone."
#[test]
fn the_provider_that_says_who_is_signed_in_has_no_clause() {
    let head = "\
record Kept { string id }
@maxAge(30d, renew: 1d) session Kept
record Viewer { string id }
record Group { string name }
record Plan { string name }
record Admin { string id }
@provides
function Group group() { return Group { name: \"x\" } }
@provides
function Plan plan() { return Plan { name: \"y\" } }
@identity(user: id)
";
    let no_clause = |clause, value| -> Message {
        T033::IdentityHasNoClause {
            function: "currentViewer",
            clause,
            value,
            viewer: "Viewer",
        }
        .into()
    };
    assert_providers(
        head,
        vec![
            (
                "function Viewer? currentViewer(Kept data) uses «Group» { return Viewer { id: Group.name } }",
                vec![no_clause("uses", "Group")],
            ),
            // One error for each clause.
            (
                "function Viewer? currentViewer(Kept data) uses «Group», Plan { return Viewer { id: \"@{Group.name} @{Plan.name}\" } }",
                vec![no_clause("uses", "Group")],
            ),
            (
                "function Viewer? currentViewer(Kept data) requires «Group» uses «Plan» { return Viewer { id: \"@{Group.name} @{Plan.name}\" } }",
                vec![no_clause("requires", "Group"), no_clause("uses", "Plan")],
            ),
            (
                "\
function Viewer? currentViewer(Kept data) { return Viewer { id: data.id } }
@provides
function Admin admin() requires Viewer uses Group { return Admin { id: Group.name } }",
                vec![],
            ),
        ],
    );
}
