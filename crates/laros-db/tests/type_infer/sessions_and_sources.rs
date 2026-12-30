//! What a `session` has to say (Language specification → Declarations → session), and what a `source` may be made
//! from (source, rule 2).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T037;

use crate::rows_in_a_project::assert_files;

/// "A `session` must carry `@maxAge`."
#[test]
fn a_session_says_how_long_it_lasts() {
    let session = "SessionData";
    let without_end = || vec![T037::SessionWithoutEnd { session }.into()];
    let path = "identity.server.lr";
    assert_files(
        &[],
        vec![
            (
                path,
                "record SessionData { string id }\nsession «SessionData»",
                without_end(),
            ),
            (
                path,
                "record SessionData { string id }\n@maxAge(30d, renew: 1d)\nsession SessionData",
                vec![],
            ),
            (
                path,
                "record SessionData { string id }\n@maxAge(30d) session SessionData",
                vec![],
            ),
            // A cookie without one "ends when the browser closes".
            (path, "cookie string city", vec![]),
        ],
    );
}

/// "The initializer is one call of it, like `sources.online()`, optionally picking one field of the result."
#[test]
fn a_source_starts_with_one_call_and_nothing_more() {
    let worked_out = || -> Vec<Message> { vec![T037::SourceWorkedOut {}.into()] };
    let component = |body: &str| format!("component Bar() {{\n  {body}\n}}");
    let rows = [
        (
            "source boolean narrow = «sources.windowSize().width < 600»\n  <p>@{if (narrow) \"a\" else \"b\"}</p>",
            worked_out(),
        ),
        (
            "source boolean offline = «!sources.online()»\n  <p>@{if (offline) \"a\" else \"b\"}</p>",
            worked_out(),
        ),
        (
            "source string state = «if (sources.online()) \"on\" else \"off\"»\n  <p>@{state}</p>",
            worked_out(),
        ),
        (
            "\
source number width = sources.windowSize().width
  derived boolean narrow = width < 600
  <p>@{if (narrow) \"a\" else \"b\"}</p>",
            vec![],
        ),
        (
            "source boolean online = sources.online()\n  <p>@{if (online) \"a\" else \"b\"}</p>",
            vec![],
        ),
    ];
    let rows = rows.map(|(body, says)| (component(body), says));
    let files = rows.iter();
    let files = files.map(|(text, says)| ("ui/bar.component.lr", text.as_str(), says.clone()));
    assert_files(&[], files.collect());
}
