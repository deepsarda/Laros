//! Which edits ask again what the project's session holds and what its `@identity` function gives: `once_per_app` reads
//! both signatures, and nothing else of them, and `signed_in` is a part of it. The types of `session.start` and
//! `identity.change` come from that (API reference → 6.1 The session, and 19.3).

use std::sync::Arc;

use laros_db::{ItemId, LarosDb, infer, signed_in};
use laros_types::{SignedIn, print_ty};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const IDENTITY: &str = "identity.server.lr";
const SIGN_IN: &str = "routes/login/sign-in.server.lr";

const PROJECT: [(&str, &str); 2] = [
    (
        IDENTITY,
        "\
record SessionData { string userId }
record Visit { string userId }
record Viewer { string userId; string name }

@maxAge(30d, renew: 1d)
session SessionData

@identity(user: userId)
function Viewer? currentViewer(SessionData data) { return null }

function string greeting(string name) { return name }
",
    ),
    (
        SIGN_IN,
        "\
import { SessionData } from \"~/identity.server\"
function void enter(string userId) { session.start(SessionData { userId: userId }) }
",
    ),
];

/// The types of the session and of who is signed in.
fn types(found: &SignedIn) -> [Option<String>; 2] {
    let both = [&found.session, &found.identity];
    both.map(|ty| ty.as_ref().map(|ty| print_ty(ty).to_string()))
}

struct Edit {
    from: &'static str,
    to: &'static str,
    /// What runs of the two, and of `infer` for the function that starts a session.
    runs: &'static [(&'static str, &'static [&'static str])],
    /// The types of the session and of who is signed in after it.
    gives: [&'static str; 2],
}

/// Asks for the two types, and for the types of the function that starts a session.
fn ask(db: &LarosDb) -> Arc<SignedIn> {
    let file = db.laros_file(&fp(SIGN_IN)).expect("a Laros file");
    for item in laros_db::file_items(db, file).all_items() {
        let _ = infer(db, ItemId::new(db, item.key.clone()));
    }
    signed_in(db)
}

fn assert_edit(edit: &Edit) {
    let mut db = LarosDb::with_event_logging();
    for (path, source) in PROJECT {
        db.set_file(fp(path), source);
    }
    let session = |[session, identity]: [&str; 2]| [Some(session.into()), Some(identity.into())];
    assert_eq!(types(&ask(&db)), session(["SessionData", "Viewer"]));
    let keys = Keys::files(&db, &[IDENTITY, SIGN_IN]).items(&db, SIGN_IN);
    forget_executed_queries(&db);

    let (_, before) = PROJECT[0];
    assert_eq!(before.matches(edit.from).count(), 1, "`{}`", edit.from);
    db.set_file(fp(IDENTITY), before.replace(edit.from, edit.to));
    let found = ask(&db);
    let mut ran = executed_queries(&db, &keys);
    ran.retain(|(query, _)| ["once_per_app", "signed_in", "infer"].contains(&query.as_str()));
    let edited = format!("`{}` to `{}`", edit.from, edit.to);
    assert_eq!(ran, queries(edit.runs), "{edited}");
    assert_eq!(types(&found), session(edit.gives), "{edited}");
}

#[test]
fn a_comment_and_a_body_ask_nothing_again() {
    for (from, to) in [
        (
            "@maxAge(30d, renew: 1d)\n",
            "<!-- A month. -->\n\n@maxAge(30d, renew: 1d)\n",
        ),
        (
            "{ return null }",
            "{ return Viewer { userId: data.userId, name: \"Asha\" } }",
        ),
        ("{ return name }", "{ return \"Hi @{name}\" }"),
    ] {
        assert_edit(&Edit {
            from,
            to,
            runs: &[],
            gives: ["SessionData", "Viewer"],
        });
    }
}

/// They're looked for again, and are the same, so `signed_in` isn't asked again, and no code that uses the session is
/// checked again.
#[test]
fn another_function_in_a_server_file_leaves_who_is_signed_in_equal() {
    for (from, to) in [
        (
            "function string greeting(string name)",
            "function string greeting(string name, number visits)",
        ),
        (
            "function string greeting(string name) { return name }",
            "record Seen { string page }",
        ),
    ] {
        assert_edit(&Edit {
            from,
            to,
            runs: &[("", &["once_per_app"])],
            gives: ["SessionData", "Viewer"],
        });
    }
}

#[test]
fn another_record_in_the_session_checks_the_function_that_starts_one_again() {
    assert_edit(&Edit {
        from: "session SessionData",
        to: "session Visit",
        runs: &[("", &["once_per_app", "signed_in"]), ("enter", &["infer"])],
        gives: ["Visit", "Viewer"],
    });
}
