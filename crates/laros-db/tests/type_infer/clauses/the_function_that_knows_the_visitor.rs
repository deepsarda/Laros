//! The function with `@identity`, "whose one parameter is the session's data". "Its return type is nullable or a
//! `Result` with a `Denial`" (API reference → 6.1 The session → `@identity(user:)`).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T033};

use super::{Row, assert_errors_beside};

const HEAD: &str = r#"newtype UserId(string)
record SessionData { UserId userId }
record Viewer { UserId userId }
record Gone { string why }
@maxAge(30d, renew: 1d) session SessionData
@identity(user: userId)
"#;

#[track_caller]
fn assert_identity(rows: Vec<(&'static str, Vec<Message>)>) {
    let in_a_file = |(program, says)| -> Row { ("identity.server.lr", program, says) };
    let rows = rows.into_iter().map(in_a_file).collect();
    assert_errors_beside(&[], |_| String::from(HEAD), rows);
}

fn takes_the_session() -> Message {
    T033::IdentityTakesTheSession { function: "viewer" }.into()
}

fn lets_everybody_in(returned: &str) -> Message {
    T033::IdentityLetsEverybodyIn {
        function: "viewer",
        returned,
        value: "Viewer",
    }
    .into()
}

#[test]
fn it_takes_the_sessions_data_and_nothing_else() {
    assert_identity(vec![
        (
            "function Viewer? viewer(SessionData data) { return Viewer { userId: data.userId } }",
            vec![],
        ),
        (
            "function Viewer? «viewer»() { return null }",
            vec![takes_the_session()],
        ),
        (
            "function Viewer? viewer(SessionData data, «Request req») { return Viewer { userId: data.userId } }",
            vec![takes_the_session()],
        ),
    ]);
}

#[test]
fn what_it_returns_can_say_that_nobody_is_signed_in() {
    assert_identity(vec![
        (
            "function Viewer? viewer(SessionData data) { return Viewer { userId: data.userId } }",
            vec![],
        ),
        (
            "function «Viewer» viewer(SessionData data) { return Viewer { userId: data.userId } }",
            vec![lets_everybody_in("Viewer")],
        ),
        (
            "function Result<Viewer, Denial> viewer(SessionData data) { return Ok(Viewer { userId: data.userId }) }",
            vec![],
        ),
        (
            "function Result<Viewer?, Denial> viewer(SessionData data) { return Ok(Viewer { userId: data.userId }) }",
            vec![],
        ),
        // An error of the project's own turns nobody away.
        (
            "function «Result<Viewer, Gone>» viewer(SessionData data) { return Ok(Viewer { userId: data.userId }) }",
            vec![lets_everybody_in("Result<Viewer, Gone>")],
        ),
    ]);
}

#[test]
fn a_type_that_does_not_exist_is_its_only_error() {
    let near = F034::Near {
        name: "Viewr",
        near: "Viewer",
    };
    assert_identity(vec![(
        "function «Viewr»? viewer(SessionData data) { return null }",
        vec![near.into()],
    )]);
}

/// `@provides` marks the other providers, which may have a value for everybody, and need no parameter.
#[test]
fn another_provider_may_have_a_value_for_everybody() {
    let head = |_: &str| String::from("record Rollout { boolean newCheckout }\n");
    let provider = "@provides\nfunction Rollout rollout() { return Rollout { newCheckout: true } }";
    assert_errors_beside(&[], head, vec![("shop.server.lr", provider, vec![])]);
}

#[test]
fn it_can_have_both_mistakes() {
    assert_identity(vec![(
        "function «Viewer» «viewer»() { return Viewer { userId: UserId(\"u1\") } }",
        vec![lets_everybody_in("Viewer"), takes_the_session()],
    )]);
}
